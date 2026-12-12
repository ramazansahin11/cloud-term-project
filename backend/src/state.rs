use crate::{
    auth::EntraAuth,
    config::Config,
    services::{cosmos::CosmosService, s3::S3Service},
};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub cosmos: CosmosService,
    pub s3: S3Service,
    pub auth: EntraAuth,
}

impl AppState {
    pub async fn new(config: Config) -> Self {
        let cosmos = CosmosService::new(
            config.cosmos_endpoint.clone(),
            &config.cosmos_key,
            config.cosmos_db.clone(),
            config.cosmos_container.clone(),
        );
        let s3 = S3Service::new(config.s3_bucket.clone(), config.aws_region.clone()).await;
        let auth = EntraAuth::new(
            config.entra_tenant_id.clone(),
            config.entra_client_id.clone(),
        );

        Self {
            config,
            cosmos,
            s3,
            auth,
        }
    }
}
