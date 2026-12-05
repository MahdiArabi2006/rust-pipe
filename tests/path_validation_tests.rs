#[cfg(test)]
mod path_validation_tests {
    use pipe::path::validation::sanitize_object_key;
    use pipe::path::error::PathValidationError;
    use std::path::PathBuf;

    #[test]
    fn test_valid_simple_path() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("file.txt", &base);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), base.join("file.txt"));
    }

    #[test]
    fn test_valid_nested_path() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("folder/subfolder/file.txt", &base);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), base.join("folder/subfolder/file.txt"));
    }

    #[test]
    fn test_path_traversal_attack() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("../../../etc/passwd", &base);
        assert!(matches!(result, Err(PathValidationError::PathTraversal)));
    }

    #[test]
    fn test_path_traversal_in_middle() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("folder/../../../etc/passwd", &base);
        assert!(matches!(result, Err(PathValidationError::PathTraversal)));
    }

    #[test]
    fn test_absolute_path_rejected() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("/etc/passwd", &base);
        assert!(matches!(result, Err(PathValidationError::AbsolutePath)));
    }

    #[test]
    fn test_hidden_file_rejected() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key(".hidden", &base);
        assert!(matches!(result, Err(PathValidationError::HiddenFile)));
    }

    #[test]
    fn test_hidden_file_in_path_rejected() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("folder/.hidden/file.txt", &base);
        assert!(matches!(result, Err(PathValidationError::HiddenFile)));
    }

    #[test]
    fn test_empty_path_rejected() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("", &base);
        assert!(matches!(result, Err(PathValidationError::EmptyPath)));
    }

    #[test]
    fn test_whitespace_only_path_rejected() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("   ", &base);
        assert!(matches!(result, Err(PathValidationError::EmptyPath)));
    }

    #[test]
    fn test_null_byte_rejected() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("file\0.txt", &base);
        assert!(matches!(result, Err(PathValidationError::NullByte)));
    }

    #[test]
    fn test_path_too_long_rejected() {
        let base = PathBuf::from("/tmp/test");
        let long_path = "a".repeat(1025);
        let result = sanitize_object_key(&long_path, &base);
        assert!(matches!(result, Err(PathValidationError::KeyTooLong(_))));
    }

    #[test]
    fn test_path_exactly_1024_chars() {
        let base = PathBuf::from("/tmp/test");
        let long_path = "a".repeat(1024);
        let result = sanitize_object_key(&long_path, &base);
        assert!(result.is_ok());
    }

    #[test]
    fn test_current_dir_component_allowed() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("./file.txt", &base);
        assert!(result.is_ok());
    }

    #[test]
    fn test_unicode_filename() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("فایل_فارسی.txt", &base);
        assert!(result.is_ok());
    }

    #[test]
    fn test_special_characters_in_filename() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("file-name_123.txt", &base);
        assert!(result.is_ok());
    }

    #[test]
    fn test_spaces_in_filename() {
        let base = PathBuf::from("/tmp/test");
        let result = sanitize_object_key("my file name.txt", &base);
        assert!(result.is_ok());
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn test_windows_absolute_path_rejected() {
        let base = PathBuf::from("C:\\tmp\\test");
        let result = sanitize_object_key("C:\\Windows\\System32", &base);
        assert!(matches!(result, Err(PathValidationError::AbsolutePath)));
    }
}