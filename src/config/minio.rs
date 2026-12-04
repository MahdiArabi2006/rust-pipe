use crate::config::error::ConfigError;
use std::env;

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
pub struct MinioConfig {
    pub endpoint_url: NonEmptyString,
    pub access_key: NonEmptyString,
    pub secret_key: NonEmptyString,
    pub bucket: NonEmptyString,
    pub region: NonEmptyString,
}

#[derive(Debug, Default, Clone)]
pub struct MinioConfigBuilder {
    endpoint_url: Option<NonEmptyString>,
    access_key: Option<NonEmptyString>,
    secret_key: Option<NonEmptyString>,
    bucket: Option<NonEmptyString>,
    region: Option<NonEmptyString>,
}

impl MinioConfigBuilder {
    pub fn new() -> Self {
        Self {
            endpoint_url: None,
            access_key: None,
            secret_key: None,
            bucket: None,
            region: None,
        }
    }

    pub fn endpoint_url<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<NonEmptyString, Error = ConfigError>,
    {
        self.endpoint_url = Some(value.try_into()?);
        Ok(self)
    }

    pub fn access_key<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<NonEmptyString, Error = ConfigError>,
    {
        self.access_key = Some(value.try_into()?);
        Ok(self)
    }

    pub fn secret_key<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<NonEmptyString, Error = ConfigError>,
    {
        self.secret_key = Some(value.try_into()?);
        Ok(self)
    }

    pub fn bucket<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<NonEmptyString, Error = ConfigError>,
    {
        self.bucket = Some(value.try_into()?);
        Ok(self)
    }

    pub fn region<V>(mut self, value: V) -> Result<Self, ConfigError>
    where
        V: TryInto<NonEmptyString, Error = ConfigError>,
    {
        self.region = Some(value.try_into()?);
        Ok(self)
    }

    pub fn build(self) -> Result<MinioConfig, ConfigError> {
        Ok(MinioConfig {
            endpoint_url: self
                .endpoint_url
                .ok_or(ConfigError::MissingField("endpoint_url"))?,
            access_key: self
                .access_key
                .ok_or(ConfigError::MissingField("access_key"))?,
            secret_key: self
                .secret_key
                .ok_or(ConfigError::MissingField("secret_key"))?,
            bucket: self.bucket.ok_or(ConfigError::MissingField("bucket"))?,
            region: self.region.ok_or(ConfigError::MissingField("region"))?,
        })
    }
}

fn env_or_default(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

impl MinioConfig {
    pub fn builder() -> MinioConfigBuilder {
        MinioConfigBuilder::new()
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        let endpoint_url_raw = env_or_default("MINIO_ENDPOINT", "http://localhost:9000");
        let access_key_raw = std::env::var("MINIO_ACCESS_KEY")
            .map_err(|_| ConfigError::MissingField("MINIO_ACCESS_KEY"))?;
        let secret_key_raw = std::env::var("MINIO_SECRET_KEY")
            .map_err(|_| ConfigError::MissingField("MINIO_SECRET_KEY"))?;
        let bucket_raw = env_or_default("MINIO_BUCKET", "pipe-bucket");
        let region_raw = env_or_default("MINIO_REGION", "us-east-1");

        let builder = Self::builder()
            .endpoint_url(endpoint_url_raw)?
            .access_key(access_key_raw)?
            .secret_key(secret_key_raw)?
            .bucket(bucket_raw)?
            .region(region_raw)?;

        builder.build()
    }
}
