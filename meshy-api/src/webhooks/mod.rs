//! Webhook server for receiving Meshy API events

use crate::error::{MeshyError, Result};
use crate::models::common::{TaskId, TaskStatus};
use crate::models::responses::TaskStatusResponse;
#[cfg(feature = "webhooks")]
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;

#[cfg(feature = "webhooks")]
use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::Json as ResponseJson,
    routing::post,
    Router,
};

/// Events that can be received via webhooks
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WebhookEvent {
    /// Task completed successfully
    TaskCompleted {
        task_id: TaskId,
        result: TaskStatusResponse,
    },
    /// Task failed with an error
    TaskFailed { task_id: TaskId, error: String },
    /// Task status changed
    TaskStatusChanged { task_id: TaskId, status: TaskStatus },
}

/// Trait for handling webhook events
#[async_trait::async_trait]
pub trait EventHandler: Send + Sync {
    /// Handle a webhook event
    async fn handle_event(&self, event: WebhookEvent) -> Result<()>;
}

/// Webhook server for receiving events from Meshy API
pub struct WebhookServer {
    addr: SocketAddr,
    secret: Option<String>,
    handler: Option<Arc<dyn EventHandler>>,
}

impl WebhookServer {
    /// Create a new webhook server
    pub fn new(addr: SocketAddr) -> Self {
        Self {
            addr,
            secret: None,
            handler: None,
        }
    }

    /// Set a webhook secret for request validation
    pub fn with_secret<S: Into<String>>(mut self, secret: S) -> Self {
        self.secret = Some(secret.into());
        self
    }

    /// Set the event handler
    pub fn with_handler(mut self, handler: Arc<dyn EventHandler>) -> Self {
        self.handler = Some(handler);
        self
    }

    /// Start the webhook server
    pub async fn run(self) -> Result<()> {
        #[cfg(feature = "webhooks")]
        {
            self.run_internal().await
        }

        #[cfg(not(feature = "webhooks"))]
        {
            Err(MeshyError::unexpected(
                "Webhook server requires the 'webhooks' feature to be enabled",
            ))
        }
    }

    #[cfg(feature = "webhooks")]
    async fn run_internal(self) -> Result<()> {
        let app_state = Arc::new(WebhookState {
            secret: self.secret,
            handler: self.handler,
        });

        let app = Router::new()
            .route("/webhook", post(handle_webhook))
            .with_state(app_state);

        let listener = tokio::net::TcpListener::bind(self.addr)
            .await
            .map_err(|e| {
                MeshyError::unexpected(format!("Failed to bind to {}: {}", self.addr, e))
            })?;

        axum::serve(listener, app)
            .await
            .map_err(|e| MeshyError::unexpected(format!("Server error: {}", e)))?;

        Ok(())
    }
}

#[cfg(feature = "webhooks")]
struct WebhookState {
    secret: Option<String>,
    handler: Option<Arc<dyn EventHandler>>,
}

#[cfg(feature = "webhooks")]
async fn handle_webhook(
    State(state): State<Arc<WebhookState>>,
    Json(payload): Json<serde_json::Value>,
) -> std::result::Result<(StatusCode, ResponseJson<serde_json::Value>), StatusCode> {
    if let Some(_secret) = &state.secret {
        // TODO: Implement webhook signature validation if secret is set
    }

    // Parse the webhook event
    let event: WebhookEvent =
        serde_json::from_value(payload).map_err(|_| StatusCode::BAD_REQUEST)?;

    // Handle the event if a handler is configured
    if let Some(handler) = &state.handler {
        if let Err(e) = handler.handle_event(event).await {
            tracing::error!("Error handling webhook event: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }

    Ok((
        StatusCode::OK,
        ResponseJson(serde_json::json!({"status": "ok"})),
    ))
}
