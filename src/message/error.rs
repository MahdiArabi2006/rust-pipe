use crate::message::message::MAX_PAYLOAD_SIZE;
use std::{fmt, str};

#[derive(Debug)]
pub enum MessageError {
    Utf8(str::Utf8Error),
    JsonParsingError(serde_json::Error),
    InvalidCsvFormat,
    InvalidType,
    EmptyPayload,
    PayloadTooLarge(usize),
}

impl fmt::Display for MessageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MessageError::Utf8(e) => write!(f, "Invalid UTF-8 payload: {e}"),
            MessageError::JsonParsingError(e) => write!(f, "json parsing erorr: {e}"),
            MessageError::InvalidCsvFormat => write!(f, "Invalid csv payload"),
            MessageError::InvalidType => write!(f, "Message type is Invalid"),
            MessageError::EmptyPayload => write!(f, "Message payload is empty"),
            MessageError::PayloadTooLarge(len) => {
                write!(
                    f,
                    "payload too large. max : {MAX_PAYLOAD_SIZE}, current payload size : {len}"
                )
            }
        }
    }
}

impl From<std::str::Utf8Error> for MessageError {
    fn from(e: std::str::Utf8Error) -> Self {
        MessageError::Utf8(e)
    }
}

impl From<serde_json::Error> for MessageError {
    fn from(value: serde_json::Error) -> Self {
        MessageError::JsonParsingError(value)
    }
}
