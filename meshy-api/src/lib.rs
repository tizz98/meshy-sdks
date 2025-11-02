//! # Meshy API - Rust Client Library
//!
//! A comprehensive Rust client library for the [Meshy AI API](https://meshy.ai),
//! providing AI-powered 3D model generation from text and images.
//!
//! ## Features
//!
//! - **Complete API Coverage**: Text-to-3D, Image-to-3D, remeshing, and more
//! - **Async/Await Support**: Built on tokio for efficient concurrent operations
//! - **Webhook Integration**: Real-time task status updates
//! - **Type Safety**: Strongly typed requests and responses
//! - **Error Handling**: Comprehensive error types with context
//! - **Bambu Lab Integration**: Specialized support for Bambu Lab 3D printers
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use meshy_api::{MeshyClient, TextTo3DRequest};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = MeshyClient::new("your-api-key")?;
//!
//!     let request = TextTo3DRequest::builder()
//!         .prompt("A cute cat sitting on a table")
//!         .build();
//!
//!     let task = client.create_text_to_3d(request).await?;
//!     let result = client.poll_task_until_complete(task.id().clone()).await?;
//!
//!     if let Some(model_url) = result.model_url() {
//!         println!("Model generated: {}", model_url);
//!     }
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod error;
pub mod models;
pub mod operations;
pub mod utils;

#[cfg(feature = "webhooks")]
pub mod webhooks;

#[cfg(feature = "bambu")]
pub mod bambu;

// Re-export main types for convenience
pub use client::MeshyClient;
pub use error::{MeshyError, Result};
pub use models::{
    requests::*,
    responses::*,
    common::*,
};

#[cfg(feature = "webhooks")]
pub use webhooks::{WebhookServer, WebhookEvent};

// Re-export utility functions
pub use utils::{load_env_files, get_api_key_from_env, get_webhook_secret_from_env, is_ngrok_available, get_saved_ngrok_url};

/// Current version of the meshy-api crate
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Base URL for the Meshy API
pub const DEFAULT_BASE_URL: &str = "https://api.meshy.ai";

/// Test API key for development and testing
/// Note: This key doesn't consume credits but has limited functionality
pub const TEST_API_KEY: &str = "msy_dummy_api_key_for_test_mode_12345678";