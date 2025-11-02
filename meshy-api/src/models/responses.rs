//! Response types from the Meshy API

use crate::models::common::*;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;

/// Custom deserializer for Unix timestamp in milliseconds
fn deserialize_timestamp<'de, D>(deserializer: D) -> Result<DateTime<Utc>, D::Error>
where
    D: Deserializer<'de>,
{
    let timestamp_ms = i64::deserialize(deserializer)?;
    DateTime::from_timestamp_millis(timestamp_ms)
        .ok_or_else(|| serde::de::Error::custom("Invalid timestamp"))
}

/// Custom deserializer for optional Unix timestamp in milliseconds
fn deserialize_optional_timestamp<'de, D>(
    deserializer: D,
) -> Result<Option<DateTime<Utc>>, D::Error>
where
    D: Deserializer<'de>,
{
    let opt_timestamp: Option<i64> = Option::deserialize(deserializer)?;
    match opt_timestamp {
        Some(timestamp_ms) => DateTime::from_timestamp_millis(timestamp_ms)
            .map(Some)
            .ok_or_else(|| serde::de::Error::custom("Invalid timestamp")),
        None => Ok(None),
    }
}

/// Response when creating a new task
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskResponse {
    /// Task ID returned by the API
    pub result: TaskId,
}

impl TaskResponse {
    /// Get the task ID from the response
    pub fn id(&self) -> &TaskId {
        &self.result
    }
}

/// Response when checking task status or polling for completion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStatusResponse {
    /// Task identifier
    pub id: TaskId,

    /// Current status
    pub status: TaskStatus,

    /// Progress percentage (0-100)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<u8>,

    /// URLs to download the generated model in different formats (when completed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_urls: Option<HashMap<String, String>>,

    /// URL to preview/thumbnail image
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,

    /// Error message if task failed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,

    /// Task creation timestamp
    #[serde(deserialize_with = "deserialize_timestamp")]
    pub created_at: DateTime<Utc>,

    /// Task completion timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "deserialize_optional_timestamp")]
    pub finished_at: Option<DateTime<Utc>>,

    /// Additional metadata about the generated model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_info: Option<ModelInfo>,
}

impl TaskStatusResponse {
    /// Get the obj model URL if available
    pub fn model_url(&self) -> Option<&String> {
        self.model_urls.as_ref()?.get("obj")
    }

    /// Get a model URL for a specific format if available
    pub fn model_url_for_format(&self, format: &str) -> Option<&String> {
        self.model_urls.as_ref()?.get(format)
    }

    /// Get all available model formats
    pub fn available_formats(&self) -> Vec<&String> {
        match &self.model_urls {
            Some(urls) => urls.keys().collect(),
            None => Vec::new(),
        }
    }
}

/// Information about a generated 3D model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    /// File format of the model
    pub format: ModelFormat,

    /// File size in bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_size: Option<u64>,

    /// Number of vertices in the mesh
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vertex_count: Option<u32>,

    /// Number of faces/triangles in the mesh
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_count: Option<u32>,

    /// Whether the model includes textures
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_texture: Option<bool>,

    /// Texture resolution if applicable
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texture_resolution: Option<TextureResolution>,
}

/// Response from the balance/credits API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceResponse {
    /// Current credit balance
    pub balance: f64,
}

/// Response for paginated lists of tasks (array of task objects)
pub type TaskListResponse = Vec<TaskStatusResponse>;

/// Error response from the API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    /// Error code or type
    pub error: String,

    /// Human-readable error message
    pub message: String,

    /// Additional error details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}
