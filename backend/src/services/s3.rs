use aws_config::Region;
use aws_sdk_s3::{presigning::PresigningConfig, Client};
use std::time::Duration;
use uuid::Uuid;

#[derive(Clone)]
pub struct S3Service {
    client: Client,
    bucket: String,
}

impl S3Service {
    pub async fn new(bucket: String, region: String) -> Self {
        let sdk_config = aws_config::defaults(aws_config::BehaviorVersion::latest())
            .region(Region::new(region))
            .load()
            .await;

        Self {
            client: Client::new(&sdk_config),
            bucket,
        }
    }

    pub async fn generate_upload_url(&self) -> Result<(String, String), String> {
        let key = format!("uploads/{}.json", Uuid::new_v4());
        let presign_config = PresigningConfig::expires_in(Duration::from_secs(300))
            .map_err(|e| e.to_string())?;

        let presigned = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(&key)
            .content_type("application/json")
            .presigned(presign_config)
            .await
            .map_err(|e| e.to_string())?;

        Ok((presigned.uri().to_string(), key))
    }
}
