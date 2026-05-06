use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CountryData {
    pub name: String,
    pub code: String,
    pub emoji: String,
}

#[derive(Debug, Deserialize)]
pub struct CountryResponse {
    pub data: Vec<CountryData>,
}

#[derive(Debug, Deserialize)]
pub struct CurrencyResponse {
    pub data: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct RateData {
    pub buy: f64,
    pub sell: f64,
    pub source: String,
    pub date: String,
}

#[derive(Debug, Deserialize)]
pub struct TodayRatesResponse {
    pub rate: Option<RateData>,
    pub message: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct HistoricalRateResponse {
    pub data: Vec<RateData>,
}

#[derive(Debug, Deserialize)]
pub struct StatsResponse {
    pub average_buy: f64,
    pub average_sell: f64,
    pub min_buy: f64,
    pub max_sell: f64,
}

#[derive(Debug, Deserialize)]
pub struct ConversionResponse {
    pub result: f64,
    pub rate: f64,
}

#[derive(Debug, Deserialize)]
pub struct ForecastResponse {
    pub forecast: Vec<RateData>,
}

#[derive(Debug, Deserialize)]
pub struct PercentileResponse {
    pub p50_buy: f64,
    pub p90_sell: f64,
}
