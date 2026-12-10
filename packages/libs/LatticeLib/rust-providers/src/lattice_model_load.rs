use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};

/// The caller-supplied load step `LatticeClassifierFactory` runs once a
/// descriptor has passed its checks. `lattice_ladder_factory` supplies the
/// compute-ladder load step.
pub type LatticeModelLoad = std::sync::Arc<
    dyn Fn(&ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>
        + Send
        + Sync,
>;
