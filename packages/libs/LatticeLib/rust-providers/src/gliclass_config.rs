use serde::Deserialize;

use crate::limits::PAD_TOKEN_ID;

/// The GLiClass `config.json` fields the runtime reads.
#[derive(Debug, Deserialize)]
pub(crate) struct GliclassConfig {
    pub(crate) architecture_type: String,
    pub(crate) class_token_index: u32,
    pub(crate) text_token_index: u32,
    #[serde(default = "default_pad")]
    pub(crate) pad_token_id: u32,
    pub(crate) hidden_size: usize,
    pub(crate) max_num_classes: usize,
    #[serde(default)]
    pub(crate) use_segment_embeddings: bool,
    pub(crate) class_token_pooling: Option<String>,
    #[serde(default = "default_scorer")]
    pub(crate) scorer_type: String,
    #[serde(default)]
    pub(crate) extract_text_features: bool,
    #[serde(default)]
    pub(crate) normalize_features: bool,
    #[serde(default)]
    pub(crate) layer_wise: bool,
    #[serde(default)]
    pub(crate) squeeze_layers: bool,
    pub(crate) encoder_config: EncoderConfig,
}

/// The ModernBERT encoder fields of `config.json`'s `encoder_config`.
#[derive(Debug, Deserialize)]
pub(crate) struct EncoderConfig {
    pub(crate) vocab_size: usize,
    pub(crate) hidden_size: usize,
    pub(crate) num_hidden_layers: usize,
    pub(crate) num_attention_heads: usize,
    pub(crate) intermediate_size: usize,
    pub(crate) max_position_embeddings: usize,
    pub(crate) layer_norm_eps: f64,
    pub(crate) global_attn_every_n_layers: usize,
    pub(crate) global_rope_theta: f64,
    pub(crate) local_attention: usize,
    pub(crate) local_rope_theta: f64,
}

fn default_pad() -> u32 {
    PAD_TOKEN_ID
}

fn default_scorer() -> String {
    "simple".into()
}
