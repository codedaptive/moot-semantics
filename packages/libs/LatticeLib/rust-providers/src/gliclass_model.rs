use candle_nn::{embedding, layer_norm_no_bias, linear, Embedding, LayerNorm, Linear, VarBuilder};

use crate::encoder_layer::EncoderLayer;
use crate::gliclass_config::GliclassConfig;
use crate::projector::Projector;

/// The Candle ModernBERT GLiClass uni-encoder graph of the pinned checkpoint.
/// Segment embeddings are added before the ModernBERT embedding norm and the
/// model's own label scorer (`simple` or `mlp`) scores the labels.
pub(crate) struct GliclassModel {
    pub(crate) token_embeddings: Embedding,
    pub(crate) segment_embeddings: Option<Embedding>,
    pub(crate) embedding_norm: LayerNorm,
    pub(crate) layers: Vec<EncoderLayer>,
    pub(crate) final_norm: LayerNorm,
    pub(crate) text_projector: Projector,
    pub(crate) classes_projector: Projector,
    pub(crate) scorer: Option<(Linear, Linear, Linear)>,
    pub(crate) hidden: usize,
    pub(crate) heads: usize,
    pub(crate) local_radius: usize,
    pub(crate) global_theta: f64,
    pub(crate) local_theta: f64,
    pub(crate) max_positions: usize,
}

impl GliclassModel {
    pub(crate) fn load(vb: VarBuilder<'_>, config: &GliclassConfig) -> candle_core::Result<Self> {
        let root = vb.pp("model");
        let encoder = &config.encoder_config;
        let token_embeddings = embedding(
            encoder.vocab_size,
            encoder.hidden_size,
            root.pp("encoder_model.embeddings.tok_embeddings"),
        )?;
        let segment_embeddings = if config.use_segment_embeddings {
            Some(embedding(3, encoder.hidden_size, root.pp("segment_embeddings"))?)
        } else {
            None
        };
        let embedding_norm = layer_norm_no_bias(
            encoder.hidden_size,
            encoder.layer_norm_eps,
            root.pp("encoder_model.embeddings.norm"),
        )?;
        let mut layers = Vec::with_capacity(encoder.num_hidden_layers);
        for index in 0..encoder.num_hidden_layers {
            layers.push(EncoderLayer::load(
                root.pp(format!("encoder_model.layers.{index}")),
                encoder.hidden_size,
                encoder.intermediate_size,
                encoder.layer_norm_eps,
            )?);
        }
        let final_norm = layer_norm_no_bias(
            encoder.hidden_size,
            encoder.layer_norm_eps,
            root.pp("encoder_model.final_norm"),
        )?;
        let text_projector = Projector::load(root.pp("text_projector"), encoder.hidden_size)?;
        let classes_projector = Projector::load(root.pp("classes_projector"), encoder.hidden_size)?;
        let scorer = if config.scorer_type == "mlp" {
            Some((
                linear(encoder.hidden_size * 2, 256, root.pp("scorer.mlp.0"))?,
                linear(256, 128, root.pp("scorer.mlp.2"))?,
                linear(128, 1, root.pp("scorer.mlp.4"))?,
            ))
        } else {
            None
        };
        Ok(Self {
            token_embeddings,
            segment_embeddings,
            embedding_norm,
            layers,
            final_norm,
            text_projector,
            classes_projector,
            scorer,
            hidden: encoder.hidden_size,
            heads: encoder.num_attention_heads,
            // ModernBERT defines local_attention as the total window width.
            // The reference eager/SDPA mask uses distance <= width / 2.
            local_radius: encoder.local_attention / 2,
            global_theta: encoder.global_rope_theta,
            local_theta: encoder.local_rope_theta,
            max_positions: encoder.max_position_embeddings,
        })
    }
}
