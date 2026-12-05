// #[cfg(test)]
// mod integration_tests {
//     use pipe::config::minio::MinioConfig;
//     use pipe::message::message::handle_incoming_message;
//     use pipe::minio::handler::MinioHandler;
//     use std::fs;
//     use std::path::PathBuf;

//     fn setup_test_minio() -> MinioHandler {
        
//         // For integration tests, you'd use a real MinIO instance or mock
//         let minio_config = match MinioConfig::from_env() {
//             Ok(conf) => conf,
//             Err(err) => panic!("minio config errro: {}", err),
//         };

//         MinioHandler::new(&minio_config)
//     }

//     fn cleanup_test_files() {
//         let _ = fs::remove_dir_all("tmp/received_files");
//     }

//     #[tokio::test]
//     async fn test_handle_json_message_end_to_end() {
//         let minio = setup_test_minio();
//         let message = r#"{"type": "json", "payload": "{\"test\": \"value\"}"}"#;

//         let result = handle_incoming_message(message, &minio).await;

//         // Should succeed in writing to disk
//         assert!(result.is_ok());

//         // Verify file was created
//         let files = fs::read_dir("tmp/received_files");
//         assert!(files.is_ok());

//         let count = files.unwrap().count();
//         assert!(count > 0);

//         cleanup_test_files();
//     }

//     #[tokio::test]
//     async fn test_handle_csv_message_end_to_end() {
//         let minio = setup_test_minio();
//         let message = r#"{"type": "csv", "payload": "id,name\n1,test\n2,data\n"}"#;

//         let result = handle_incoming_message(message, &minio).await;
//         assert!(result.is_ok());

//         cleanup_test_files();
//     }

//     #[tokio::test]
//     async fn test_handle_invalid_json_message() {
//         let minio = setup_test_minio();
//         let message = r#"{"type": "json", "payload": "{invalid json}"}"#;

//         let result = handle_incoming_message(message, &minio).await;
//         assert!(result.is_err());

//         cleanup_test_files();
//     }

//     #[tokio::test]
//     async fn test_handle_malformed_message() {
//         let minio = setup_test_minio();
//         let message = r#"{"invalid": "structure"}"#;

//         let result = handle_incoming_message(message, &minio).await;
//         assert!(result.is_err());

//         cleanup_test_files();
//     }

//     #[tokio::test]
//     async fn test_handle_empty_payload_message() {
//         let minio = setup_test_minio();
//         let message = r#"{"type": "json", "payload": ""}"#;

//         let result = handle_incoming_message(message, &minio).await;
//         assert!(result.is_err());

//         cleanup_test_files();
//     }

//     #[tokio::test]
//     async fn test_multiple_messages_sequence() {
//         let minio = setup_test_minio();

//         let messages = vec![
//             r#"{"type": "json", "payload": "{\"id\": 1}"}"#,
//             r#"{"type": "csv", "payload": "a,b\n1,2\n"}"#,
//             r#"{"type": "json", "payload": "{\"id\": 2}"}"#,
//         ];

//         for msg in messages {
//             let result = handle_incoming_message(msg, &minio).await;
//             assert!(result.is_ok());
//         }

//         // Should have 3 files
//         let files = fs::read_dir("tmp/received_files");
//         assert!(files.is_ok());

//         let count = files.unwrap().count();
//         assert_eq!(count, 3);

//         cleanup_test_files();
//     }

//     #[tokio::test]
//     async fn test_concurrent_message_processing() {
//         use tokio::task::JoinSet;

//         let minio = std::sync::Arc::new(setup_test_minio());
//         let mut set = JoinSet::new();

//         for i in 0..10 {
//             let minio_clone = std::sync::Arc::clone(&minio);
//             let message = format!(r#"{{"type": "json", "payload": "{{\"id\": {}}}"}}"#, i);

//             set.spawn(async move { handle_incoming_message(&message, &minio_clone).await });
//         }

//         let mut success_count = 0;
//         while let Some(result) = set.join_next().await {
//             if result.unwrap().is_ok() {
//                 success_count += 1;
//             }
//         }

//         assert_eq!(success_count, 10);

//         cleanup_test_files();
//     }

//     #[tokio::test]
//     async fn test_message_with_large_payload_near_limit() {
//         let minio = setup_test_minio();

//         // Create a payload close to but under the limit
//         let large_data = "x".repeat(50_000);
//         let payload = format!(r#"{{"data": "{}"}}"#, large_data);
//         let message = format!(
//             r#"{{"type": "json", "payload": {}}}"#,
//             serde_json::to_string(&payload).unwrap()
//         );

//         let result = handle_incoming_message(&message, &minio).await;
//         assert!(result.is_ok());

//         cleanup_test_files();
//     }

//     #[tokio::test]
//     async fn test_message_persistence_verification() {
//         let minio = setup_test_minio();
//         let test_data = r#"{"name": "test", "value": 42}"#;
//         let message = format!(
//             r#"{{"type": "json", "payload": {}}}"#,
//             serde_json::to_string(test_data).unwrap()
//         );

//         let result = handle_incoming_message(&message, &minio).await;
//         assert!(result.is_ok());

//         // Find the created file
//         let files: Vec<PathBuf> = fs::read_dir("tmp/received_files")
//             .unwrap()
//             .filter_map(|e| e.ok())
//             .map(|e| e.path())
//             .collect();

//         assert_eq!(files.len(), 1);

//         // Read and verify content
//         let content = fs::read_to_string(&files[0]).unwrap();
//         assert_eq!(content, test_data);

//         cleanup_test_files();
//     }

//     #[tokio::test]
//     async fn test_csv_validation_in_pipeline() {
//         let minio = setup_test_minio();

//         // Valid CSV
//         let valid_message = r#"{"type": "csv", "payload": "id,name\n1,Alice\n"}"#;
//         assert!(handle_incoming_message(valid_message, &minio).await.is_ok());

//         // Invalid CSV (no header)
//         let invalid_message = r#"{"type": "csv", "payload": ""}"#;
//         assert!(
//             handle_incoming_message(invalid_message, &minio)
//                 .await
//                 .is_err()
//         );

//         cleanup_test_files();
//     }

//     #[tokio::test]
//     async fn test_unicode_data_persistence() {
//         let minio = setup_test_minio();

//         let unicode_data = r#"{"message": "سلام", "emoji": "🚀", "arabic": "مرحبا"}"#;
//         let message = format!(
//             r#"{{"type": "json", "payload": {}}}"#,
//             serde_json::to_string(unicode_data).unwrap()
//         );

//         let result = handle_incoming_message(&message, &minio).await;
//         assert!(result.is_ok());

//         // Verify the file contains correct unicode
//         let files: Vec<PathBuf> = fs::read_dir("tmp/received_files")
//             .unwrap()
//             .filter_map(|e| e.ok())
//             .map(|e| e.path())
//             .collect();

//         let content = fs::read_to_string(&files[0]).unwrap();
//         assert!(content.contains("سلام"));
//         assert!(content.contains("🚀"));

//         cleanup_test_files();
//     }
// }
