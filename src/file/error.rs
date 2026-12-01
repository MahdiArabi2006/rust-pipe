use std::fmt;
use std::io;

#[derive(Debug)]
pub enum FileError {
    Io(io::Error),
    Json(serde_json::Error),
    Csv(csv::Error),
    EmptyContent,
}

impl FileError {
    pub fn is_permanent(&self) -> bool {
        match self {
            FileError::Json(_) | FileError::Csv(_) => true,
            _ => false,
        }
    }
}

impl fmt::Display for FileError {
    fn fmt(&self, format: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::Io(error) => write!(format, "I/O error: {error}"),
            FileError::EmptyContent => write!(format, "content is empty"),
            FileError::Json(error) => write!(format, "JSON parse error: {error}"),
            FileError::Csv(error) => write!(format, "CSV parse error: {error}"),
        }
    }
}

impl std::error::Error for FileError {}

impl From<io::Error> for FileError {
    fn from(error: io::Error) -> Self {
        FileError::Io(error)
    }
}

impl From<serde_json::Error> for FileError {
    fn from(error: serde_json::Error) -> Self {
        FileError::Json(error)
    }
}

impl From<csv::Error> for FileError {
    fn from(error: csv::Error) -> Self {
        FileError::Csv(error)
    }
}
