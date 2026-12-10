use candle_core::{Tensor, D};
use candle_nn::{layer_norm_no_bias, linear_no_bias, ops::softmax, LayerNorm, Linear, VarBuilder};

use crate::attention_masks::{attention_mask, local_mask};
use crate::rope::{apply_half_rope, rope_cos_sin};

/// One ModernBERT encoder layer: pre-norm attention with half rotary
/// embeddings, then a gated GELU MLP, each with its residual.
pub(crate) struct EncoderLayer {
    qkv: Linear,
    attention_output: Linear,
    attention_norm: Option<LayerNorm>,
    mlp_input: Linear,
    mlp_output: Linear,
    mlp_norm: LayerNorm,
}

impl EncoderLayer {
    pub(crate) fn load(
        vb: VarBuilder<'_>,
        hidden: usize,
        intermediate: usize,
        eps: f64,
    ) -> candle_core::Result<Self> {
        Ok(Self {
            qkv: linear_no_bias(hidden, hidden * 3, vb.pp("attn.Wqkv"))?,
            attention_output: linear_no_bias(hidden, hidden, vb.pp("attn.Wo"))?,
            attention_norm: if vb.contains_tensor("attn_norm.weight") {
                Some(layer_norm_no_bias(hidden, eps, vb.pp("attn_norm"))?)
            } else {
                None
            },
            mlp_input: linear_no_bias(hidden, intermediate * 2, vb.pp("mlp.Wi"))?,
            mlp_output: linear_no_bias(intermediate, hidden, vb.pp("mlp.Wo"))?,
            mlp_norm: layer_norm_no_bias(hidden, eps, vb.pp("mlp_norm"))?,
        })
    }

    pub(crate) fn forward(
        &self,
        xs: &Tensor,
        attention: &Tensor,
        seq_len: usize,
        heads: usize,
        theta: f64,
        local_radius: Option<usize>,
    ) -> candle_core::Result<Tensor> {
        let (_, _, hidden) = xs.dims3()?;
        let residual = xs.clone();
        let normalized = match &self.attention_norm {
            Some(norm) => xs.apply(norm)?,
            None => xs.clone(),
        };
        let qkv = normalized
            .apply(&self.qkv)?
            .reshape((1, seq_len, 3, heads, hidden / heads))?
            .permute((2, 0, 3, 1, 4))?;
        let mut query = qkv.get(0)?;
        let mut key = qkv.get(1)?;
        let value = qkv.get(2)?;
        let rope = rope_cos_sin(seq_len, hidden / heads, theta, xs.device(), xs.dtype())?;
        query = apply_half_rope(&query, &rope.0, &rope.1)?;
        key = apply_half_rope(&key, &rope.0, &rope.1)?;
        let mut mask = attention_mask(attention, seq_len)?;
        if let Some(radius) = local_radius {
            mask = mask.broadcast_add(&local_mask(seq_len, radius, xs.device())?)?;
        }
        let scores = (query * ((hidden / heads) as f64).powf(-0.5))?
            .matmul(&key.transpose(D::Minus2, D::Minus1)?)?
            .broadcast_add(&mask)?;
        let attended = softmax(&scores, D::Minus1)?
            .matmul(&value)?
            .transpose(1, 2)?
            .reshape((1, seq_len, hidden))?
            .apply(&self.attention_output)?;
        let xs = (&residual + attended)?;
        let mlp_residual = xs.clone();
        let mlp = xs
            .apply(&self.mlp_norm)?
            .apply(&self.mlp_input)?
            .chunk(2, D::Minus1)?;
        let mlp = (&mlp[0].gelu_erf()? * &mlp[1])?.apply(&self.mlp_output)?;
        &mlp_residual + mlp
    }
}
