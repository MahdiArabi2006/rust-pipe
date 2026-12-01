use crate::config::minio;
use crate::file::error::FileError;
use crate::kafka::error;
use crate::minio::handler;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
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

pub fn generate_new_path(extension: String) -> PathBuf {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut path = PathBuf::from("tmp/received_files/");
    path.push(format!("pipe_{nanos}"));
    path.set_extension(extension);
    path
}

pub async fn process_path(path: PathBuf) -> Result<(), error::ConsumerError> {
    let minio_config = minio::MinioConfig::from_env()?;
    let minio_handler = handler::MinioHandler::new(&minio_config);

    let key = path.to_string_lossy();
    let local_dest = PathBuf::from("tmp/received_files").join(key.to_string());
    minio_handler.download_to_file(&key, &local_dest).await?;
    Ok(())
}

pub fn process_json<T>(payload: String) -> Result<(), error::ConsumerError>
where
    T: DeserializeOwned + Serialize,
{
    // TODo : we just write in disk.. why we implement file parsers?

    Ok(())
}

pub fn process_csv<T>(payload: String) -> Result<(), error::ConsumerError>
where
    T: DeserializeOwned + Serialize,
{
    Ok(())
}

pub fn write_to_disk(payload: String, extension: String) -> Result<(), error::ConsumerError> {
    let path: PathBuf = generate_new_path(extension);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(FileError::from)?;
        }
    }
    fs::write(path, payload).map_err(FileError::from)?;
    Ok(())
}

async fn message_proccessing(message: IncomingMessage) -> Result<(), error::ConsumerError>
// where
//     T: DeserializeOwned + Serialize,
{
    match message {
        IncomingMessage::FilePath { path } => process_path(path).await,
        IncomingMessage::Json { payload } => {
            write_to_disk(payload, "json".to_string())
            //process_json::<T>(payload)
        }
        IncomingMessage::Csv { payload } => {
            write_to_disk(payload, "csv".to_string())
            //process_csv::<T>(payload)
        }
    }
}

pub async fn handle_incoming_message(raw_message: &str) -> Result<(), error::ConsumerError>
// where
//     T: DeserializeOwned + Serialize,
{
    let parsed: IncomingMessage = serde_json::from_str(raw_message)?;
    let _ = message_proccessing(parsed).await?;
    Ok(())
}
