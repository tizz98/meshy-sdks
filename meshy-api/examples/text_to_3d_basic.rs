//! Basic example of generating a 3D model from text using the Meshy API

use meshy_api::{MeshyClient, TextTo3DRequest, GenerationMode, ArtStyle, Result};
use std::env;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Get API key from environment or use test key
    let api_key = env::var("MESHY_API_KEY")
        .unwrap_or_else(|_| meshy_api::TEST_API_KEY.to_string());

    // Create client
    let client = MeshyClient::new(&api_key)?;

    // Create a text-to-3D request
    let request = TextTo3DRequest::builder()
        .prompt("A cute orange tabby cat sitting on a wooden table")
        .art_style(ArtStyle::Realistic)
        .mode(GenerationMode::Preview)
        .build();

    println!("Creating 3D model from text: '{}'", request.prompt);

    // Start the generation task
    let task = client.create_text_to_3d(request).await?;
    println!("Task created with ID: {}", task.id());

    // Poll for completion
    println!("Waiting for task to complete...");
    let task_id = task.id().clone();
    let result = client.poll_task_until_complete(task.id().clone()).await?;

    match result.status {
        meshy_api::TaskStatus::Succeeded => {
            println!("✅ Task completed successfully!");
            if let Some(model_url) = result.model_url() {
                println!("📦 Model URL: {}", model_url);

                // Optionally download the model
                if env::var("DOWNLOAD_MODEL").is_ok() {
                    println!("📥 Downloading model...");
                    let model_data = client.download_model(&model_url).await?;
                    let filename = format!("cat_model_{}.glb", task_id);
                    std::fs::write(&filename, model_data)?;
                    println!("💾 Model saved as: {}", filename);
                }
            }
        }
        meshy_api::TaskStatus::Failed => {
            println!("❌ Task failed: {}", result.error.unwrap_or_default());
        }
        _ => {
            println!("⏸️ Task in unexpected state: {:?}", result.status);
        }
    }

    Ok(())
}
