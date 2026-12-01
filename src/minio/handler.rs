use crate::config::minio::MinioConfig;
use crate::minio::error::MinioError;
use aws_config::Region;
use aws_sdk_s3::config::{Credentials, SharedCredentialsProvider};
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::Client;
use std::path::Path;
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;

pub struct MinioHandler {
    client: Client,
    default_bucket: String,
}

impl MinioHandler {
    pub fn new(config: &MinioConfig) -> Self {
        let creds: Credentials = Credentials::new(
            &config.access_key,
            &config.secret_key,
            None,
            None,
            "minio",
        );

        let s3_config = aws_sdk_s3::Config::builder()
            .behavior_version_latest()
            .endpoint_url(&config.endpoint_url)
            .region(Region::new(config.region.clone()))
            .credentials_provider(SharedCredentialsProvider::new(creds))
            .force_path_style(true)
            .build();

        Self {
            client: Client::from_conf(s3_config),
            default_bucket: config.bucket.clone(),
        }
    }

    pub async fn download_to_file(&self, key: &str, dest_path: &Path) -> Result<u64, MinioError> {
        self.download_from_bucket_to_file(&self.default_bucket, key, dest_path)
            .await
    }

    pub async fn download_from_bucket_to_file(
        &self,
        bucket: &str,
        key: &str,
        dest_path: &Path,
    ) -> Result<u64, MinioError> {
        if let Some(parent) = dest_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).await?;
            }
        }

        let mut resp = self
            .client
            .get_object()
            .bucket(bucket)
            .key(key)
            .send()
            .await?;

        let mut file = File::create(dest_path).await?;
        let mut total_bytes: u64 = 0;

        while let Some(chunk) = resp.body.try_next().await? {
            file.write_all(&chunk).await?;
            total_bytes += chunk.len() as u64;
        }

        file.flush().await?;
        Ok(total_bytes)
    }

    pub async fn upload_from_file(&self, key: &str, source_path: &Path) -> Result<(), MinioError> {
        let body = ByteStream::from_path(source_path)
            .await
            .map_err(|e| MinioError::Stream(e.to_string()))?;

        self.client
            .put_object()
            .bucket(&self.default_bucket)
            .key(key)
            .body(body)
            .send()
            .await?;

        Ok(())
    }
}