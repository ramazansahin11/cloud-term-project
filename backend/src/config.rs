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
    pub entra_tenant_id: String,
    pub entra_client_id: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            port: std::env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8080),
            webhook_secret: std::env::var("WEBHOOK_SECRET")
                .expect("WEBHOOK_SECRET ortam değişkeni gerekli"),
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
            entra_tenant_id: std::env::var("ENTRA_TENANT_ID")
                .expect("ENTRA_TENANT_ID ortam değişkeni gerekli"),
            entra_client_id: std::env::var("ENTRA_CLIENT_ID")
                .expect("ENTRA_CLIENT_ID ortam değişkeni gerekli"),
        }
    }
}
