//! RON configuration loading

use std::path::Path;
use serde::de::DeserializeOwned;

/// Load a RON configuration file
pub fn load_ron_config<T: DeserializeOwned>(path: impl AsRef<Path>) -> Result<T, ConfigError> {
    let content = std::fs::read_to_string(path.as_ref())
        .map_err(|e| ConfigError::Io(e.to_string()))?;

    ron::from_str(&content)
        .map_err(|e| ConfigError::Parse(e.to_string()))
}

/// Error type for configuration loading
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(String),
    #[error("Parse error: {0}")]
    Parse(String),
}
