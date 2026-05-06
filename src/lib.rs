pub mod client;
pub mod builder;
pub mod enums;
pub mod error;
pub mod models;

pub use client::DivisasClient;
pub use enums::{Country, Currency};
pub use error::DivisasError;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_initializes_client() {
        let client = DivisasClient::new("test_key");
        assert_eq!(client.api_key, "test_key");
    }

    #[tokio::test]
    async fn builder_validates_country_for_today() {
        let client = DivisasClient::new("test_key");
        
        let result = client.query()
            .with_currency(Currency::USD)
            .get_today()
            .await;

        assert!(matches!(result, Err(DivisasError::ValidationError(_))));
    }

    #[tokio::test]
    async fn builder_validates_currency_for_today() {
        let client = DivisasClient::new("test_key");
        
        let result = client.query()
            .for_country(Country::Guatemala)
            .get_today()
            .await;

        assert!(matches!(result, Err(DivisasError::ValidationError(_))));
    }
}
