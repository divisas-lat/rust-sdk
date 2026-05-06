# Divisas.lat Rust SDK

The official Rust SDK for [Divisas.lat](https://divisas.lat) - Retrieve official exchange rates from Central Banks across Latin America.

Built for maximum performance and safety using asynchronous `tokio` and strong type guarantees.

## Installation

Add the following to your `Cargo.toml`:

```toml
[dependencies]
divisas_lat = "1.0.0"
tokio = { version = "1", features = ["full"] }
```

## Setup

The client will automatically detect the `DIVISAS_API_KEY` environment variable. Alternatively, you can pass it explicitly.

```rust
use divisas_lat::DivisasClient;

#[tokio::main]
async fn main() {
    let client = DivisasClient::new("your_api_key_here");
}
```

## Usage

Use the `QueryBuilder` and `await` the results:

```rust
use divisas_lat::{DivisasClient, Country, Currency};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = DivisasClient::new("");

    // Query today's exchange rates
    let today = client.query()
        .for_country(Country::Guatemala)
        .with_currency(Currency::USD)
        .get_today()
        .await?;

    if let Some(rate) = today.rate {
        println!("Buy: {}, Sell: {}", rate.buy, rate.sell);
    }

    // Convert currencies
    let conversion = client.query()
        .for_country(Country::Mexico)
        .with_currency(Currency::USD)
        .convert(Currency::MXN, 150.0)
        .await?;
        
    println!("150 USD is {} MXN", conversion.result);

    Ok(())
}
```

## Supported Endpoints
This SDK has 100% parity with the REST API:
- `get_countries()`
- `get_currencies()`
- `get_today()`
- `get_history(from, to)`
- `get_stats(period)`
- `convert(to_currency, amount)`
- `get_forecast(days)`
- `get_percentile(period)`
