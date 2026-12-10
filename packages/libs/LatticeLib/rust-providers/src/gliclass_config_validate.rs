use model_runtime_kit::RuntimeFailure;

use crate::gliclass_config::GliclassConfig;
use crate::lattice_class_token_pooling::LatticeClassTokenPooling;
use crate::lattice_classifier_shape::LatticeClassifierShape;
use crate::limits::{LABEL_TOKEN_ID, PAD_TOKEN_ID, TEXT_TOKEN_ID};

impl GliclassConfig {
    /// The ModernBERT config must fit the package shape: `max_num_classes`
    /// equals the shape's label capacity (25 for the pinned classifier) and the
    /// encoder has at least the shape's sequence length of positions. A stated
    /// pooling mode must equal the shape's mode; an absent mode leaves the
    /// shape authoritative. Those mismatches, a `scorer_type` other than `mlp`
    /// or `simple`, true `normalize_features`, `layer_wise`, `squeeze_layers`
    /// or `extract_text_features`, and any other value outside the pinned
    /// checkpoint's are refused as `RuntimeFailure::UnsupportedPackage`.
    pub(crate) fn validate(&self, shape: &LatticeClassifierShape) -> Result<(), RuntimeFailure> {
        let encoder = &self.encoder_config;
        if self.architecture_type != "uni-encoder"
            || ![(LABEL_TOKEN_ID, TEXT_TOKEN_ID, PAD_TOKEN_ID)].contains(&(
                self.class_token_index,
                self.text_token_index,
                self.pad_token_id,
            ))
            || ![384, 768, 1024].contains(&self.hidden_size)
            || self.max_num_classes != shape.label_capacity
            || ![50_370, 50_371].contains(&encoder.vocab_size)
            || encoder.hidden_size != self.hidden_size
            || ![(384, 10, 6, 576), (768, 22, 12, 1152), (1024, 28, 16, 2624), (384, 22, 6, 1152)]
                .contains(&(
                    encoder.hidden_size,
                    encoder.num_hidden_layers,
                    encoder.num_attention_heads,
                    encoder.intermediate_size,
                ))
            || self.class_token_pooling.as_deref().is_some_and(|pooling| {
                pooling
                    != match shape.class_token_pooling {
                        LatticeClassTokenPooling::First => "first",
                        LatticeClassTokenPooling::Average => "average",
                    }
            })
            || !["mlp", "simple"].contains(&self.scorer_type.as_str())
            || self.normalize_features
            || self.layer_wise
            || self.squeeze_layers
            || self.extract_text_features
            || encoder.max_position_embeddings < shape.sequence_length
            || encoder.global_attn_every_n_layers != 3
            || encoder.local_attention != 128
        {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
        Ok(())
    }
}
