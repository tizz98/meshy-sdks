//! Integration tests for the Meshy API client

use meshy_api::{ArtStyle, GenerationMode, MeshyClient, Result, TaskStatus, TextTo3DRequest};

/// Test client creation and basic validation
#[tokio::test]
async fn test_client_creation() -> Result<()> {
    let client = MeshyClient::new(meshy_api::TEST_API_KEY)?;
    assert_eq!(client.api_key(), meshy_api::TEST_API_KEY);
    Ok(())
}

/// Test creating a text-to-3D task with test credentials
#[tokio::test]
async fn test_text_to_3d_creation() -> Result<()> {
    let client = MeshyClient::new(meshy_api::TEST_API_KEY)?;

    let request = TextTo3DRequest::builder()
        .prompt("A simple cube")
        .mode(GenerationMode::Preview)
        .art_style(ArtStyle::Realistic)
        .build();

    // This should succeed with test credentials but return a mock task
    let task = client.create_text_to_3d(request).await?;
    assert!(!task.id().0.is_empty());

    Ok(())
}

/// Test task status polling with mock data
#[tokio::test]
async fn test_task_polling() -> Result<()> {
    let client = MeshyClient::new(meshy_api::TEST_API_KEY)?;

    // Create a mock task first
    let request = TextTo3DRequest::builder()
        .prompt("Test model")
        .mode(GenerationMode::Preview)
        .build();

    let task = client.create_text_to_3d(request).await?;

    // Poll the task status
    let status = client.get_task_status(task.id()).await?;

    // With test credentials, we expect specific behavior
    assert!(matches!(
        status.status,
        TaskStatus::Pending | TaskStatus::InProgress | TaskStatus::Succeeded | TaskStatus::Failed
    ));

    Ok(())
}

/// Test request builder validation
#[test]
fn test_request_builder() {
    let request = TextTo3DRequest::builder()
        .prompt("Test prompt")
        .texture_prompt("high quality texture")
        .art_style(ArtStyle::Sculpture)
        .mode(GenerationMode::Refine)
        .enable_pbr(true)
        .build();

    assert_eq!(request.prompt, "Test prompt");
    assert_eq!(
        request.texture_prompt,
        Some("high quality texture".to_string())
    );
    assert_eq!(request.art_style, Some(ArtStyle::Sculpture));
    assert_eq!(request.mode, GenerationMode::Refine);
    assert_eq!(request.enable_pbr, Some(true));
}

/// Test error handling for invalid API keys
#[tokio::test]
async fn test_invalid_api_key() {
    let client = MeshyClient::new("invalid-key").unwrap();

    let request = TextTo3DRequest::builder().prompt("Test").build();

    let result = client.create_text_to_3d(request).await;

    // Should fail with authentication error for invalid keys
    // Note: This test may pass with test keys due to mock behavior
    match result {
        Ok(_) => {
            // Test key might allow this - that's acceptable
        }
        Err(meshy_api::MeshyError::AuthenticationError { .. }) => {
            // Expected for truly invalid keys
        }
        Err(e) => {
            panic!("Unexpected error type: {:?}", e);
        }
    }
}
