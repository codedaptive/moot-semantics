//! The lattice classifier's mootai host registration: it serves its own
//! architecture's classification packages and nothing else.

use crate::support::descriptor;
use lattice_lib_providers::{lattice_classifier_registration, LATTICE_CLASSIFIER_ARCHITECTURE};
use model_runtime_kit::{ModelHostError, ModelHostLoaders};

#[test]
fn registration_serves_only_the_lattice_architecture() {
    let registration = lattice_classifier_registration();
    assert_eq!(registration.name, "fdc-lattice-gliclass-candle");
    let missing = "/nonexistent/lattice-classifier/tokenizer.json";
    let rows = [
        ("lattice classifier", LATTICE_CLASSIFIER_ARCHITECTURE, "classification", true),
        ("FactExtractionKit classifier", "gliclass-candle", "classification", false),
        ("finder member", "gliclass-finder-member-v1", "classification", false),
        ("generation task", LATTICE_CLASSIFIER_ARCHITECTURE, "generation", false),
    ];
    for (name, architecture, task, expected) in rows {
        assert_eq!((registration.matches)(&descriptor(architecture, task, missing)), expected, "{name}");
    }

    let mut loaders = ModelHostLoaders::default();
    loaders.register_backend(lattice_classifier_registration());
    for (name, architecture, task, expected) in rows {
        let loader = loaders.backend_loader_for(&descriptor(architecture, task, missing));
        assert_eq!(loader.is_some(), expected, "{name}: served");
    }
    let lattice = descriptor(LATTICE_CLASSIFIER_ARCHITECTURE, "classification", missing);
    let loaded = loaders.backend_loader_for(&lattice).map(|load| load(&lattice, None).err());
    assert_eq!(loaded, Some(Some(ModelHostError::Failed("assetMismatch".into()))));
}
