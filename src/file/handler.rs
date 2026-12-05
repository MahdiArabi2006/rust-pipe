use super::error::FileError;
use crate::error::PipelineError;
use crate::message::error::MessageError;
use crate::message::message::MAX_PAYLOAD_SIZE;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SEQUENCE_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn generate_unique_filename(extension: &str) -> PathBuf {
    let seq = SEQUENCE_COUNTER.fetch_add(1, Ordering::SeqCst);
    let filename = format!(
        "pipe_{}_{:06}.{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        seq,
        extension
    );

    PathBuf::from("tmp/received_files").join(filename)
}

pub fn write_to_disk(payload: String, extension: String) -> Result<(), PipelineError> {
    if payload.trim().is_empty() {
        return Err(MessageError::EmptyPayload.into());
    }

    if payload.len() > MAX_PAYLOAD_SIZE {
        return Err(MessageError::PayloadTooLarge(payload.len()).into());
    }

    match extension.as_str() {
        "json" => {
            serde_json::from_str::<serde_json::Value>(&payload).map_err(|e| FileError::Json(e))?;
        }
        "csv" => {
            let lines: Vec<&str> = payload.lines().collect();
            if lines.is_empty() || lines[0].trim().is_empty() {
                return Err(FileError::Csv().into());
            }
        }
        _ => {}
    }

    let path: PathBuf = generate_unique_filename(&extension);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(FileError::from)?;
        }
    }
    fs::write(path, payload).map_err(FileError::from)?;
    Ok(())
}
