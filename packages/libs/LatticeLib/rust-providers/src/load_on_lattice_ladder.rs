use model_runtime_kit::{
    load_on_ladder, ModelComputeUnit, ModelPackageDescriptor, ModelPlacements, ModelRuntimeBackend, RuntimeFailure,
};

use crate::lattice_classifier_load_label::LATTICE_CLASSIFIER_LOAD_LABEL;

/// One load of `descriptor` on the compute ladder from the GPU down, over the
/// units in `available`: `attempt` runs on each rung until one succeeds. The
/// placement is recorded in `record` under `LATTICE_CLASSIFIER_LOAD_LABEL`, and
/// the load is logged as one stderr line, its placement or its failure.
///
/// Errors with the last attempted rung's error when every rung fails, and with
/// `UnavailableBackend` when no rung from the GPU is in `available`; nothing is
/// recorded then.
pub fn load_on_lattice_ladder(
    descriptor: &ModelPackageDescriptor,
    available: &[ModelComputeUnit],
    record: &ModelPlacements,
    mut attempt: impl FnMut(ModelComputeUnit, &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>,
) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
    let loaded = load_on_ladder(
        LATTICE_CLASSIFIER_LOAD_LABEL,
        ModelComputeUnit::Gpu,
        available,
        record,
        || RuntimeFailure::UnavailableBackend,
        |unit| attempt(unit, descriptor),
    );
    match &loaded {
        Ok((_, placement)) => eprintln!("mootx01: lattice classifier {placement}"),
        Err(error) => eprintln!(
            "mootx01: lattice classifier {LATTICE_CLASSIFIER_LOAD_LABEL}: every unit from gpu failed: {error}"
        ),
    }
    loaded.map(|(backend, _)| backend)
}
