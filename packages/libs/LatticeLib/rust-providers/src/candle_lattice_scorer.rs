use std::sync::atomic::{AtomicBool, Ordering};

use candle_core::{Device, Tensor};
use model_runtime_kit::RuntimeFailure;

use crate::gliclass_model::GliclassModel;
use crate::inference_failure::inference_failure;
use crate::label_pool::label_pool;
use crate::lattice_classifier_shape::LatticeClassifierShape;
use crate::lattice_classifier_window::LatticeClassifierWindow;
use crate::lattice_window_scorer::LatticeWindowScorer;

/// The Candle ModernBERT GLiClass graph as a window scorer.
pub(crate) struct CandleLatticeScorer {
    pub(crate) model: GliclassModel,
    pub(crate) device: Device,
    pub(crate) shape: LatticeClassifierShape,
}

impl LatticeWindowScorer for CandleLatticeScorer {
    fn logits(
        &mut self,
        window: &LatticeClassifierWindow,
        cancelled: &AtomicBool,
    ) -> Result<Vec<f32>, RuntimeFailure> {
        let valid_length = window.ids.len();
        // Candle accepts dynamic shapes. Do not create fully masked padding
        // queries: their all-negative-infinity softmax is undefined, and they
        // needlessly multiply the quadratic attention work for short records.
        let attention = vec![1u32; valid_length];
        let mut segment_ids = vec![0u32; valid_length];
        segment_ids[window.separator..].fill(1);
        let labels = window.label_spans.len();
        let pool = label_pool(window, self.shape.class_token_pooling, valid_length);
        if cancelled.load(Ordering::Acquire) {
            return Err(RuntimeFailure::Cancelled);
        }
        let input_ids = Tensor::from_vec(window.ids.clone(), (1, valid_length), &self.device)
            .map_err(inference_failure)?;
        let attention =
            Tensor::from_vec(attention, (1, valid_length), &self.device).map_err(inference_failure)?;
        let segments =
            Tensor::from_vec(segment_ids, (1, valid_length), &self.device).map_err(inference_failure)?;
        let pool = Tensor::from_vec(pool, (1, labels, valid_length), &self.device)
            .map_err(inference_failure)?;
        self.model
            .forward(&input_ids, &attention, &segments, &pool, cancelled)?
            .flatten_all()
            .and_then(|value| value.to_vec1::<f32>())
            .map_err(inference_failure)
    }
}
