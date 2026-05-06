use crate::builder::QueryBuilder;
use std::env;

#[derive(Debug, Clone)]
pub struct DivisasClient {
    pub(crate) api_key: String,
    pub(crate) base_url: String,
    pub(crate) http_client: reqwest::Client,
}

impl DivisasClient {
    /// Creates a new `DivisasClient`.
    /// 
    /// If `api_key` is empty, it attempts to read `DIVISAS_API_KEY` from the environment.
    pub fn new(api_key: &str) -> Self {
        let key = if api_key.is_empty() {
            env::var("DIVISAS_API_KEY").unwrap_or_default()
        } else {
            api_key.to_string()
        };

        Self {
            api_key: key,
            base_url: "https://api.divisas.lat/v1".to_string(),
            http_client: reqwest::Client::new(),
        }
    }

    /// Initializes a new Query Builder to construct API requests.
    pub fn query(&self) -> QueryBuilder {
        QueryBuilder::new(self.clone())
    }
}
