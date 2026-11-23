use crate::file::error::FileError;
use rdkafka::error::KafkaError;
use std::{fmt, str};

#[derive(Debug)]
pub enum ConsumerError {
    Kafka(KafkaError),
    File(FileError),
    Utf8(str::Utf8Error),
    EmptyPayload,
}

impl fmt::Display for ConsumerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConsumerError::Kafka(e) => write!(f, "Kafka error: {e}"),
            ConsumerError::Utf8(e) => write!(f, "Invalid UTF-8 payload: {e}"),
            ConsumerError::File(e) => write!(f, "File error: {e}"),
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
