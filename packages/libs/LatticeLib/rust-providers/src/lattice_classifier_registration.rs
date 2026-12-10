use model_runtime_kit::{mootai_wire, BackendRegistration, ModelRuntimeBackendFactory};

use crate::lattice_classifier_architecture::LATTICE_CLASSIFIER_ARCHITECTURE;
use crate::lattice_ladder_factory::lattice_ladder_factory;

/// The lattice classifier as a mootai host registration, named after its
/// architecture. It matches only classification packages of
/// `LATTICE_CLASSIFIER_ARCHITECTURE`, so no other model (another GLiClass
/// package, a finder member) shares its loader. A load validates the package's
/// assets (the wire), then the factory checks the descriptor and validates the
/// assets again, then loads on the compute ladder (`lattice_ladder_factory`).
pub fn lattice_classifier_registration() -> BackendRegistration {
    let factory = lattice_ladder_factory();
    BackendRegistration {
        name: LATTICE_CLASSIFIER_ARCHITECTURE.into(),
        matches: Box::new(|descriptor| {
            descriptor.architecture == LATTICE_CLASSIFIER_ARCHITECTURE
                && descriptor.supported_task_kinds.contains("classification")
        }),
        load: mootai_wire::backend_loader(move |descriptor, _| factory.load(descriptor)),
    }
}
