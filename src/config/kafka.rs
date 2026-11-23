use crate::config::error::ConfigError;
use std::env;

pub struct Config {
    pub brokers: String,
    pub group_id: String,
    pub topics: Vec<String>,
    pub auto_offset_reset: String,
    pub enable_auto_commit: bool,
}

fn get_value_from_env(key: &str, default: String) -> String {
    let value = match env::var(key) {
        Ok(v) => v,
        Err(_) => default,
    };
    return value;
}

impl Config {
    pub fn form_env() -> Result<Self, ConfigError> {
        let brokers = get_value_from_env("KAFKA_BROKERS", "localhost:9092".to_string());
        if brokers.trim().is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_BROKERS"));
        }

        let group_id = get_value_from_env("KAFKA_GROUP_ID", "pipleine-consumer".to_string());

        if group_id.trim().is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_GROUP_ID"));
        }

        let raw_topics = get_value_from_env("KAFKA_TOPICS", "events".to_string());

        let topics: Vec<String> = raw_topics
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        if topics.is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_TOPICS"));
        }

        let auto_offset_reset =
            get_value_from_env("KAFKA_AUTO_OFFSET_RESET", "earliest".to_string())
                .trim()
                .to_lowercase();
        if auto_offset_reset != "earliest" && auto_offset_reset != "latest" {
            return Err(ConfigError::InvalidOffsetReset(auto_offset_reset));
        }

        let enable_auto_commit = match env::var("KAFKA_ENABLE_AUTO_COMMIT") {
            Ok(value) => match value.trim().to_lowercase().as_str() {
                "true" | "1" => true,
                "false" | "0" => false,
                _ => {
                    return Err(ConfigError::InvalidBool {
                        key: "KAFKA_ENABLE_AUTO_COMMIT",
                        value: value,
                    });
                }
            },
            Err(_) => false,
        };

        Ok(Self {
            brokers: brokers.trim().to_string(),
            group_id: group_id.trim().to_string(),
            topics,
            auto_offset_reset,
            enable_auto_commit,
        })
    }

    pub fn from_value(
        brokers: String,
        group_id: String,
        topics: Vec<String>,
        auto_offset_reset: String,
        enable_auto_commit: bool,
    ) -> Result<Self, ConfigError> {
        if brokers.trim().is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_BROKERS"));
        } else if group_id.trim().is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_GROUP_ID"));
        } else if auto_offset_reset.trim().is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_AUTO_OFFSET_RESET"));
        }
        let topics = topics
            .iter()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect::<Vec<String>>();
        if topics.is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_TOPICS"));
        }

        if auto_offset_reset.to_lowercase() != "earliest"
            && auto_offset_reset.to_lowercase() != "latest"
        {
            return Err(ConfigError::InvalidOffsetReset(auto_offset_reset));
        }

        Ok(Self {
            brokers,
            group_id,
            topics,
            auto_offset_reset: auto_offset_reset.to_lowercase(),
            enable_auto_commit,
        })
    }
}
