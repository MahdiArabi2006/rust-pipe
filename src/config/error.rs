use std::env::VarError;
use std::fmt;

#[derive(Debug)]
pub enum ConfigError {
    EmptyValue(&'static str),
    InvalidBool { key: &'static str, value: String },
    InvalidOffsetReset(String),
    Var(VarError),
    MissingField(&'static str),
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
            ConfigError::Var(error) => {
                write!(f, "Invalid environment variable error: {error}")
            }
            ConfigError::MissingField(key) => {
                write!(f, "missing field in env '{key}'")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<VarError> for ConfigError {
    fn from(error: VarError) -> Self {
        ConfigError::Var(error)
    }
}
