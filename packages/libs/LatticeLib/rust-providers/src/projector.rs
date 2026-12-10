use candle_nn::{linear, Linear, VarBuilder};

/// A GLiClass projector: two hidden-width linear layers with GELU between them.
pub(crate) struct Projector {
    pub(crate) linear_1: Linear,
    pub(crate) linear_2: Linear,
}

impl Projector {
    pub(crate) fn load(vb: VarBuilder<'_>, hidden: usize) -> candle_core::Result<Self> {
        Ok(Self {
            linear_1: linear(hidden, hidden, vb.pp("linear_1"))?,
            linear_2: linear(hidden, hidden, vb.pp("linear_2"))?,
        })
    }
}
