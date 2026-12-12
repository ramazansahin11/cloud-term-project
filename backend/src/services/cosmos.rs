use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::Utc;
use hmac::{Hmac, Mac};
use reqwest::Client;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

#[derive(Clone)]
pub struct CosmosService {
    client: Client,
    endpoint: String,
    key_bytes: Vec<u8>,
    db: String,
    container: String,
}

#[derive(Deserialize)]
struct QueryResponse<T> {
    #[serde(rename = "Documents")]
    documents: Vec<T>,
}

impl CosmosService {
    pub fn new(endpoint: String, master_key: &str, db: String, container: String) -> Self {
        let key_bytes = STANDARD
            .decode(master_key.trim())
            .expect("COSMOS_KEY geçerli bir base64 anahtar değil");

        Self {
            client: Client::new(),
            endpoint: endpoint.trim_end_matches('/').to_string(),
            key_bytes,
            db,
            container,
        }
    }

    fn resource_link(&self) -> String {
        format!("dbs/{}/colls/{}", self.db, self.container)
    }

    fn auth_header(&self, verb: &str, resource_type: &str, resource_link: &str, date: &str) -> String {
        let payload = format!(
            "{}\n{}\n{}\n{}\n\n",
            verb.to_lowercase(),
            resource_type.to_lowercase(),
            resource_link,
            date.to_lowercase()
        );

        let mut mac = HmacSha256::new_from_slice(&self.key_bytes).expect("HMAC init hatası");
        mac.update(payload.as_bytes());
        let sig = STANDARD.encode(mac.finalize().into_bytes());

        urlencoding::encode(&format!("type=master&ver=1.0&sig={}", sig)).into_owned()
    }

    pub async fn create_item<T: Serialize>(&self, partition_key: &str, item: &T) -> Result<(), String> {
        let link = self.resource_link();
        let url = format!("{}/{}/docs", self.endpoint, link);
        let date = Utc::now().format("%a, %d %b %Y %H:%M:%S GMT").to_string();
        let auth = self.auth_header("post", "docs", &link, &date);

        let res = self
            .client
            .post(&url)
            .header("Authorization", auth)
            .header("x-ms-date", date)
            .header("x-ms-version", "2018-12-31")
            .header("x-ms-documentdb-partitionkey", format!("[\"{}\"]", partition_key))
            .json(item)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !res.status().is_success() {
            let status = res.status();
            let body = res.text().await.unwrap_or_default();
            return Err(format!("Cosmos create_item hatası ({}): {}", status, body));
        }

        Ok(())
    }

    pub async fn query_items<T: DeserializeOwned>(
        &self,
        query: &str,
        params: Vec<(&str, Value)>,
    ) -> Result<Vec<T>, String> {
        let link = self.resource_link();
        let url = format!("{}/{}/docs", self.endpoint, link);
        let date = Utc::now().format("%a, %d %b %Y %H:%M:%S GMT").to_string();
        let auth = self.auth_header("post", "docs", &link, &date);

        let parameters: Vec<Value> = params
            .into_iter()
            .map(|(name, value)| json!({ "name": name, "value": value }))
            .collect();

        let body = json!({
            "query": query,
            "parameters": parameters
        });

        let res = self
            .client
            .post(&url)
            .header("Authorization", auth)
            .header("x-ms-date", date)
            .header("x-ms-version", "2018-12-31")
            .header("Content-Type", "application/query+json")
            .header("x-ms-documentdb-isquery", "True")
            .header("x-ms-documentdb-query-enablecrosspartition", "True")
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !res.status().is_success() {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            return Err(format!("Cosmos query_items hatası ({}): {}", status, text));
        }

        let parsed: QueryResponse<T> = res.json().await.map_err(|e| e.to_string())?;
        Ok(parsed.documents)
    }
}
