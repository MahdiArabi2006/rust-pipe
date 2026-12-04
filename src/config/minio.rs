use crate::config::error::ConfigError;

#[derive(Debug, Clone)]
pub struct MinioConfig {
    pub endpoint_url: String,
    pub access_key: String,
    pub secret_key: String,
    pub bucket: String,
    pub region: String,
}

impl MinioConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            endpoint_url: std::env::var("MINIO_ENDPOINT")
                .unwrap_or_else(|_| "http://localhost:9000".to_string()),
            access_key: std::env::var("MINIO_ACCESS_KEY")?,
            secret_key: std::env::var("MINIO_SECRET_KEY")?,
            bucket: std::env::var("MINIO_BUCKET").unwrap_or_else(|_| "pipe-bucket".to_string()),
            region: std::env::var("MINIO_REGION").unwrap_or_else(|_| "us-east-1".to_string()),
        })
    }
}
