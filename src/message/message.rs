use crate::error::PipelineError;
use crate::file::error::FileError;
use crate::log::{LogType, logging};
use crate::message::error::MessageError;
use crate::minio::handler::MinioHandler;
use crate::path::validation::sanitize_object_key;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SEQUENCE_COUNTER: AtomicU64 = AtomicU64::new(0);

pub const MAX_PAYLOAD_SIZE: usize = 100 * 1024 * 1024; // 100MB
pub const MAX_DOWNLOAD_SIZE: u64 = 500 * 1024 * 1024;
/*
incoming message : {
    type : file_path,
    path : PathBuf

    -----
    type : json,
    payload : String

    -----
    type : csv,
    payload : String
}
*/
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum IncomingMessage {
    FilePath { path: PathBuf },
    Json { payload: String },
    Csv { payload: String },
}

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

pub async fn process_path(
    path: PathBuf,
    minio_handler: &MinioHandler,
) -> Result<(), PipelineError> {
    let key = path.to_string_lossy();
    let base_dir = PathBuf::from("tmp/received_files");
    let local_dest = sanitize_object_key(&key, &base_dir)?;
    logging(
        format!(
            "Downloading MinIO object '{}' to '{}'",
            key,
            local_dest.display()
        )
        .as_str(),
        LogType::INFO,
    );
    minio_handler.download_to_file(&key, &local_dest).await?;
    Ok(())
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
            serde_json::from_str::<serde_json::Value>(&payload)
                .map_err(|e| MessageError::JsonParsingError(e))?;
        }
        "csv" => {
            let lines: Vec<&str> = payload.lines().collect();
            if lines.is_empty() || lines[0].trim().is_empty() {
                return Err(MessageError::InvalidCsvFormat.into());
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

async fn message_proccessing(
    message: IncomingMessage,
    minio_handler: &MinioHandler,
) -> Result<(), PipelineError> {
    match message {
        IncomingMessage::FilePath { path } => process_path(path, minio_handler).await,
        IncomingMessage::Json { payload } => write_to_disk(payload, "json".to_string()),
        IncomingMessage::Csv { payload } => write_to_disk(payload, "csv".to_string()),
    }
}

pub async fn handle_incoming_message(
    raw_message: &str,
    minio_handler: &MinioHandler,
) -> Result<(), PipelineError> {
    let value: serde_json::Value =
        serde_json::from_str(raw_message).map_err(|e| MessageError::JsonParsingError(e))?;
    let parsed: IncomingMessage =
        serde_json::from_value(value).map_err(|_| MessageError::InvalidType)?;
    let _ = message_proccessing(parsed, minio_handler).await?;
    Ok(())
}
