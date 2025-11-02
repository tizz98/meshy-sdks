//! Standalone webhook server for Meshy API events

use clap::Parser;
use meshy_api::{WebhookServer, WebhookEvent};
use std::net::SocketAddr;
use std::sync::Arc;
use tracing::{info, error};

#[derive(Parser)]
#[command(name = "meshy-webhook-server")]
#[command(about = "A webhook server for Meshy AI API events")]
#[command(version)]
struct Cli {
    /// Address to bind the webhook server to
    #[arg(short, long, default_value = "127.0.0.1:3000")]
    address: SocketAddr,

    /// Webhook secret for request validation
    #[arg(long, env)]
    secret: Option<String>,

    /// Enable ngrok tunnel (auto-detected if ngrok is in PATH)
    #[arg(long)]
    ngrok: bool,

    /// Disable ngrok tunnel even if available
    #[arg(long)]
    no_ngrok: bool,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

/// Example event handler that logs all events
struct LoggingEventHandler;

#[async_trait::async_trait]
impl meshy_api::webhooks::EventHandler for LoggingEventHandler {
    async fn handle_event(&self, event: WebhookEvent) -> meshy_api::Result<()> {
        match event {
            WebhookEvent::TaskCompleted { task_id, result } => {
                info!("✅ Task {} completed successfully!", task_id);
                if let Some(model_url) = result.model_url() {
                    info!("📦 Model available at: {}", model_url);
                }
                if let Some(progress) = result.progress {
                    info!("📊 Final progress: {}%", progress);
                }
            }
            WebhookEvent::TaskFailed { task_id, error } => {
                error!("❌ Task {} failed: {}", task_id, error);
            }
            WebhookEvent::TaskStatusChanged { task_id, status } => {
                info!("📊 Task {} status changed to: {}", task_id, status);
            }
        }
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // Initialize tracing first
    let level = if cli.verbose {
        tracing::Level::DEBUG
    } else {
        tracing::Level::INFO
    };

    tracing_subscriber::fmt()
        .with_max_level(level)
        .init();

    // Load environment variables from .env files
    meshy_api::load_env_files();

    // Get webhook secret from CLI args, environment, or .env files
    let secret = cli.secret
        .or_else(meshy_api::get_webhook_secret_from_env);

    // Create webhook server
    let mut server = WebhookServer::new(cli.address)
        .with_handler(Arc::new(LoggingEventHandler));

    if let Some(secret) = secret {
        server = server.with_secret(secret);
        info!("🔐 Webhook secret validation enabled");
    } else {
        info!("⚠️  No webhook secret configured - requests will not be validated");
    }

    // Determine if we should use ngrok
    let use_ngrok = if cli.no_ngrok {
        false
    } else if cli.ngrok {
        true
    } else {
        // Auto-detect ngrok availability
        meshy_api::is_ngrok_available()
    };

    let webhook_url = if use_ngrok {
        match meshy_api::utils::start_ngrok_tunnel(cli.address.port()).await {
            Ok(public_url) => {
                info!("🌐 Public webhook URL: {}/webhook", public_url);
                format!("{}/webhook", public_url)
            }
            Err(e) => {
                error!("Failed to start ngrok tunnel: {}", e);
                info!("🎣 Falling back to local server on http://{}", cli.address);
                format!("http://{}/webhook", cli.address)
            }
        }
    } else {
        info!("🎣 Starting webhook server on http://{}", cli.address);
        format!("http://{}/webhook", cli.address)
    };

    if !use_ngrok {
        info!("📝 Configure your webhook URL in Meshy dashboard to: {}", webhook_url);
        info!("🔗 Webhook settings: https://www.meshy.ai/settings/api");
        info!("💡 Tip: Install ngrok for automatic public URL generation");
    } else {
        info!("🔗 Configure webhook at: https://www.meshy.ai/settings/api");
    }

    info!("🛑 Press Ctrl+C to stop the server");

    // Run the server
    if let Err(e) = server.run().await {
        error!("Server error: {}", e);
        std::process::exit(1);
    }

    Ok(())
}
