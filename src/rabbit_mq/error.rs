use std::fmt;

#[derive(Debug)]
pub enum RabbitmqError {
    Connection(String),
    Channel(String),
    QueueDeclare(String),
    Consume(String),
    Ack(String),
    Nack(String),
    InvalidUtf8(std::string::FromUtf8Error),
}

impl RabbitmqError {
    pub fn is_permanent(&self) -> bool {
        match self {
            RabbitmqError::InvalidUtf8(_) => true,
            _ => false,
        }
    }
}

impl fmt::Display for RabbitmqError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connection(msg) => write!(f, "RabbitMQ connection error: {msg}"),
            Self::Channel(msg) => write!(f, "RabbitMQ channel error: {msg}"),
            Self::QueueDeclare(msg) => write!(f, "RabbitMQ queue declare error: {msg}"),
            Self::Consume(msg) => write!(f, "RabbitMQ consume error: {msg}"),
            Self::Ack(msg) => write!(f, "RabbitMQ ack error: {msg}"),
            Self::Nack(msg) => write!(f, "RabbitMQ nack error: {msg}"),
            Self::InvalidUtf8(err) => write!(f, "RabbitMQ payload UTF-8 error: {err}"),
        }
    }
}

impl std::error::Error for RabbitmqError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidUtf8(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::string::FromUtf8Error> for RabbitmqError {
    fn from(err: std::string::FromUtf8Error) -> Self {
        Self::InvalidUtf8(err)
    }
}
