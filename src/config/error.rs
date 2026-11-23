use std::fmt;

#[derive(Debug)]
pub enum ConfigError {
    EmptyValue(&'static str),
    InvalidBool { key: &'static str, value: String },
    InvalidOffsetReset(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::EmptyValue(key) => {
                write!(f, "environment variable '{key}' cannot be empty")
            }
            ConfigError::InvalidBool { key, value } => {
                write!(
                    f,
                    "invalid boolean '{value}' for environment variable '{key}'"
                )
            }
            ConfigError::InvalidOffsetReset(val) => {
                write!(
                    f,
                    "invalid KAFKA_AUTO_OFFSET_RESET '{val}' (expected 'earliest' or 'latest')"
                )
            }
        }
    }
}

impl std::error::Error for ConfigError {}