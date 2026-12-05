#[cfg(test)]
mod message_tests {
    use pipe::message::message::{
        IncomingMessage, generate_unique_filename, write_to_disk, 
        MAX_PAYLOAD_SIZE,
    };
    use pipe::message::error::MessageError;
    use pipe::error::PipelineError;
    use std::fs;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_deserialize_json_message() {
        let json_str = r#"{"type": "json", "payload": "{\"key\": \"value\"}"}"#;
        let result: Result<IncomingMessage, _> = serde_json::from_str(json_str);
        assert!(result.is_ok());
        
        if let IncomingMessage::Json { payload } = result.unwrap() {
            assert_eq!(payload, r#"{"key": "value"}"#);
        } else {
            panic!("Expected Json variant");
        }
    }

    #[test]
    fn test_deserialize_csv_message() {
        let csv_str = r#"{"type": "csv", "payload": "id,name\n1,test\n"}"#;
        let result: Result<IncomingMessage, _> = serde_json::from_str(csv_str);
        assert!(result.is_ok());
        
        if let IncomingMessage::Csv { payload } = result.unwrap() {
            assert_eq!(payload, "id,name\n1,test\n");
        } else {
            panic!("Expected Csv variant");
        }
    }

    #[test]
    fn test_deserialize_file_path_message() {
        let path_str = r#"{"type": "file_path", "path": "/tmp/test.txt"}"#;
        let result: Result<IncomingMessage, _> = serde_json::from_str(path_str);
        assert!(result.is_ok());
        
        if let IncomingMessage::FilePath { path } = result.unwrap() {
            assert_eq!(path.to_string_lossy(), "/tmp/test.txt");
        } else {
            panic!("Expected FilePath variant");
        }
    }

    #[test]
    fn test_deserialize_invalid_type() {
        let invalid_str = r#"{"type": "invalid_type", "payload": "test"}"#;
        let result: Result<IncomingMessage, _> = serde_json::from_str(invalid_str);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_missing_type() {
        let invalid_str = r#"{"payload": "test"}"#;
        let result: Result<IncomingMessage, _> = serde_json::from_str(invalid_str);
        assert!(result.is_err());
    }

    #[test]
    fn test_generate_unique_filename_different() {
        let name1 = generate_unique_filename("json");
        thread::sleep(Duration::from_millis(1));
        let name2 = generate_unique_filename("json");
        
        assert_ne!(name1, name2);
        assert!(name1.to_string_lossy().ends_with(".json"));
        assert!(name2.to_string_lossy().ends_with(".json"));
    }

    #[test]
    fn test_generate_unique_filename_format() {
        let name = generate_unique_filename("csv");
        let name_str = name.to_string_lossy();
        
        assert!(name_str.starts_with("tmp/received_files/pipe_"));
        assert!(name_str.ends_with(".csv"));
        assert!(name_str.contains("_"));
    }

    #[test]
    fn test_write_to_disk_valid_json() {
        let payload = r#"{"test": "value"}"#.to_string();
        let result = write_to_disk(payload, "json".to_string());
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }

    #[test]
    fn test_write_to_disk_valid_csv() {
        let payload = "id,name\n1,test\n".to_string();
        let result = write_to_disk(payload, "csv".to_string());
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }

    #[test]
    fn test_write_to_disk_empty_payload() {
        let payload = "".to_string();
        let result = write_to_disk(payload, "json".to_string());
        assert!(result.is_err());
        
        if let Err(PipelineError::Message(MessageError::EmptyPayload)) = result {
            // Expected
        } else {
            panic!("Expected EmptyPayload error");
        }
    }

    #[test]
    fn test_write_to_disk_whitespace_only_payload() {
        let payload = "   \n\t  ".to_string();
        let result = write_to_disk(payload, "json".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_write_to_disk_payload_too_large() {
        let payload = "a".repeat(MAX_PAYLOAD_SIZE + 1);
        let result = write_to_disk(payload, "json".to_string());
        assert!(result.is_err());
        
        if let Err(PipelineError::Message(MessageError::PayloadTooLarge(size))) = result {
            assert_eq!(size, MAX_PAYLOAD_SIZE + 1);
        } else {
            panic!("Expected PayloadTooLarge error");
        }
    }

    #[test]
    fn test_write_to_disk_payload_at_limit() {
        let payload = format!("{}{}", 
            r#"{"data": ""#, 
            "a".repeat(MAX_PAYLOAD_SIZE - 20)
        );
        let result = write_to_disk(payload, "txt".to_string());
        // Should succeed as we're not validating txt format
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }

    #[test]
    fn test_write_to_disk_invalid_json() {
        let payload = r#"{"invalid": json}"#.to_string();
        let result = write_to_disk(payload, "json".to_string());
        assert!(result.is_err());
        
        if let Err(PipelineError::Message(MessageError::JsonParsingError(_))) = result {
            // Expected
        } else {
            panic!("Expected JsonParsingError");
        }
    }

    #[test]
    fn test_write_to_disk_malformed_json() {
        let payload = r#"{"key": "value""#.to_string(); // Missing closing brace
        let result = write_to_disk(payload, "json".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_write_to_disk_valid_json_array() {
        let payload = r#"[{"id": 1}, {"id": 2}]"#.to_string();
        let result = write_to_disk(payload, "json".to_string());
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }

    #[test]
    fn test_write_to_disk_csv_no_headers() {
        let payload = "".to_string();
        let result = write_to_disk(payload, "csv".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_write_to_disk_csv_whitespace_only_header() {
        let payload = "   \n1,2,3\n".to_string();
        let result = write_to_disk(payload, "csv".to_string());
        assert!(result.is_err());
        
        if let Err(PipelineError::Message(MessageError::InvalidCsvFormat)) = result {
            // Expected
        } else {
            panic!("Expected InvalidCsvFormat error");
        }
    }

    #[test]
    fn test_write_to_disk_csv_valid_single_row() {
        let payload = "header\nvalue\n".to_string();
        let result = write_to_disk(payload, "csv".to_string());
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }

    #[test]
    fn test_write_to_disk_csv_valid_multiple_rows() {
        let payload = "id,name,age\n1,Alice,30\n2,Bob,25\n".to_string();
        let result = write_to_disk(payload, "csv".to_string());
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }

    #[test]
    fn test_write_to_disk_txt_no_validation() {
        let payload = "any random text!@#$%".to_string();
        let result = write_to_disk(payload, "txt".to_string());
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }

    #[test]
    fn test_handle_incoming_message_invalid_json_format() {
        let raw_message = "not a json";
        let result = tokio_test::block_on(async {
            // We can't test this without a real MinioHandler, but we can test the parsing part
            let parsed: Result<serde_json::Value, _> = serde_json::from_str(raw_message);
            assert!(parsed.is_err());
        });
    }

    #[test]
    fn test_handle_incoming_message_missing_type_field() {
        let raw_message = r#"{"payload": "test"}"#;
        let parsed: Result<serde_json::Value, _> = serde_json::from_str(raw_message);
        assert!(parsed.is_ok());
        
        let value = parsed.unwrap();
        let result: Result<IncomingMessage, _> = serde_json::from_value(value);
        assert!(result.is_err());
    }

    #[test]
    fn test_concurrent_filename_generation() {
        use std::sync::Arc;
        use std::sync::Mutex;
        use std::collections::HashSet;
        
        let filenames = Arc::new(Mutex::new(HashSet::new()));
        let mut handles = vec![];
        
        for _ in 0..100 {
            let filenames = Arc::clone(&filenames);
            let handle = thread::spawn(move || {
                let name = generate_unique_filename("test");
                filenames.lock().unwrap().insert(name);
            });
            handles.push(handle);
        }
        
        for handle in handles {
            handle.join().unwrap();
        }
        
        // All filenames should be unique
        assert_eq!(filenames.lock().unwrap().len(), 100);
    }

    #[test]
    fn test_json_with_unicode() {
        let payload = r#"{"message": "سلام دنیا", "emoji": "🚀"}"#.to_string();
        let result = write_to_disk(payload, "json".to_string());
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }

    #[test]
    fn test_csv_with_unicode() {
        let payload = "نام,سن\nعلی,۲۵\nمحمد,۳۰\n".to_string();
        let result = write_to_disk(payload, "csv".to_string());
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }

    #[test]
    fn test_json_with_nested_objects() {
        let payload = r#"{"user": {"name": "test", "data": {"key": "value"}}}"#.to_string();
        let result = write_to_disk(payload, "json".to_string());
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }
    
    #[test]
    fn test_csv_with_quoted_fields() {
        let payload = r#"id,name,description
1,"Smith, John","A person with a comma"
2,"Jane ""The Great"" Doe","Quoted quotes"
"#.to_string();
        let result = write_to_disk(payload, "csv".to_string());
        assert!(result.is_ok());
        
        // Cleanup
        let _ = fs::remove_dir_all("tmp/received_files");
    }
}

// Add tokio-test to Cargo.toml for async tests