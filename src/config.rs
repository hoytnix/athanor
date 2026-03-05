use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AthanorConfig {
    pub gemini_api_key: Option<String>,
    #[serde(default = "default_model")]
    pub default_model: String,
}

fn default_model() -> String {
    "gemini-3.1-pro-preview-customtools".to_string()
}

pub fn load_config() -> AthanorConfig {
    let files = ["athanor.yaml", "athanor.yml"];
    for file in files {
        if Path::new(file).exists() {
            if let Ok(content) = fs::read_to_string(file) {
                if let Ok(config) = serde_yaml::from_str::<AthanorConfig>(&content) {
                    return config;
                }
            }
        }
    }
    AthanorConfig::default()
}

pub fn calculate_cost(input_tokens: i32, output_tokens: i32) -> f64 {
    let input_rate: f64 = if input_tokens <= 200000 { 2.0 / 1_000_000.0 } else { 4.0 / 1_000_000.0 };
    let output_rate: f64 = if output_tokens <= 200000 { 12.0 / 1_000_000.0 } else { 18.0 / 1_000_000.0 };
    
    (input_tokens as f64 * input_rate) + (output_tokens as f64 * output_rate)
}
