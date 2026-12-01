//! PartnerStack v2 API client for Laravel for Rust: partnerships, customers, transactions,
//! deals, actions, rewards, leads, groups and webhooks.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Value, json};

/// Package config, read from `PARTNERSTACK_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerStackConfig {
    /// `PARTNERSTACK_PUBLIC_KEY` (basic auth user).
    pub public_key: String,
    /// `PARTNERSTACK_SECRET_KEY` (basic auth password).
    pub secret_key: String,
    /// `PARTNERSTACK_BASE_URL`, default `https://api.partnerstack.com/api/v2`.
    pub base_url: String,
}

impl Default for PartnerStackConfig {
    fn default() -> Self {
        Self {
            public_key: String::new(),
            secret_key: String::new(),
            base_url: "https://api.partnerstack.com/api/v2".into(),
        }
    }
}

/// A failed call: a non-2xx answer or a transport failure.
#[derive(Debug)]
pub enum PartnerStackError {
    Api { status: u16, message: String },
    Http(client::Error),
}

impl fmt::Display for PartnerStackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api { status, message } => {
                write!(f, "PartnerStack API error ({status}): {message}")
            }
            Self::Http(error) => write!(f, "PartnerStack request failed: {error}"),
        }
    }
}

impl std::error::Error for PartnerStackError {}

pub type Result<T> = std::result::Result<T, PartnerStackError>;

/// PartnerStack client.
#[derive(Debug, Clone, Default)]
pub struct PartnerStack {
    config: PartnerStackConfig,
}

#[allow(clippy::missing_errors_doc)]
impl PartnerStack {
    #[must_use]
    pub fn new(config: PartnerStackConfig) -> Self {
        Self { config }
    }

    fn http(&self) -> PendingRequest {
        PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .basic_auth(&self.config.public_key, &self.config.secret_key)
            .accept_json()
    }

    async fn send(request: PendingRequest) -> Result<Value> {
        let response = request.send().await.map_err(PartnerStackError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let fallback = response.text();
            let message = body["message"]
                .as_str()
                .or_else(|| body["error"].as_str())
                .map_or_else(|| fallback.into_owned(), str::to_owned);
            return Err(PartnerStackError::Api {
                status: response.status().as_u16(),
                message,
            });
        }
        Ok(if body.is_null() { json!({}) } else { body })
    }

    /// `GET` with query parameters (a JSON object).
    pub async fn get(&self, uri: &str, query: Value) -> Result<Value> {
        let request = self.http().get(uri);
        Self::send(match query {
            Value::Object(map) if !map.is_empty() => request.query(map),
            _ => request,
        })
        .await
    }

    pub async fn post(&self, uri: &str, body: Value) -> Result<Value> {
        Self::send(self.http().post(uri).json(body)).await
    }

    pub async fn patch(&self, uri: &str, body: Value) -> Result<Value> {
        Self::send(self.http().patch(uri).json(body)).await
    }

    pub async fn delete(&self, uri: &str) -> Result<Value> {
        Self::send(self.http().delete(uri)).await
    }

    fn resource(&self, path: &'static str) -> Resource<'_> {
        Resource { client: self, path }
    }

    #[must_use]
    pub fn partnerships(&self) -> Resource<'_> {
        self.resource("/partnerships")
    }

    #[must_use]
    pub fn customers(&self) -> Resource<'_> {
        self.resource("/customers")
    }

    #[must_use]
    pub fn transactions(&self) -> Resource<'_> {
        self.resource("/transactions")
    }

    /// `delete` archives the deal.
    #[must_use]
    pub fn deals(&self) -> Resource<'_> {
        self.resource("/deals")
    }

    #[must_use]
    pub fn actions(&self) -> Resource<'_> {
        self.resource("/actions")
    }

    #[must_use]
    pub fn rewards(&self) -> Resource<'_> {
        self.resource("/rewards")
    }

    #[must_use]
    pub fn leads(&self) -> Resource<'_> {
        self.resource("/leads")
    }

    #[must_use]
    pub fn groups(&self) -> Resource<'_> {
        self.resource("/groups")
    }

    #[must_use]
    pub fn webhooks(&self) -> Resource<'_> {
        self.resource("/webhooks")
    }
}

/// CRUD on one PartnerStack collection, addressed by object `key`. Not every collection
/// supports every verb — PartnerStack answers those with an error.
pub struct Resource<'a> {
    client: &'a PartnerStack,
    path: &'static str,
}

#[allow(clippy::missing_errors_doc)]
impl Resource<'_> {
    pub async fn list(&self, query: Value) -> Result<Value> {
        self.client.get(self.path, query).await
    }
    pub async fn get(&self, key: &str) -> Result<Value> {
        self.client
            .get(&format!("{}/{key}", self.path), Value::Null)
            .await
    }
    pub async fn create(&self, data: Value) -> Result<Value> {
        self.client.post(self.path, data).await
    }
    pub async fn update(&self, key: &str, data: Value) -> Result<Value> {
        self.client
            .patch(&format!("{}/{key}", self.path), data)
            .await
    }
    pub async fn delete(&self, key: &str) -> Result<Value> {
        self.client.delete(&format!("{}/{key}", self.path)).await
    }
}

/// Reads `PARTNERSTACK_*` env vars and registers a shared [`PartnerStack`] client.
pub struct PartnerStackServiceProvider;

impl ServiceProvider for PartnerStackServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(PartnerStackConfig {
            public_key: env.get("PARTNERSTACK_PUBLIC_KEY").unwrap_or_default(),
            secret_key: env.get("PARTNERSTACK_SECRET_KEY").unwrap_or_default(),
            base_url: env
                .get("PARTNERSTACK_BASE_URL")
                .unwrap_or_else(|| PartnerStackConfig::default().base_url),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<PartnerStackConfig>().clone();
        app.instance(PartnerStack::new(config));
    }
}
