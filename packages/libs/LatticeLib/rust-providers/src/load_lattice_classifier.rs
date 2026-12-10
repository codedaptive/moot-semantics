use candle_core::{DType, Device};
use candle_nn::VarBuilder;
use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};

use crate::candle_lattice_scorer::CandleLatticeScorer;
use crate::find_asset::find_asset;
use crate::gliclass_config::GliclassConfig;
use crate::gliclass_model::GliclassModel;
use crate::inference_failure::inference_failure;
use crate::lattice_classifier_backend::LatticeClassifierBackend;
use crate::lattice_classifier_shape::LatticeClassifierShape;
use crate::load_prompt_tokenizer::load_prompt_tokenizer;

/// One load of a validated lattice classifier package on `device`: the pinned
/// ModernBERT GLiClass graph under `LatticeClassifierShape::PINNED_CLASSIFIER`.
/// A config whose encoder is `deberta-v2` or `mt5` is `UnsupportedPackage`;
/// only the ModernBERT path runs here.
pub fn load_lattice_classifier(
    descriptor: &ModelPackageDescriptor,
    device: &Device,
) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
    let weights = find_asset(descriptor, ".safetensors")?;
    let tokenizer_path = find_asset(descriptor, "tokenizer.json")?;
    let config_path = find_asset(descriptor, "config.json")?;
    let shape = LatticeClassifierShape::PINNED_CLASSIFIER;
    let config_bytes = std::fs::read(&config_path).map_err(|_| RuntimeFailure::AssetMismatch)?;
    let config_value: serde_json::Value =
        serde_json::from_slice(&config_bytes).map_err(|_| RuntimeFailure::AssetMismatch)?;
    if matches!(
        config_value["encoder_config"]["model_type"].as_str(),
        Some("deberta-v2" | "mt5")
    ) {
        return Err(RuntimeFailure::UnsupportedPackage);
    }
    let config: GliclassConfig =
        serde_json::from_slice(&config_bytes).map_err(|_| RuntimeFailure::AssetMismatch)?;
    config.validate(&shape)?;
    let tokenizer = load_prompt_tokenizer(&tokenizer_path)?;

    // The checkpoint is read-only and memory-mapped by Candle. The unsafe
    // call is confined to the validated local asset path.
    let vb = unsafe { VarBuilder::from_mmaped_safetensors(&[weights], DType::F32, device) }
        .map_err(inference_failure)?;
    let model = GliclassModel::load(vb, &config).map_err(inference_failure)?;
    let scorer = CandleLatticeScorer {
        model,
        device: device.clone(),
        shape,
    };
    Ok(Box::new(LatticeClassifierBackend {
        scorer: Some(Box::new(scorer)),
        tokenizer,
        shape,
        class_token_id: config.class_token_index,
        text_token_id: config.text_token_index,
    }))
}
