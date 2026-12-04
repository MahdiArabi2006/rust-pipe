use crate::config::error::ConfigError;
use std::env;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brokers(String);

impl Brokers {
    pub fn into_inner(self) -> String {
        self.0
    }

    pub fn as_slice(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for Brokers {
    type Error = ConfigError;

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_BROKERS"));
        }
        Ok(Self(trimmed.to_string()))
    }
}

impl TryFrom<String> for Brokers {
    type Error = ConfigError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::try_from(raw.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupId(String);

impl GroupId {
    pub fn into_inner(self) -> String {
        self.0
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for GroupId {
    type Error = ConfigError;

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_GROUP_ID"));
        }
        Ok(Self(trimmed.to_string()))
    }
}

impl TryFrom<String> for GroupId {
    type Error = ConfigError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::try_from(raw.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topics(Vec<String>);

impl Topics {
    pub fn into_inner(self) -> Vec<String> {
        self.0
    }

    pub fn as_slice(&self) -> &[String] {
        &self.0
    }
}

impl TryFrom<&str> for Topics {
    type Error = ConfigError;

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        let list: Vec<String> = raw
            .split(',')
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(ToOwned::to_owned)
            .collect();

        if list.is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_TOPICS"));
        }
        Ok(Self(list))
    }
}

impl TryFrom<String> for Topics {
    type Error = ConfigError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::try_from(raw.as_str())
    }
}

impl TryFrom<Vec<String>> for Topics {
    type Error = ConfigError;

    fn try_from(list: Vec<String>) -> Result<Self, Self::Error> {
        let cleaned: Vec<String> = list
            .into_iter()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();

        if cleaned.is_empty() {
            return Err(ConfigError::EmptyValue("KAFKA_TOPICS"));
        }
        Ok(Self(cleaned))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoOffsetReset {
    Earliest,
    Latest,
}

impl AutoOffsetReset {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Earliest => "earliest",
            Self::Latest => "latest",
        }
    }
}

impl TryFrom<&str> for AutoOffsetReset {
    type Error = ConfigError;

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        let normalized = raw.trim().to_lowercase();
        match normalized.as_str() {
            "earliest" => Ok(Self::Earliest),
            "latest" => Ok(Self::Latest),
            _ => Err(ConfigError::InvalidOffsetReset(normalized)),
        }
    }
}

impl TryFrom<String> for AutoOffsetReset {
    type Error = ConfigError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::try_from(raw.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoCommit(bool);

impl AutoCommit {
    pub fn get(self) -> bool {
        self.0
    }
}

impl From<bool> for AutoCommit {
    fn from(value: bool) -> Self {
        Self(value)
    }
}

impl TryFrom<&str> for AutoCommit {
    type Error = ConfigError;

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        match raw.trim().to_lowercase().as_str() {
            "true" | "1" => Ok(Self(true)),
            "false" | "0" => Ok(Self(false)),
            _ => Err(ConfigError::InvalidBool {
                key: "KAFKA_ENABLE_AUTO_COMMIT",
                value: raw.to_string(),
            }),
        }
    }
}

impl TryFrom<String> for AutoCommit {
    type Error = ConfigError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        Self::try_from(raw.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaConfig {
    pub brokers: Brokers,
    pub group_id: GroupId,
    pub topics: Topics,
    pub auto_offset_reset: AutoOffsetReset,
    pub enable_auto_commit: AutoCommit,
}

#[derive(Debug, Default, Clone)]
pub struct KafkaConfigBuilder {
    brokers: Option<Brokers>,
    group_id: Option<GroupId>,
    topics: Option<Topics>,
    auto_offset_reset: Option<AutoOffsetReset>,
    enable_auto_commit: Option<AutoCommit>,
}

impl KafkaConfigBuilder {
    pub fn new() -> Self {
        Self {
            brokers: None,
            group_id: None,
            topics: None,
            auto_offset_reset: None,
            enable_auto_commit: None,
        }
    }

    pub fn brokers<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<Brokers, Error = ConfigError>,
    {
        self.brokers = Some(value.try_into()?);
        Ok(self)
    }

    pub fn group_id<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<GroupId, Error = ConfigError>,
    {
        self.group_id = Some(value.try_into()?);
        Ok(self)
    }

    pub fn topics<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<Topics, Error = ConfigError>,
    {
        self.topics = Some(value.try_into()?);
        Ok(self)
    }

    pub fn auto_offset_reset<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<AutoOffsetReset, Error = ConfigError>,
    {
        self.auto_offset_reset = Some(value.try_into()?);
        Ok(self)
    }

    pub fn enable_auto_commit<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<AutoCommit, Error = ConfigError>,
    {
        self.enable_auto_commit = Some(value.try_into()?);
        Ok(self)
    }

    pub fn build(self) -> Result<KafkaConfig, ConfigError> {
        Ok(KafkaConfig {
            brokers: self.brokers.ok_or(ConfigError::MissingField("brokers"))?,
            group_id: self.group_id.ok_or(ConfigError::MissingField("group_id"))?,
            topics: self.topics.ok_or(ConfigError::MissingField("topics"))?,
            auto_offset_reset: self
                .auto_offset_reset
                .ok_or(ConfigError::MissingField("auto_offset_reset"))?,
            enable_auto_commit: self
                .enable_auto_commit
                .ok_or(ConfigError::MissingField("enable_auto_commit"))?,
        })
    }
}

fn env_or_default(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

impl KafkaConfig {
    pub fn builder() -> KafkaConfigBuilder {
        KafkaConfigBuilder::new()
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        let brokers_raw = env_or_default("KAFKA_BROKERS", "localhost:9092");
        let group_id_raw = env_or_default("KAFKA_GROUP_ID", "pipeline-consumer");
        let topics_raw = env_or_default("KAFKA_TOPICS", "test");
        let offset_reset_raw = env_or_default("KAFKA_AUTO_OFFSET_RESET", "earliest");
        let auto_commit_raw = env_or_default("KAFKA_ENABLE_AUTO_COMMIT", "false");

        let builder = Self::builder()
            .brokers(brokers_raw.as_str())?
            .group_id(group_id_raw.as_str())?
            .topics(topics_raw.as_str())?
            .auto_offset_reset(offset_reset_raw.as_str())?
            .enable_auto_commit(auto_commit_raw.as_str())?;

        builder.build()
    }
}
