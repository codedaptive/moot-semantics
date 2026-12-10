use candle_core::{DType, Device, Tensor, D};

/// Rotary cosine and sine tables `(1, 1, seq_len, head_dim)`, each row's half
/// repeated so they pair with `apply_half_rope`.
pub(crate) fn rope_cos_sin(
    seq_len: usize,
    head_dim: usize,
    theta: f64,
    device: &Device,
    dtype: DType,
) -> candle_core::Result<(Tensor, Tensor)> {
    let half = head_dim / 2;
    let mut cos = Vec::with_capacity(seq_len * head_dim);
    let mut sin = Vec::with_capacity(seq_len * head_dim);
    for position in 0..seq_len {
        let mut row_cos = Vec::with_capacity(half);
        let mut row_sin = Vec::with_capacity(half);
        for dimension in 0..half {
            let angle = position as f64 / theta.powf((2 * dimension) as f64 / head_dim as f64);
            row_cos.push(angle.cos() as f32);
            row_sin.push(angle.sin() as f32);
        }
        cos.extend(row_cos.iter().copied());
        cos.extend(row_cos);
        sin.extend(row_sin.iter().copied());
        sin.extend(row_sin);
    }
    let cos = Tensor::from_vec(cos, (1, 1, seq_len, head_dim), device)?.to_dtype(dtype)?;
    let sin = Tensor::from_vec(sin, (1, 1, seq_len, head_dim), device)?.to_dtype(dtype)?;
    Ok((cos, sin))
}

/// Rotates `xs` by the tables, rotating its two halves (`[-x2, x1]`).
pub(crate) fn apply_half_rope(xs: &Tensor, cos: &Tensor, sin: &Tensor) -> candle_core::Result<Tensor> {
    let parts = xs.chunk(2, D::Minus1)?;
    let negative = (&parts[1] * -1.0)?;
    let rotated = Tensor::cat(&[negative, parts[0].clone()], D::Minus1)?;
    xs.broadcast_mul(cos)?
        .broadcast_add(&rotated.broadcast_mul(sin)?)
}
