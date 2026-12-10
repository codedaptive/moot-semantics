//! The factory's descriptor check (Swift twins:
//! `LatticeClassifierFactoryTests.descriptorCheck`, and FactExtractionKit's
//! `missingAssetFailsAtOnce` in `FinderEngineTests.swift`). The load step
//! panics, so a refused descriptor never reaches a model load; a ladder-built
//! factory fails a missing asset before any rung is attempted.

use crate::support::descriptor;
use lattice_lib_providers::{
    load_on_lattice_ladder, LatticeClassifierFactory, LatticeModelLoad, LATTICE_CLASSIFIER_ARCHITECTURE,
};
use model_runtime_kit::ModelComputeUnit::{Cpu, Gpu};
use model_runtime_kit::{
    ModelPackageDescriptor, ModelPlacements, ModelRuntimeBackend, ModelRuntimeBackendFactory, RuntimeFailure,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn factory_answers_only_the_lattice_architecture() {
    assert_eq!(LATTICE_CLASSIFIER_ARCHITECTURE, "fdc-lattice-gliclass-candle");
    let load: LatticeModelLoad = Arc::new(|_: &ModelPackageDescriptor| -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        panic!("load must not run for a refused descriptor")
    });
    let factory = LatticeClassifierFactory::with_load(load);
    let missing = "/nonexistent/lattice-classifier/tokenizer.json";
    let rows = [
        ("other architecture", "gliclass-candle", "classification", RuntimeFailure::UnsupportedPackage),
        ("CoreAI architecture", "fdc-lattice-gliclass-coreai", "classification", RuntimeFailure::UnsupportedPackage),
        ("generation task", LATTICE_CLASSIFIER_ARCHITECTURE, "generation", RuntimeFailure::UnsupportedPackage),
        ("missing asset", "fdc-lattice-gliclass-candle", "classification", RuntimeFailure::AssetMismatch),
    ];
    for (name, architecture, task, expected) in rows {
        assert_eq!(factory.load(&descriptor(architecture, task, missing)).err(), Some(expected), "{name}");
    }

    let record = Arc::new(ModelPlacements::default());
    let calls = Arc::new(AtomicUsize::new(0));
    let ladder = LatticeClassifierFactory::with_load({
        let (record, calls) = (record.clone(), calls.clone());
        Arc::new(move |given: &ModelPackageDescriptor| {
            load_on_lattice_ladder(given, &[Gpu, Cpu], &record, |_, _| {
                calls.fetch_add(1, Ordering::SeqCst);
                Err(RuntimeFailure::InferenceFailed)
            })
        })
    });
    let lattice = descriptor("fdc-lattice-gliclass-candle", "classification", missing);
    assert_eq!(ladder.load(&lattice).err(), Some(RuntimeFailure::AssetMismatch), "ladder: missing asset");
    assert_eq!(calls.load(Ordering::SeqCst), 0, "ladder: no rung attempted");
    assert!(record.all().is_empty(), "ladder: nothing recorded");
}
