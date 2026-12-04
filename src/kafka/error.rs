use rdkafka::error::KafkaError;
use std::{self, fmt};

#[derive(Debug)]
pub enum Kafka_Error {
    Kafka(KafkaError),
}

impl Kafka_Error {
    pub fn is_permanent(&self) -> bool {
        match self {
            _ => false,
        }
    }
}

impl fmt::Display for Kafka_Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Kafka_Error::Kafka(e) => write!(f, "Kafka error: {e}"),
        }
    }
}

impl std::error::Error for Kafka_Error {}

impl From<KafkaError> for Kafka_Error {
    fn from(e: KafkaError) -> Self {
        Kafka_Error::Kafka(e)
    }
}
