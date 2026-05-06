use crate::client::DivisasClient;
use crate::enums::{Country, Currency};
use crate::error::DivisasError;
use crate::models::*;
use reqwest::RequestBuilder;
use serde::de::DeserializeOwned;

pub struct QueryBuilder {
    client: DivisasClient,
    country: Option<Country>,
    currency: Option<Currency>,
}

impl QueryBuilder {
    pub(crate) fn new(client: DivisasClient) -> Self {
        Self {
            client,
            country: None,
            currency: None,
        }
    }

    /// Sets the target country.
    pub fn for_country(mut self, country: Country) -> Self {
        self.country = Some(country);
        self
    }

    /// Sets the base currency.
    pub fn with_currency(mut self, currency: Currency) -> Self {
        self.currency = Some(currency);
        self
    }

    // --- Endpoints ---

    pub async fn get_countries(&self) -> Result<CountryResponse, DivisasError> {
        self.execute("/countries", vec![]).await
    }

    pub async fn get_currencies(&self) -> Result<CurrencyResponse, DivisasError> {
        let country = self.country.ok_or_else(|| DivisasError::ValidationError("Country is required".into()))?;
        self.execute(&format!("/countries/{}/currencies", country), vec![]).await
    }

    pub async fn get_today(&self) -> Result<TodayRatesResponse, DivisasError> {
        let country = self.country.ok_or_else(|| DivisasError::ValidationError("Country is required".into()))?;
        let _currency = self.currency.ok_or_else(|| DivisasError::ValidationError("Currency is required".into()))?;
        self.execute(&format!("/rates/{}/today", country), self.query_params()).await
    }

    pub async fn get_history(&self, from: &str, to: &str) -> Result<HistoricalRateResponse, DivisasError> {
        let country = self.country.ok_or_else(|| DivisasError::ValidationError("Country is required".into()))?;
        let _currency = self.currency.ok_or_else(|| DivisasError::ValidationError("Currency is required".into()))?;
        
        let mut params = self.query_params();
        params.push(("from".to_string(), from.to_string()));
        params.push(("to".to_string(), to.to_string()));

        self.execute(&format!("/rates/{}/history", country), params).await
    }

    pub async fn get_stats(&self, period: &str) -> Result<StatsResponse, DivisasError> {
        let country = self.country.ok_or_else(|| DivisasError::ValidationError("Country is required".into()))?;
        let _currency = self.currency.ok_or_else(|| DivisasError::ValidationError("Currency is required".into()))?;
        
        let mut params = self.query_params();
        params.push(("period".to_string(), period.to_string()));

        self.execute(&format!("/rates/{}/stats", country), params).await
    }

    pub async fn convert(&self, to_currency: Currency, amount: f64) -> Result<ConversionResponse, DivisasError> {
        let country = self.country.ok_or_else(|| DivisasError::ValidationError("Country is required".into()))?;
        let _currency = self.currency.ok_or_else(|| DivisasError::ValidationError("Currency is required".into()))?;
        
        let mut params = self.query_params();
        params.push(("to".to_string(), to_currency.to_string()));
        params.push(("amount".to_string(), amount.to_string()));

        self.execute(&format!("/rates/{}/convert", country), params).await
    }

    pub async fn get_forecast(&self, days: u32) -> Result<ForecastResponse, DivisasError> {
        let country = self.country.ok_or_else(|| DivisasError::ValidationError("Country is required".into()))?;
        let _currency = self.currency.ok_or_else(|| DivisasError::ValidationError("Currency is required".into()))?;
        
        let mut params = self.query_params();
        params.push(("days".to_string(), days.to_string()));

        self.execute(&format!("/rates/{}/forecast", country), params).await
    }

    pub async fn get_percentile(&self, period: &str) -> Result<PercentileResponse, DivisasError> {
        let country = self.country.ok_or_else(|| DivisasError::ValidationError("Country is required".into()))?;
        let _currency = self.currency.ok_or_else(|| DivisasError::ValidationError("Currency is required".into()))?;
        
        let mut params = self.query_params();
        params.push(("period".to_string(), period.to_string()));

        self.execute(&format!("/rates/{}/percentile", country), params).await
    }

    // --- Internal Helpers ---

    fn query_params(&self) -> Vec<(String, String)> {
        let mut params = Vec::new();
        if let Some(c) = &self.currency {
            params.push(("base".to_string(), c.to_string()));
        }
        params
    }

    async fn execute<T: DeserializeOwned>(&self, endpoint: &str, params: Vec<(String, String)>) -> Result<T, DivisasError> {
        let url = format!("{}{}", self.client.base_url, endpoint);

        let mut req: RequestBuilder = self.client.http_client.get(&url)
            .header("Authorization", format!("Bearer {}", self.client.api_key))
            .header("Accept", "application/json")
            .header("User-Agent", "divisas-rust-sdk/1.0.0");

        if !params.is_empty() {
            req = req.query(&params);
        }

        let response = req.send().await?;
        let status = response.status();

        if status.is_success() {
            let data = response.json::<T>().await?;
            Ok(data)
        } else if status.as_u16() == 401 {
            Err(DivisasError::Unauthorized)
        } else if status.as_u16() == 429 {
            Err(DivisasError::RateLimitExceeded)
        } else {
            let message = response.text().await.unwrap_or_default();
            Err(DivisasError::ApiError {
                status: status.as_u16(),
                message,
            })
        }
    }
}
