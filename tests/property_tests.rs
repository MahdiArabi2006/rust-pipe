use pipe::path::validation::sanitize_object_key;
use proptest::prelude::*;
use std::path::PathBuf;

// Helper function for cleanup with retry logic
fn cleanup_test_files() {
    use std::thread;
    use std::time::Duration;

    // Try cleanup multiple times in case of filesystem delays
    for _ in 0..3 {
        match std::fs::remove_dir_all("tmp/received_files") {
            Ok(_) => break,
            Err(_) => thread::sleep(Duration::from_millis(10)),
        }
    }
}

proptest! {
    #[test]
    fn test_no_panic_on_arbitrary_input(s in "\\PC*") {
        let base = PathBuf::from("/tmp/test");
        let _ = sanitize_object_key(&s, &base);
    }

    #[test]
    fn test_no_panic_on_arbitrary_unicode(s in "[\\p{Any}]{0,100}") {
        let base = PathBuf::from("/tmp/test");
        let _ = sanitize_object_key(&s, &base);
    }

    #[test]
    fn test_alphanumeric_paths_always_valid(s in "[a-zA-Z0-9_-]{1,50}\\.txt") {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key(&s, &base);
        prop_assert!(result.is_ok());
    }

    #[test]
    fn test_paths_with_parent_dir_always_invalid(prefix in "[a-z]{1,10}", suffix in "[a-z]{1,10}") {
        let base = PathBuf::from("/tmp/test");
        let path = format!("{}/../{}", prefix, suffix);
        let result = sanitize_object_key(&path, &base);
        prop_assert!(result.is_err());
    }

    #[test]
    fn test_message_payload_size_boundary(size in 1..200_000_000usize) {
        use pipe::file::handler::write_to_disk;
        use pipe::message::message::MAX_PAYLOAD_SIZE;

        // Skip very large sizes that would consume too much memory
        if size > MAX_PAYLOAD_SIZE * 2 {
            return Ok(());
        }

        cleanup_test_files();

        let payload = "x".repeat(size);
        let result = write_to_disk(payload, "txt".to_string());

        cleanup_test_files();

        if size > MAX_PAYLOAD_SIZE {
            prop_assert!(result.is_err(), "Should fail for size > MAX_PAYLOAD_SIZE");
        }
    }

    #[test]
    fn test_json_roundtrip(
        s in "[a-zA-Z]{1,20}",
        n in 0u32..1000u32
    ) {
        let json = format!(r#"{{"name": "{}", "value": {}}}"#, s, n);
        let parsed: Result<serde_json::Value, _> = serde_json::from_str(&json);
        prop_assert!(parsed.is_ok());
    }

    #[test]
    fn test_filename_generation_always_has_extension(ext in "[a-z]{2,5}") {
        use pipe::file::handler::generate_unique_filename;

        let filename = generate_unique_filename(&ext);
        let filename_str = filename.to_string_lossy();
        let t = format!(".{}", ext);
        prop_assert!(filename_str.ends_with(&t));
    }

    #[test]
    fn test_csv_with_varying_columns(rows in 1..100usize, cols in 1..20usize) {
        // Setup: ensure clean state
        cleanup_test_files();

        let header = (0..cols).map(|i| format!("col{}", i)).collect::<Vec<_>>().join(",");
        let data_rows: Vec<String> = (0..rows)
            .map(|r| (0..cols).map(|c| format!("{}", r * cols + c)).collect::<Vec<_>>().join(","))
            .collect();

        let csv = format!("{}\n{}\n", header, data_rows.join("\n"));

        use pipe::file::handler::write_to_disk;
        let result = write_to_disk(csv.clone(), "csv".to_string());

        // Cleanup immediately after test
        cleanup_test_files();

        // Should succeed for reasonable sizes
        if rows * cols < 10000 {
            prop_assert!(result.is_ok(), "Failed for rows={}, cols={}: {:?}", rows, cols, result.err());
        }
    }

    #[test]
    fn test_path_length_boundary(len in 1..2000usize) {
        let base = PathBuf::from("/tmp/test");
        let path = "a".repeat(len);
        let result = sanitize_object_key(&path, &base);

        if len > 1024 {
            prop_assert!(result.is_err());
        } else {
            prop_assert!(result.is_ok());
        }
    }
}

#[cfg(test)]
mod property_edge_cases {
    use super::*;
    use pipe::path::error::PathValidationError;
    use pipe::path::validation::sanitize_object_key;
    use std::path::PathBuf;

    #[test]
    fn test_all_whitespace_variations() {
        let base = PathBuf::from("/tmp/test");

        let variations = vec![" ", "  ", "\t", "\n", "\r", " \t\n", "   \t\t\n\n   "];

        for path in variations {
            let result = sanitize_object_key(path, &base);
            assert!(matches!(result, Err(PathValidationError::EmptyPath)));
        }
    }

    #[test]
    fn test_control_characters() {
        let base = PathBuf::from("/tmp/test");

        // Test various control characters
        for ch in 0..32u8 {
            if ch == 0 {
                continue; // null byte tested separately
            }
            let path = format!("file{}name.txt", ch as char);
            let _ = sanitize_object_key(&path, &base);
            // Should not panic
        }
    }

    #[test]
    fn test_maximum_nested_directories() {
        let base = PathBuf::from("/tmp/test");

        // Create deeply nested path
        let mut path = String::new();
        for i in 0..100 {
            path.push_str(&format!("dir{}/", i));
        }
        path.push_str("file.txt");

        let result = sanitize_object_key(&path, &base);

        if path.len() <= 1024 {
            assert!(result.is_ok());
        } else {
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_mixed_path_separators() {
        let base = PathBuf::from("/tmp/test");

        // Different path separator combinations
        let paths = vec![
            "dir/file.txt",
            "dir//file.txt",
            "dir///file.txt",
            "./dir/file.txt",
        ];

        for path in paths {
            let result = sanitize_object_key(path, &base);
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_boundary_payload_sizes() {
        use pipe::file::handler::write_to_disk;
        use pipe::message::message::MAX_PAYLOAD_SIZE;

        let sizes = vec![MAX_PAYLOAD_SIZE - 1, MAX_PAYLOAD_SIZE, MAX_PAYLOAD_SIZE + 1];

        for size in sizes {
            let payload = format!(r#"{{"data": "{}"}}"#, "x".repeat(size - 15));
            let result = write_to_disk(payload.clone(), "json".to_string());

            if payload.len() > MAX_PAYLOAD_SIZE {
                assert!(result.is_err());
            }
        }

        let _ = std::fs::remove_dir_all("tmp/received_files");
    }

    #[test]
    fn test_special_filenames() {
        let base = PathBuf::from("/tmp/test");

        let special_names = vec![
            "CON",  // Windows reserved
            "PRN",  // Windows reserved
            "AUX",  // Windows reserved
            "NUL",  // Windows reserved
            "COM1", // Windows reserved
            "LPT1", // Windows reserved
        ];

        for name in special_names {
            let result = sanitize_object_key(name, &base);
            // On Unix, these should be OK; on Windows, might fail
            // We just ensure it doesn't panic
            let _ = result;
        }
    }
}
