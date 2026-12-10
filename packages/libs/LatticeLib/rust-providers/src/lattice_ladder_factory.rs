use std::sync::Arc;

use candle_core::Device;
use model_runtime_kit::{ModelComputeUnit, ModelPackageDescriptor, ModelPlacements, RuntimeFailure};

use crate::lattice_classifier_factory::LatticeClassifierFactory;
use crate::load_lattice_classifier::load_lattice_classifier;
use crate::load_on_lattice_ladder::load_on_lattice_ladder;

/// The lattice classifier's factory on ModelRuntimeKit's compute ladder, GPU
/// preferred: Metal device 0 then the CPU on macOS, the CPU elsewhere. Each
/// rung is a fresh load on its device; a device that cannot be made is that
/// rung's failure. The placement is recorded in `ModelPlacements::shared()`
/// under `LATTICE_CLASSIFIER_LOAD_LABEL`, with one stderr line per load.
pub fn lattice_ladder_factory() -> LatticeClassifierFactory {
    LatticeClassifierFactory::with_load(Arc::new(|descriptor: &ModelPackageDescriptor| {
        load_on_lattice_ladder(descriptor, available_units(), ModelPlacements::shared(), |unit, descriptor| {
            load_lattice_classifier(descriptor, &device(unit)?)
        })
    }))
}

/// The units this build has a Candle backend for, in ladder order. Candle has
/// no Neural Engine backend, and a GPU backend (Metal) only on macOS.
fn available_units() -> &'static [ModelComputeUnit] {
    #[cfg(target_os = "macos")]
    {
        &[ModelComputeUnit::Gpu, ModelComputeUnit::Cpu]
    }
    #[cfg(not(target_os = "macos"))]
    {
        &[ModelComputeUnit::Cpu]
    }
}

/// The Candle device of `unit`; `UnavailableBackend` when it cannot be made.
fn device(unit: ModelComputeUnit) -> Result<Device, RuntimeFailure> {
    match unit {
        #[cfg(target_os = "macos")]
        ModelComputeUnit::Gpu => Device::new_metal(0).map_err(|_| RuntimeFailure::UnavailableBackend),
        ModelComputeUnit::Cpu => Ok(Device::Cpu),
        _ => Err(RuntimeFailure::UnavailableBackend),
    }
}
