use std::fmt;

#[derive(Debug)]
pub enum PathValidationError {
    EmptyPath,
    NullByte,
    PathTraversal,
    AbsolutePath,
    KeyTooLong(usize),
    HiddenFile,
}

impl fmt::Display for PathValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PathValidationError::EmptyPath => write!(f, "path empty error"),
            PathValidationError::NullByte => write!(f, "path null byte error"),
            PathValidationError::PathTraversal => write!(f, "path traversal error"),
            PathValidationError::AbsolutePath => write!(f, "absolute path error"),
            PathValidationError::KeyTooLong(len) => write!(f, "key too long error, length: {len}"),
            PathValidationError::HiddenFile => write!(f, "hidden file error"),
        }
    }
}

impl std::error::Error for PathValidationError {}
