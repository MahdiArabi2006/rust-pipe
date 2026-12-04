use std::env;

use crate::config::error::ConfigError;

#[derive(Debug, Clone)]
pub struct RabbitmqConfig {
    pub url: String,
    pub queue: String,
    pub consumer_tag: String,
}

impl RabbitmqConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        let host = env::var("RABBITMQ_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("RABBITMQ_AMQP_PORT").unwrap_or_else(|_| "5672".to_string());
        let user = env::var("RABBITMQ_USER").unwrap_or_else(|_| "guest".to_string());
        let password = env::var("RABBITMQ_PASSWORD").unwrap_or_else(|_| "guest".to_string());
        let queue = env::var("RABBITMQ_QUEUE").unwrap_or_else(|_| "pipe.queue".to_string());
        let consumer_tag =
            env::var("RABBITMQ_CONSUMER_TAG").unwrap_or_else(|_| "pipe-rust-consumer".to_string());

        let url = env::var("RABBITMQ_URL")
            .unwrap_or_else(|_| format!("amqp://{user}:{password}@{host}:{port}/%2f"));

        Ok(Self {
            url,
            queue,
            consumer_tag,
        })
    }
}
