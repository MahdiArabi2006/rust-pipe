use crate::message::message::MAX_DOWNLOAD_SIZE;
use aws_sdk_s3::error::SdkError;
use aws_sdk_s3::operation::get_object::GetObjectError;
use aws_sdk_s3::operation::put_object::PutObjectError;
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum MinioError {
    Io(io::Error),
    GetObject(String),
    PutObject(String),
    Stream(String),
    FileTooLarge(),
}

impl MinioError {
    pub fn is_permanent(&self) -> bool {
        match self {
            MinioError::Io(e) => e.kind() == io::ErrorKind::NotFound,
            MinioError::GetObject(msg) => {
                // Parse S3 error codes
                !msg.contains("RequestTimeout")
                    && !msg.contains("ServiceUnavailable")
                    && !msg.contains("SlowDown")
            }
            MinioError::PutObject(_) => false,
            MinioError::Stream(_) => false,
            MinioError::FileTooLarge() => true,
        }
    }
}

impl fmt::Display for MinioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MinioError::Io(e) => write!(f, "MinIO I/O error: {e}"),
            MinioError::GetObject(msg) => write!(f, "MinIO get_object error: {msg}"),
            MinioError::PutObject(msg) => write!(f, "MinIO put_object error: {msg}"),
            MinioError::Stream(msg) => write!(f, "MinIO stream error: {msg}"),
            MinioError::FileTooLarge() => write!(
                f,
                "file is too large! max allowed size: {MAX_DOWNLOAD_SIZE}"
            ),
        }
    }
}

impl std::error::Error for MinioError {}

impl From<io::Error> for MinioError {
    fn from(e: io::Error) -> Self {
        MinioError::Io(e)
    }
}

impl From<SdkError<GetObjectError>> for MinioError {
    fn from(e: SdkError<GetObjectError>) -> Self {
        MinioError::GetObject(e.to_string())
    }
}

impl From<SdkError<PutObjectError>> for MinioError {
    fn from(e: SdkError<PutObjectError>) -> Self {
        MinioError::PutObject(e.to_string())
    }
}

impl From<aws_sdk_s3::primitives::ByteStreamError> for MinioError {
    fn from(e: aws_sdk_s3::primitives::ByteStreamError) -> Self {
        MinioError::Stream(e.to_string())
    }
}
