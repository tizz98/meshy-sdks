//! High-level operations for the Meshy API

use crate::client::MeshyClient;
use crate::error::{MeshyError, Result};
use crate::models::{
    requests::*,
    responses::*,
    common::*,
};
use std::time::Duration;
use tokio::time::sleep;

impl MeshyClient {
    /// Create a text-to-3D generation task
    pub async fn create_text_to_3d(&self, request: TextTo3DRequest) -> Result<TaskResponse> {
        let url = self.base_url().join("/openapi/v2/text-to-3d")?;

        // Debug log the request
        tracing::debug!("Sending text-to-3d request: {:?}", request);

        let response = self
            .http_client()
            .post(url)
            .json(&request)
            .send()
            .await?;

        self.handle_response(response).await
    }

    /// Create an image-to-3D generation task
    pub async fn create_image_to_3d(&self, request: ImageTo3DRequest) -> Result<TaskResponse> {
        let url = self.base_url().join("/openapi/v2/image-to-3d")?;

        let response = self
            .http_client()
            .post(url)
            .json(&request)
            .send()
            .await?;

        self.handle_response(response).await
    }

    /// Get the status of a specific task
    pub async fn get_task_status(&self, task_id: &TaskId) -> Result<TaskStatusResponse> {
        let url = self
            .base_url()
            .join(&format!("/openapi/v2/text-to-3d/{}", task_id))?;

        let response = self
            .http_client()
            .get(url)
            .send()
            .await?;

        self.handle_response(response).await
    }

    /// Poll a task until it completes (succeeds or fails)
    pub async fn poll_task_until_complete(
        &self,
        task_id: TaskId,
    ) -> Result<TaskStatusResponse> {
        self.poll_task_until_complete_with_timeout(task_id, Duration::from_secs(300)).await
    }

    /// Poll a task until it completes with a custom timeout
    pub async fn poll_task_until_complete_with_timeout(
        &self,
        task_id: TaskId,
        timeout: Duration,
    ) -> Result<TaskStatusResponse> {
        let start_time = std::time::Instant::now();
        let mut delay = Duration::from_secs(2);
        const MAX_DELAY: Duration = Duration::from_secs(30);

        loop {
            if start_time.elapsed() > timeout {
                return Err(MeshyError::TaskTimeoutError);
            }

            let status = self.get_task_status(&task_id).await?;

            match status.status {
                TaskStatus::Succeeded | TaskStatus::Failed | TaskStatus::Cancelled => {
                    return Ok(status);
                }
                TaskStatus::Pending | TaskStatus::InProgress => {
                    // Continue polling
                }
            }

            sleep(delay).await;

            // Exponential backoff with max delay
            delay = std::cmp::min(delay * 2, MAX_DELAY);
        }
    }

    /// Download a model file from a URL
    pub async fn download_model(&self, model_url: &str) -> Result<bytes::Bytes> {
        let response = self
            .http_client()
            .get(model_url)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(MeshyError::NetworkError {
                source: response.error_for_status().unwrap_err(),
            });
        }

        let bytes = response.bytes().await?;
        Ok(bytes)
    }

    /// Get account balance and credit information
    pub async fn get_balance(&self) -> Result<BalanceResponse> {
        let url = self.base_url().join("/openapi/v1/balance")?;

        let response = self
            .http_client()
            .get(url)
            .send()
            .await?;

        self.handle_response(response).await
    }

    /// List tasks with pagination
    pub async fn list_tasks(
        &self,
        page: Option<u32>,
        per_page: Option<u32>,
    ) -> Result<TaskListResponse> {
        let mut url = self.base_url().join("/openapi/v2/text-to-3d")?;

        // Add query parameters
        if let Some(page) = page {
            url.query_pairs_mut().append_pair("page_num", &page.to_string());
        }
        if let Some(per_page) = per_page {
            url.query_pairs_mut().append_pair("page_size", &per_page.to_string());
        }

        let response = self
            .http_client()
            .get(url)
            .send()
            .await?;

        self.handle_response(response).await
    }

    /// Handle HTTP response and convert to appropriate result
    async fn handle_response<T>(&self, response: reqwest::Response) -> Result<T>
    where
        T: serde::de::DeserializeOwned,
    {
        let status = response.status();

        if status.is_success() {
            let json = response.json::<T>().await?;
            Ok(json)
        } else {
            // Try to parse error response
            let headers = response.headers().clone();
            if let Ok(error_response) = response.json::<ErrorResponse>().await {
                match status {
                    reqwest::StatusCode::UNAUTHORIZED => {
                        Err(MeshyError::authentication(error_response.message))
                    }
                    reqwest::StatusCode::TOO_MANY_REQUESTS => {
                        // Try to extract retry-after header
                        let retry_after = headers
                            .get("retry-after")
                            .and_then(|v| v.to_str().ok())
                            .and_then(|s| s.parse::<u64>().ok())
                            .map(Duration::from_secs);

                        Err(MeshyError::rate_limit(retry_after))
                    }
                    reqwest::StatusCode::BAD_REQUEST => {
                        Err(MeshyError::invalid_request(error_response.message))
                    }
                    _ => Err(MeshyError::unexpected(format!(
                        "API error: {} - {}",
                        status, error_response.message
                    ))),
                }
            } else {
                Err(status.into())
            }
        }
    }
}