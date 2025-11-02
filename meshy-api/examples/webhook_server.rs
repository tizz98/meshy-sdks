//! Example webhook server for receiving Meshy API events

#[cfg(feature = "webhooks")]
use meshy_api::{Result, WebhookEvent, WebhookServer};

#[cfg(feature = "webhooks")]
use std::sync::Arc;

#[cfg(feature = "webhooks")]
#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let addr = "127.0.0.1:3000".parse().unwrap();

    let server = WebhookServer::new(addr)
        .with_secret("your-webhook-secret") // Optional webhook secret for security
        .with_handler(Arc::new(MyEventHandler));

    println!("🎣 Starting webhook server on http://{}", addr);
    println!(
        "📝 Configure your webhook URL in Meshy dashboard to: http://{}/webhook",
        addr
    );

    server.run().await?;

    Ok(())
}

#[cfg(feature = "webhooks")]
struct MyEventHandler;

#[cfg(feature = "webhooks")]
#[async_trait::async_trait]
impl meshy_api::webhooks::EventHandler for MyEventHandler {
    async fn handle_event(&self, event: WebhookEvent) -> Result<()> {
        match event {
            WebhookEvent::TaskCompleted { task_id, result } => {
                println!("✅ Task {} completed successfully!", task_id);
                if let Some(model_url) = result.model_url() {
                    println!("📦 Model available at: {}", model_url);
                }
            }
            WebhookEvent::TaskFailed { task_id, error } => {
                println!("❌ Task {} failed: {}", task_id, error);
            }
            WebhookEvent::TaskStatusChanged { task_id, status } => {
                println!("📊 Task {} status changed to: {}", task_id, status);
            }
        }
        Ok(())
    }
}

#[cfg(not(feature = "webhooks"))]
fn main() {
    println!("This example requires the 'webhooks' feature to be enabled.");
    println!("Run with: cargo run --example webhook_server --features webhooks");
}
