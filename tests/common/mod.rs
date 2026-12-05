use std::path::PathBuf;
use std::fs;

/// Helper function to create a temporary test directory
pub fn create_temp_dir(name: &str) -> PathBuf {
    let temp_dir = std::env::temp_dir().join(format!("pipe_test_{}", name));
    if temp_dir.exists() {
        let _ = fs::remove_dir_all(&temp_dir);
    }
    fs::create_dir_all(&temp_dir).unwrap();
    temp_dir
}

/// Helper function to cleanup test directory
pub fn cleanup_temp_dir(path: &PathBuf) {
    if path.exists() {
        let _ = fs::remove_dir_all(path);
    }
}

/// Create a test JSON message
pub fn create_json_message(payload: &str) -> String {
    format!(r#"{{"type": "json", "payload": {}}}"#, serde_json::to_string(payload).unwrap())
}

/// Create a test CSV message
pub fn create_csv_message(payload: &str) -> String {
    format!(r#"{{"type": "csv", "payload": {}}}"#, serde_json::to_string(payload).unwrap())
}

/// Create a test file_path message
pub fn create_file_path_message(path: &str) -> String {
    format!(r#"{{"type": "file_path", "path": "{}"}}"#, path)
}