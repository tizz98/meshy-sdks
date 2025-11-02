//! HTTP client for the Meshy API

use crate::error::{MeshyError, Result};
use reqwest::{
    header::{HeaderMap, HeaderValue, AUTHORIZATION},
    Client,
};
use std::time::Duration;
use url::Url;

/// Main client for interacting with the Meshy API
#[derive(Debug, Clone)]
pub struct MeshyClient {
    http_client: Client,
    api_key: String,
    base_url: Url,
}

impl MeshyClient {
    /// Create a new client with the given API key
    pub fn new(api_key: &str) -> Result<Self> {
        Self::builder().api_key(api_key).build()
    }

    /// Create a builder for customizing client configuration
    pub fn builder() -> MeshyClientBuilder {
        MeshyClientBuilder::new()
    }

    /// Get the API key used by this client
    pub fn api_key(&self) -> &str {
        &self.api_key
    }

    /// Get the base URL used by this client
    pub fn base_url(&self) -> &Url {
        &self.base_url
    }

    /// Get the underlying HTTP client
    pub fn http_client(&self) -> &Client {
        &self.http_client
    }
}

/// Builder for creating a customized MeshyClient
#[derive(Debug)]
pub struct MeshyClientBuilder {
    api_key: Option<String>,
    base_url: Option<Url>,
    timeout: Option<Duration>,
    max_retries: Option<u32>,
    retry_delay: Option<Duration>,
}

impl MeshyClientBuilder {
    /// Create a new builder with default settings
    pub fn new() -> Self {
        Self {
            api_key: None,
            base_url: None,
            timeout: Some(Duration::from_secs(120)),
            max_retries: Some(3),
            retry_delay: Some(Duration::from_secs(1)),
        }
    }

    /// Set the API key
    pub fn api_key<S: Into<String>>(mut self, api_key: S) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Set a custom base URL (defaults to https://api.meshy.ai)
    pub fn base_url<S: AsRef<str>>(mut self, url: S) -> Result<Self> {
        self.base_url = Some(Url::parse(url.as_ref())?);
        Ok(self)
    }

    /// Set request timeout
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Set maximum number of retries for failed requests
    pub fn max_retries(mut self, retries: u32) -> Self {
        self.max_retries = Some(retries);
        self
    }

    /// Set delay between retries
    pub fn retry_delay(mut self, delay: Duration) -> Self {
        self.retry_delay = Some(delay);
        self
    }

    /// Build the client
    pub fn build(self) -> Result<MeshyClient> {
        let api_key = self
            .api_key
            .ok_or_else(|| MeshyError::invalid_request("API key is required"))?;

        let base_url = self.base_url.unwrap_or_else(|| {
            Url::parse(crate::DEFAULT_BASE_URL).expect("Default base URL should be valid")
        });

        // Build default headers
        let mut headers = HeaderMap::new();
        let auth_value = HeaderValue::from_str(&format!("Bearer {}", api_key))
            .map_err(|_| MeshyError::invalid_request("Invalid API key format"))?;
        headers.insert(AUTHORIZATION, auth_value);

        // Build HTTP client
        let mut client_builder = Client::builder()
            .default_headers(headers)
            .user_agent(format!("meshy-api-rust/{}", crate::VERSION));

        if let Some(timeout) = self.timeout {
            client_builder = client_builder.timeout(timeout);
        }

        let http_client = client_builder.build()?;

        Ok(MeshyClient {
            http_client,
            api_key,
            base_url,
        })
    }
}

impl Default for MeshyClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}
