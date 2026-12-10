use model_runtime_kit::RuntimeFailure;

use crate::gliclass_config::GliclassConfig;
use crate::lattice_class_token_pooling::LatticeClassTokenPooling;
use crate::lattice_classifier_shape::LatticeClassifierShape;

fn config(max_num_classes: usize) -> GliclassConfig {
    config_with_pooling(max_num_classes, None)
}

fn config_value(max_num_classes: usize) -> serde_json::Value {
    serde_json::json!({
        "architecture_type": "uni-encoder", "class_token_index": 50368, "text_token_index": 50369,
        "hidden_size": 384, "max_num_classes": max_num_classes,
        "encoder_config": {"vocab_size": 50371, "hidden_size": 384, "num_hidden_layers": 10,
            "num_attention_heads": 6, "intermediate_size": 576, "max_position_embeddings": 7999,
            "layer_norm_eps": 1e-5, "global_attn_every_n_layers": 3, "global_rope_theta": 160000.0,
            "local_attention": 128, "local_rope_theta": 160000.0}
    })
}

fn config_with_pooling(max_num_classes: usize, pooling: Option<&str>) -> GliclassConfig {
    let mut value = config_value(max_num_classes);
    if let Some(pooling) = pooling {
        value["class_token_pooling"] = serde_json::json!(pooling);
    }
    serde_json::from_value(value).unwrap()
}

#[test]
fn pinned_config_pooling_must_agree_with_the_pinned_shape() {
    let shape = LatticeClassifierShape::PINNED_CLASSIFIER;
    assert!(config_with_pooling(25, None).validate(&shape).is_ok());
    assert!(config_with_pooling(25, Some("average")).validate(&shape).is_ok());
    for other in ["first", "max", "Average"] {
        assert_eq!(
            config_with_pooling(25, Some(other)).validate(&shape),
            Err(RuntimeFailure::UnsupportedPackage)
        );
    }
    assert_eq!(shape.class_token_pooling, LatticeClassTokenPooling::Average);
}

/// Swift reads no `config.json`, so the scorer refusal has no Swift twin.
#[test]
fn config_scorer_type_must_be_simple_or_mlp() {
    for (scorer, expected) in [
        (Some("simple"), Ok(())),
        (Some("mlp"), Ok(())),
        (None, Ok(())),
        (Some("dot-product"), Err(RuntimeFailure::UnsupportedPackage)),
        (Some("cross-attn"), Err(RuntimeFailure::UnsupportedPackage)),
    ] {
        let mut value = config_value(25);
        if let Some(scorer) = scorer {
            value["scorer_type"] = serde_json::json!(scorer);
        }
        let config: GliclassConfig = serde_json::from_value(value).unwrap();
        assert_eq!(
            config.validate(&LatticeClassifierShape::PINNED_CLASSIFIER),
            expected,
            "scorer_type {scorer:?}"
        );
    }
}

/// A ModernBERT package's text features come from position 0, so a
/// `config.json` that sets `extract_text_features` true is refused as an
/// unsupported package; absent or false still loads. Swift reads no
/// `config.json`, so this refusal has no Swift twin.
#[test]
fn config_that_sets_extract_text_features_true_is_refused() {
    let pinned = LatticeClassifierShape::PINNED_CLASSIFIER;
    let config_with_flag = |max_num_classes: usize, flag: Option<bool>| -> GliclassConfig {
        let mut value = serde_json::json!({
            "architecture_type": "uni-encoder", "class_token_index": 50368, "text_token_index": 50369,
            "hidden_size": 384, "max_num_classes": max_num_classes,
            "encoder_config": {"vocab_size": 50371, "hidden_size": 384, "num_hidden_layers": 10,
                "num_attention_heads": 6, "intermediate_size": 576, "max_position_embeddings": 7999,
                "layer_norm_eps": 1e-5, "global_attn_every_n_layers": 3, "global_rope_theta": 160000.0,
                "local_attention": 128, "local_rope_theta": 160000.0}
        });
        if let Some(flag) = flag {
            value["extract_text_features"] = serde_json::json!(flag);
        }
        serde_json::from_value(value).unwrap()
    };
    assert_eq!(
        config_with_flag(25, Some(true)).validate(&pinned),
        Err(RuntimeFailure::UnsupportedPackage)
    );
    assert!(config_with_flag(25, Some(false)).validate(&pinned).is_ok());
    assert!(config_with_flag(25, None).validate(&pinned).is_ok());
}

#[test]
fn max_num_classes_must_equal_the_package_label_capacity() {
    assert!(config(25).validate(&LatticeClassifierShape::PINNED_CLASSIFIER).is_ok());
    assert_eq!(
        config(20).validate(&LatticeClassifierShape::PINNED_CLASSIFIER),
        Err(RuntimeFailure::UnsupportedPackage)
    );
    let too_long = LatticeClassifierShape {
        sequence_length: 8000,
        ..LatticeClassifierShape::PINNED_CLASSIFIER
    };
    assert_eq!(config(25).validate(&too_long), Err(RuntimeFailure::UnsupportedPackage));
}
