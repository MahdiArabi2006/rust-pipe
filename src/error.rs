use crate::config::error::ConfigError;
use crate::file::error::FileError;
use crate::kafka::error::Kafka_Error;
use crate::message::error::MessageError;
use crate::minio::error::MinioError;
use crate::path::error::PathValidationError;
use crate::rabbit_mq::error::RabbitmqError;
use std::fmt;

#[derive(Debug)]
pub enum PipelineError {
    Kafka(Kafka_Error),
    RabbitMQ(RabbitmqError),
    Minio(MinioError),
    Config(ConfigError),
    File(FileError),
    Message(MessageError),
    Path(PathValidationError),
}

impl PipelineError {
    pub fn is_permanent(&self) -> bool {
        match self {
            PipelineError::Config(_) => true,
            PipelineError::Message(_) => true,
            PipelineError::Path(_) => true,
            PipelineError::Minio(minio_error) => minio_error.is_permanent(),
            PipelineError::Kafka(kafka_error) => kafka_error.is_permanent(),
            PipelineError::RabbitMQ(rabbitmq_error) => rabbitmq_error.is_permanent(),
            PipelineError::File(file_error) => file_error.is_permanent(),
        }
    }
}

impl fmt::Display for PipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PipelineError::Kafka(e) => write!(f, "Kafka error: {e}"),
            PipelineError::RabbitMQ(e) => write!(f, "rabbitmq error: {e}"),
            PipelineError::Minio(e) => write!(f, "minio error: {e}"),
            PipelineError::Config(e) => write!(f, "config error: {e}"),
            PipelineError::File(e) => write!(f, "file error: {e}"),
            PipelineError::Message(e) => write!(f, "message error: {e}"),
            PipelineError::Path(e) => write!(f, "path validation error: {e}"),
        }
    }
}

impl From<Kafka_Error> for PipelineError {
    fn from(err: Kafka_Error) -> Self {
        Self::Kafka(err)
    }
}

impl From<RabbitmqError> for PipelineError {
    fn from(err: RabbitmqError) -> Self {
        Self::RabbitMQ(err)
    }
}

impl From<MinioError> for PipelineError {
    fn from(err: MinioError) -> Self {
        Self::Minio(err)
    }
}

impl From<ConfigError> for PipelineError {
    fn from(err: ConfigError) -> Self {
        Self::Config(err)
    }
}

impl From<FileError> for PipelineError {
    fn from(err: FileError) -> Self {
        Self::File(err)
    }
}

impl From<MessageError> for PipelineError {
    fn from(err: MessageError) -> Self {
        Self::Message(err)
    }
}

impl From<PathValidationError> for PipelineError {
    fn from(err: PathValidationError) -> Self {
        Self::Path(err)
    }
}
