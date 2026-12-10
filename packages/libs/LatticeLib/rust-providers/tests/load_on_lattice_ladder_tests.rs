//! The lattice classifier's ladder load, on an injected attempt and a local
//! record. No device is made.

use crate::support::{backend, descriptor};
use lattice_lib_providers::{load_on_lattice_ladder, LatticeClassifierShape, LATTICE_CLASSIFIER_ARCHITECTURE};
use model_runtime_kit::ModelComputeUnit::{Cpu, Gpu, NeuralEngine};
use model_runtime_kit::RuntimeFailure::{AssetMismatch, InferenceFailed};
use model_runtime_kit::{ModelComputeUnit, ModelPlacement, ModelPlacements, ModelRuntimeBackend, RuntimeFailure};

#[test]
fn ladder_load_rows() {
    let cpu_after_gpu = ModelPlacement {
        model: "gliclass classifier".into(),
        requested_unit: Gpu,
        unit: Cpu,
        fallback_reason: Some(format!("gpu: {}", RuntimeFailure::InferenceFailed)),
    };
    // (name, available, gpu failure, cpu failure, expected error, units attempted, placements recorded)
    type Row<'a> = (&'a str, &'a [ModelComputeUnit], Option<RuntimeFailure>, Option<RuntimeFailure>,
        Option<RuntimeFailure>, Vec<ModelComputeUnit>, Vec<ModelPlacement>);
    let rows: [Row; 3] = [
        ("a gpu failure loads on the cpu", &[Gpu, Cpu], Some(InferenceFailed), None, None,
            vec![Gpu, Cpu], vec![cpu_after_gpu.clone()]),
        ("every rung failing errors with the last error", &[Gpu, Cpu], Some(InferenceFailed), Some(AssetMismatch),
            Some(AssetMismatch), vec![Gpu, Cpu], vec![]),
        ("gpu-preferred never asks the engine", &[NeuralEngine, Gpu, Cpu], Some(InferenceFailed), None, None,
            vec![Gpu, Cpu], vec![cpu_after_gpu]),
    ];
    let lattice = descriptor(LATTICE_CLASSIFIER_ARCHITECTURE, "classification", "/unused/tokenizer.json");
    for (name, available, gpu, cpu, expected, attempts, placements) in rows {
        let record = ModelPlacements::default();
        let mut seen = Vec::new();
        let loaded = load_on_lattice_ladder(&lattice, available, &record, |unit, given| {
            assert_eq!(given.architecture, "fdc-lattice-gliclass-candle", "{name}");
            seen.push(unit);
            let failure = match unit { Gpu => gpu.clone(), Cpu => cpu.clone(), NeuralEngine => None };
            let stub: Box<dyn ModelRuntimeBackend> = Box::new(backend(LatticeClassifierShape::PINNED_CLASSIFIER, vec![]).0);
            failure.map_or(Ok(stub), Err)
        });
        assert_eq!(loaded.err(), expected, "{name}");
        assert_eq!(seen, attempts, "{name}");
        assert_eq!(record.all(), placements, "{name}");
    }
}
