# Publishing to Crates.io

Follow these steps to publish the Rust SDK to the official package registry, crates.io.

## 1. Prerequisites
You need an account on [crates.io](https://crates.io/).
Generate an API token in your account settings and log in via your terminal:

```bash
cargo login your_api_token_here
```

## 2. Verify code quality and format
Ensure your code follows Rust's strict community standards:

```bash
cargo fmt
cargo clippy -- -D warnings
cargo test
```

## 3. Publish the package
Publishing is a one-way operation. Ensure your version in `Cargo.toml` is correct.

```bash
cargo publish
```

Your package `divisas_lat` will now be available for the entire Rust community!
