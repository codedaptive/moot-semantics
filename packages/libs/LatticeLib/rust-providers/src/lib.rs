//! LatticeLib's providers: the lattice classifier's GLiClass inference, run in
//! the process's mootai child. It is the Rust twin of Swift's
//! `LatticeLibProviders` target.
//!
//! The crate holds the Candle inference of the pinned ModernBERT GLiClass
//! checkpoint: prompt building, reserved markers, windowing, pooling spans,
//! the encoder graph, and pooling the maximum score across windows. The model
//! call sits behind `LatticeWindowScorer`, so tests run with fixed logits; the
//! vectors shared with Swift are LatticeLib's
//! `Tests/Conformance/gliclass_prompt_ids_v1.json`
//! and `gliclass_selector_v1.json`, over `gliclass_tokenizer_v1.json`.
//!
//! Where the model loads: `LatticeClassifierFactory::on_device` loads on one
//! device, `LatticeClassifierFactory::with_load` runs a caller-supplied load
//! step, and `lattice_ladder_factory` loads on ModelRuntimeKit's compute ladder
//! (GPU, then CPU), recording the placement in `ModelPlacements`.
//! `lattice_classifier_registration` is the mootai host's registration of the
//! classifier.
//!
//! Of the kits, it depends on LatticeLib and ModelRuntimeKit only, never on the
//! kits that host other classifiers. The `lattice-lib` crate itself takes on no model
//! runtime: a user of LatticeLib gets none unless they add this crate.

mod attention_masks;
mod candle_lattice_scorer;
mod check;
mod classification_windows;
mod diagnostics_enabled;
mod encoder_layer;
mod find_asset;
mod gliclass_config;
mod gliclass_config_validate;
mod gliclass_model;
mod gliclass_model_forward;
mod inference_failure;
mod label_pool;
mod label_window;
mod lattice_class_token_pooling;
mod lattice_classifier_architecture;
mod lattice_classifier_backend;
mod lattice_classifier_factory;
mod lattice_classifier_load_label;
mod lattice_classifier_registration;
mod lattice_classifier_shape;
mod lattice_classifier_window;
mod lattice_ladder_factory;
mod lattice_model_load;
mod lattice_window_scorer;
mod limits;
mod load_lattice_classifier;
mod load_on_lattice_ladder;
mod load_prompt_tokenizer;
mod projector;
mod prompt_ids;
mod reduce_window_scores;
mod reserved_marker;
mod reserved_markers;
mod rope;

#[cfg(test)]
mod attention_masks_tests;
#[cfg(test)]
mod classification_windows_tests;
#[cfg(test)]
mod gliclass_config_tests;
#[cfg(test)]
mod reduce_window_scores_tests;

pub use classification_windows::classification_windows;
pub use label_pool::label_pool;
pub use label_window::label_window;
pub use lattice_class_token_pooling::LatticeClassTokenPooling;
pub use lattice_classifier_architecture::LATTICE_CLASSIFIER_ARCHITECTURE;
pub use lattice_classifier_backend::LatticeClassifierBackend;
pub use lattice_classifier_factory::LatticeClassifierFactory;
pub use lattice_classifier_load_label::LATTICE_CLASSIFIER_LOAD_LABEL;
pub use lattice_classifier_registration::lattice_classifier_registration;
pub use lattice_classifier_shape::LatticeClassifierShape;
pub use lattice_classifier_window::LatticeClassifierWindow;
pub use lattice_ladder_factory::lattice_ladder_factory;
pub use lattice_model_load::LatticeModelLoad;
pub use lattice_window_scorer::LatticeWindowScorer;
pub use load_lattice_classifier::load_lattice_classifier;
pub use load_on_lattice_ladder::load_on_lattice_ladder;
pub use load_prompt_tokenizer::load_prompt_tokenizer;
pub use prompt_ids::prompt_ids;
pub use reserved_marker::reserved_marker;
pub use reserved_markers::RESERVED_MARKERS;
