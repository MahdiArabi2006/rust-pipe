#[cfg(test)]
mod error_tests {
    use pipe::error::PipelineError;
    use pipe::file::error::FileError;
    use pipe::message::error::MessageError;
    use pipe::path::error::PathValidationError;

    #[test]
    fn test_pipeline_error_from_message_error() {
        let msg_err = MessageError::EmptyPayload;
        let pipeline_err: PipelineError = msg_err.into();

        match pipeline_err {
            PipelineError::Message(MessageError::EmptyPayload) => {}
            _ => panic!("Expected MessageError::EmptyPayload"),
        }
    }

    #[test]
    fn test_pipeline_error_from_path_error() {
        let path_err = PathValidationError::PathTraversal;
        let pipeline_err: PipelineError = path_err.into();

        match pipeline_err {
            PipelineError::Path(PathValidationError::PathTraversal) => {}
            _ => panic!("Expected PathValidationError::PathTraversal"),
        }
    }

    #[test]
    fn test_pipeline_error_is_permanent() {
        let err = PipelineError::Message(MessageError::EmptyPayload);
        assert!(err.is_permanent());

        let err = PipelineError::Path(PathValidationError::PathTraversal);
        assert!(err.is_permanent());
    }

    #[test]
    fn test_error_display_message_error() {
        let err = MessageError::EmptyPayload;
        let display = format!("{}", err);
        assert!(!display.is_empty());

        let err = MessageError::PayloadTooLarge(100);
        let display = format!("{}", err);
        assert!(display.contains("100"));
    }

    #[test]
    fn test_error_display_path_error() {
        let err = PathValidationError::PathTraversal;
        let display = format!("{}", err);
        assert!(!display.is_empty());

        let err = PathValidationError::KeyTooLong(2000);
        let display = format!("{}", err);
        assert!(display.contains("2000"));
    }

    #[test]
    fn test_utf8_error_conversion() {
        let invalid_utf8 = vec![0xFF, 0xFE, 0xFD];
        let utf8_err = std::str::from_utf8(&invalid_utf8).unwrap_err();
        let msg_err = MessageError::from(utf8_err);

        match msg_err {
            MessageError::Utf8(_) => {}
            _ => panic!("Expected Utf8Error"),
        }
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let file_err = FileError::from(io_err);

        match file_err {
            FileError::Io(_) => {}
            _ => panic!("Expected Io error"),
        }
    }

    #[test]
    fn test_csv_error_conversion() {
        let csv_data = "id,name\ninvalid,data,extra";
        let mut reader = csv::Reader::from_reader(csv_data.as_bytes());

        #[derive(serde::Deserialize)]
        struct Record {
            id: u32,
            name: String,
        }

        let result: Result<Vec<Record>, _> = reader.deserialize().collect();
        assert!(result.is_err());

        if let Err(csv_err) = result {
            let file_err = FileError::from(csv_err);
            match file_err {
                FileError::Csv(_) => {}
                _ => panic!("Expected Csv error"),
            }
        }
    }

    #[test]
    fn test_json_error_conversion() {
        let json_err = serde_json::from_str::<serde_json::Value>("invalid json").unwrap_err();
        let file_err = FileError::from(json_err);

        match file_err {
            FileError::Json(_) => {}
            _ => panic!("Expected Json error"),
        }
    }
}
