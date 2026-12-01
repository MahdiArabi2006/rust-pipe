use crate::minio::error::MinioError;
use crate::{file::error::FileError, kafka::error::ConsumerError::JsonParsingError};
use rdkafka::error::KafkaError;
use std::{self, fmt, str};

#[derive(Debug)]
pub enum ConsumerError {
    Kafka(KafkaError),
    File(FileError),
    Utf8(str::Utf8Error),
    JsonParsingError(serde_json::Error),
    Minio(MinioError),
    Env(std::env::VarError),
    InvalidType,
    EmptyPayload,
}

impl ConsumerError {
    pub fn is_permanent(&self) -> bool {
        match self {
            ConsumerError::File(file_error) => file_error.is_permanent(),
            ConsumerError::Minio(minio_error) => minio_error.is_permanent(),
            JsonParsingError(_)
            | ConsumerError::Env(_)
            | ConsumerError::Utf8(_)
            | ConsumerError::InvalidType
            | ConsumerError::EmptyPayload => true,
            _ => false,
        }
    }
}

impl fmt::Display for ConsumerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConsumerError::Kafka(e) => write!(f, "Kafka error: {e}"),
            ConsumerError::Utf8(e) => write!(f, "Invalid UTF-8 payload: {e}"),
            ConsumerError::File(e) => write!(f, "File error: {e}"),
            ConsumerError::Minio(e) => write!(f, "MinIO error: {e}"),
            ConsumerError::Env(e) => write!(f, "Env error: {e}"),
            ConsumerError::JsonParsingError(e) => write!(f, "json parsing erorr: {e}"),
            ConsumerError::InvalidType => write!(f, "Message type is Invalid"),
            ConsumerError::EmptyPayload => write!(f, "Message payload is empty"),
        }
    }
}

impl std::error::Error for ConsumerError {}

impl From<KafkaError> for ConsumerError {
    fn from(e: KafkaError) -> Self {
        ConsumerError::Kafka(e)
    }
}

impl From<std::str::Utf8Error> for ConsumerError {
    fn from(e: std::str::Utf8Error) -> Self {
        ConsumerError::Utf8(e)
    }
}

impl From<FileError> for ConsumerError {
    fn from(e: FileError) -> Self {
        ConsumerError::File(e)
    }
}

impl From<MinioError> for ConsumerError {
    fn from(e: MinioError) -> Self {
        ConsumerError::Minio(e)
    }
}

impl From<serde_json::Error> for ConsumerError {
    fn from(value: serde_json::Error) -> Self {
        ConsumerError::JsonParsingError(value)
    }
}

impl From<std::env::VarError> for ConsumerError {
    fn from(value: std::env::VarError) -> Self {
        ConsumerError::Env(value)
    }
}
