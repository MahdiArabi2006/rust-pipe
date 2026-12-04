use std::env;

use crate::config::error::ConfigError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonEmptyString(String);

impl NonEmptyString {
    pub fn into_inner(self) -> String {
        self.0
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for NonEmptyString {
    type Error = ConfigError;

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(ConfigError::EmptyValue(
                "make sure not passing empty string in env",
            ));
        }
        Ok(Self(trimmed.to_string()))
    }
}

impl TryFrom<String> for NonEmptyString {
    type Error = ConfigError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::try_from(raw.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RabbitmqConfig {
    pub url: NonEmptyString,
    pub queue: NonEmptyString,
    pub consumer_tag: NonEmptyString,
}

#[derive(Debug, Default, Clone)]
pub struct RabbitmqConfigBuilder {
    url: Option<NonEmptyString>,
    queue: Option<NonEmptyString>,
    consumer_tag: Option<NonEmptyString>,
}

impl RabbitmqConfigBuilder {
    pub fn new() -> Self {
        Self {
            url: None,
            queue: None,
            consumer_tag: None,
        }
    }

    pub fn url<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<NonEmptyString, Error = ConfigError>,
    {
        self.url = Some(value.try_into()?);
        Ok(self)
    }

    pub fn consumer_tag<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<NonEmptyString, Error = ConfigError>,
    {
        self.consumer_tag = Some(value.try_into()?);
        Ok(self)
    }

    pub fn queue<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<NonEmptyString, Error = ConfigError>,
    {
        self.queue = Some(value.try_into()?);
        Ok(self)
    }

    pub fn build(self) -> Result<RabbitmqConfig, ConfigError> {
        Ok(RabbitmqConfig {
            url: self.url.ok_or(ConfigError::MissingField("url"))?,
            queue: self.queue.ok_or(ConfigError::MissingField("queue"))?,
            consumer_tag: self
                .consumer_tag
                .ok_or(ConfigError::MissingField("consumer_tag"))?,
        })
    }
}

fn env_or_default(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

impl RabbitmqConfig {
    pub fn builder() -> RabbitmqConfigBuilder {
        RabbitmqConfigBuilder::new()
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        let host = env::var("RABBITMQ_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("RABBITMQ_AMQP_PORT").unwrap_or_else(|_| "5672".to_string());
        let user = env::var("RABBITMQ_USER").unwrap_or_else(|_| "guest".to_string());
        let password = env::var("RABBITMQ_PASSWORD").unwrap_or_else(|_| "guest".to_string());
        let queue_raw = env::var("RABBITMQ_QUEUE").unwrap_or_else(|_| "pipe.queue".to_string());
        let consumer_tag_raw =
            env::var("RABBITMQ_CONSUMER_TAG").unwrap_or_else(|_| "pipe-rust-consumer".to_string());

        let url_raw = env::var("RABBITMQ_URL")
            .unwrap_or_else(|_| format!("amqp://{user}:{password}@{host}:{port}/%2f"));

        let builder = Self::builder()
            .url(url_raw)?
            .queue(queue_raw)?
            .consumer_tag(consumer_tag_raw)?;

        builder.build()
    }
}
