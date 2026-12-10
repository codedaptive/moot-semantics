use std::sync::Arc;

use candle_core::Device;
use model_runtime_kit::{
    ModelPackageDescriptor, ModelRuntimeBackend, ModelRuntimeBackendFactory, RuntimeFailure,
};

use crate::lattice_classifier_architecture::LATTICE_CLASSIFIER_ARCHITECTURE;
use crate::lattice_model_load::LatticeModelLoad;
use crate::load_lattice_classifier::load_lattice_classifier;

/// Factory for the lattice classifier's Candle package. It refuses any package
/// that is not a classification package of `LATTICE_CLASSIFIER_ARCHITECTURE`,
/// validates the assets, then runs its load step. The device is the caller's
/// choice: `on_device` loads on one device and nowhere else; `with_load` runs a
/// caller-supplied load step. `lattice_ladder_factory` builds one that loads
/// on the compute ladder.
#[derive(Clone)]
pub struct LatticeClassifierFactory {
    load: LatticeModelLoad,
}

impl LatticeClassifierFactory {
    /// A factory that loads every package on `device`.
    pub fn on_device(device: Device) -> Self {
        Self {
            load: Arc::new(move |descriptor: &ModelPackageDescriptor| {
                load_lattice_classifier(descriptor, &device)
            }),
        }
    }

    /// A factory that loads with `load` once a descriptor has passed its checks.
    pub fn with_load(load: LatticeModelLoad) -> Self {
        Self { load }
    }
}

impl std::fmt::Debug for LatticeClassifierFactory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LatticeClassifierFactory").finish_non_exhaustive()
    }
}

impl ModelRuntimeBackendFactory for LatticeClassifierFactory {
    fn load(
        &self,
        descriptor: &ModelPackageDescriptor,
    ) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        if descriptor.architecture != LATTICE_CLASSIFIER_ARCHITECTURE
            || !descriptor.supported_task_kinds.contains("classification")
        {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
        descriptor.validate_assets()?;
        (self.load)(descriptor)
    }
}
