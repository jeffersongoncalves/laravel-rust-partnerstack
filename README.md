![Laravel Rust PartnerStack](banners/laravel-rust-partnerstack.png)

# Laravel Rust PartnerStack

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-partnerstack?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-partnerstack/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-partnerstack/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-partnerstack/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-partnerstack?style=flat-square)](LICENSE.md)

[PartnerStack](https://partnerstack.com) v2 API client for [Laravel for Rust](https://laravel.com/rust): partnerships, customers, transactions, deals, actions, rewards, leads, groups and webhooks. Built on the framework's HTTP client — `laravel::http::client::fake()` works in your tests.

Rust port of [jeffersongoncalves/laravel-partnerstack](https://github.com/jeffersongoncalves/laravel-partnerstack).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-partnerstack = { git = "https://github.com/jeffersongoncalves/laravel-rust-partnerstack" }
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_partnerstack::PartnerStackServiceProvider);
    })
```

## Configuration

| Env | Default |
|---|---|
| `PARTNERSTACK_PUBLIC_KEY` | — (basic auth user) |
| `PARTNERSTACK_SECRET_KEY` | — (basic auth password) |
| `PARTNERSTACK_BASE_URL` | `https://api.partnerstack.com/api/v2` |

## Usage

Every collection is a `Resource` with `list(query)`, `get(key)`, `create(data)`, `update(key, data)` and `delete(key)`:

```rust
use laravel::container::Inject;
use laravel_rust_partnerstack::{PartnerStack, PartnerStackError};
use serde_json::json;

async fn example(ps: Inject<PartnerStack>) -> Result<(), PartnerStackError> {
    ps.partnerships().list(json!({ "limit": 50 })).await?;
    ps.customers().create(json!({ "partner_key": "part_1", "email": "ada@acme.com", "customer_key": "cus_1" })).await?;
    ps.transactions().create(json!({ "customer_key": "cus_1", "amount": 4900 })).await?;
    ps.deals().update("deal_1", json!({ "stage": "won" })).await?;
    ps.deals().delete("deal_1").await?; // archives the deal
    ps.leads().get("lead_1").await?;
    ps.webhooks().create(json!({ "target": "https://acme.com/hooks", "events": ["customer_created"] })).await?;
    Ok(())
}
```

Collections: `partnerships`, `customers`, `transactions`, `deals`, `actions`, `rewards`, `leads`, `groups`, `webhooks`. Every call returns `serde_json::Value`; `PartnerStackError` is `Api { status, message }` or `Http`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
