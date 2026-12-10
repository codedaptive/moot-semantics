use crate::lattice_class_token_pooling::LatticeClassTokenPooling;
use crate::limits::{MAX_LABELS, SEQUENCE_LENGTH};

/// The static limits a GLiClass package runs under. The pinned FDC / lattice
/// package is 25 labels over 1,024 tokens read with raw logits (the Swift
/// CoreAI graph, `LatticeClassifierShape.pinned`, is 14 over 1,024).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatticeClassifierShape {
    /// Most labels per request; the config's `max_num_classes` must equal it.
    pub label_capacity: usize,
    /// Token positions per window, specials and label block included.
    pub sequence_length: usize,
    /// Logits are divided by this before the sigmoid (1 leaves them as trained).
    pub temperature: f64,
    /// Class feature pooling of the pinned graph.
    pub class_token_pooling: LatticeClassTokenPooling,
}

impl LatticeClassifierShape {
    /// The pinned FDC / lattice package: 25 labels, 1,024 tokens, temperature 1,
    /// and average class pooling, as it was trained. A pinned `config.json`
    /// may state `class_token_pooling` only as `average`.
    pub const PINNED_CLASSIFIER: Self = Self {
        label_capacity: MAX_LABELS,
        sequence_length: SEQUENCE_LENGTH,
        temperature: 1.0,
        class_token_pooling: LatticeClassTokenPooling::Average,
    };
}
