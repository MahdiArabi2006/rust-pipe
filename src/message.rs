use crate::file::error::FileError;
use crate::file::handler::{CSVFile, JsonFile};
use crate::kafka::error;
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

pub fn process_path(path: PathBuf) -> Result<(), error::ConsumerError> {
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

fn message_proccessing(message: IncomingMessage) -> Result<(), error::ConsumerError>
// where
//     T: DeserializeOwned + Serialize,
{
    match message {
        IncomingMessage::FilePath { path } => process_path(path),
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

pub fn handle_incoming_message(raw_message: &str) -> Result<(), error::ConsumerError>
// where
//     T: DeserializeOwned + Serialize,
{
    let parsed: IncomingMessage = serde_json::from_str(raw_message)?;
    let _ = message_proccessing(parsed)?;
    Ok(())
}
