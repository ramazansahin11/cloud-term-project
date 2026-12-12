#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub webhook_secret: String,
    pub cosmos_endpoint: String,
    pub cosmos_key: String,
    pub cosmos_db: String,
    pub cosmos_container: String,
    pub s3_bucket: String,
    pub aws_region: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            port: std::env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8080),
            webhook_secret: std::env::var("WEBHOOK_SECRET")
                .unwrap_or_else(|_| "dev-secret".to_string()),
            cosmos_endpoint: std::env::var("COSMOS_ENDPOINT")
                .expect("COSMOS_ENDPOINT ortam değişkeni gerekli"),
            cosmos_key: std::env::var("COSMOS_KEY")
                .expect("COSMOS_KEY ortam değişkeni gerekli"),
            cosmos_db: std::env::var("COSMOS_DB").unwrap_or_else(|_| "appdb".to_string()),
            cosmos_container: std::env::var("COSMOS_CONTAINER")
                .unwrap_or_else(|_| "items".to_string()),
            s3_bucket: std::env::var("S3_BUCKET")
                .unwrap_or_else(|_| "cse415-app-uploads-401448503003".to_string()),
            aws_region: std::env::var("AWS_REGION").unwrap_or_else(|_| "eu-central-1".to_string()),
        }
    }
}
