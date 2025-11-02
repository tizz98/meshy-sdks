//! Command-line interface for the Meshy API

use clap::{Parser, Subcommand};
use meshy_api::{ArtStyle, GenerationMode, MeshyClient, TextTo3DRequest};
use std::path::PathBuf;
use tracing::{error, info};

#[derive(Parser)]
#[command(name = "meshy")]
#[command(about = "A CLI for the Meshy AI API")]
#[command(version)]
struct Cli {
    /// Meshy API key (or use MESHY_API_KEY environment variable)
    #[arg(long, env)]
    api_key: Option<String>,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate 3D model from text
    TextTo3d {
        /// Text prompt for 3D model generation
        prompt: String,

        /// Art style for the model
        #[arg(long, default_value = "realistic")]
        style: String,

        /// Generation mode
        #[arg(long, default_value = "preview")]
        mode: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<PathBuf>,

        #[arg(long, default_value = "obj")]
        output_format: String,
    },
    /// Convert image to 3D model
    ImageTo3d {
        /// Path to input image
        input: PathBuf,

        /// Output file path
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Check account balance
    Balance,
    /// List recent tasks
    Tasks {
        /// Number of tasks to show
        #[arg(short, long, default_value = "10")]
        limit: u32,
    },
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

    tracing_subscriber::fmt().with_max_level(level).init();

    // Load environment variables from .env files
    meshy_api::load_env_files();

    // Get API key from CLI args, environment, or .env files
    let api_key = cli
        .api_key
        .or_else(meshy_api::get_api_key_from_env)
        .unwrap_or_else(|| {
            eprintln!("Error: API key not provided.");
            eprintln!("You can provide it via:");
            eprintln!("  • Command line: --api-key YOUR_KEY");
            eprintln!("  • Environment variable: MESHY_API_KEY=YOUR_KEY");
            eprintln!("  • .env file in current directory");
            eprintln!("  • .meshy.env file in home directory");
            eprintln!();
            eprintln!("For testing, you can use: {}", meshy_api::TEST_API_KEY);
            std::process::exit(1);
        });

    // Create client
    let client = MeshyClient::new(&api_key)?;
    info!("Connected to Meshy API");

    match cli.command {
        Commands::TextTo3d {
            prompt,
            style,
            mode,
            output,
            output_format,
        } => {
            info!("Generating 3D model from text: '{}'", prompt);

            let art_style = match style.as_str() {
                "realistic" => ArtStyle::Realistic,
                "sculpture" => ArtStyle::Sculpture,
                _ => {
                    error!(
                        "Invalid art style: {}. Valid options: realistic, sculpture",
                        style
                    );
                    std::process::exit(1);
                }
            };

            let generation_mode = match mode.as_str() {
                "preview" => GenerationMode::Preview,
                "refine" => GenerationMode::Refine,
                _ => {
                    error!("Invalid mode: {}. Valid options: preview, refine", mode);
                    std::process::exit(1);
                }
            };

            let request = TextTo3DRequest::builder()
                .prompt(prompt)
                .art_style(art_style)
                .mode(generation_mode)
                .build();

            let task = client.create_text_to_3d(request).await?;
            info!("Task created: {}", task.id());

            info!("Waiting for task to complete...");
            let result = client.poll_task_until_complete(task.id().clone()).await?;

            match result.status {
                meshy_api::TaskStatus::Succeeded => {
                    info!("✅ Task completed successfully!");

                    if let Some(model_urls) = result.model_urls {
                        let formats: Vec<&String> = model_urls.keys().collect();
                        if formats.len() > 1 {
                            let format_names: Vec<&str> =
                                formats.iter().map(|s| s.as_str()).collect();
                            info!("📋 Available formats: {}", format_names.join(", "));
                        }

                        if let Some(output_path) = output {
                            info!("📥 Downloading ({}) model...", output_format);
                            let model_url = match model_urls.get(&output_format) {
                                Some(model_url) => model_url,
                                None => model_urls.get(formats[0]).unwrap(),
                            };
                            let model_data = client.download_model(model_url).await?;
                            tokio::fs::write(&output_path, model_data).await?;
                            info!("💾 Model saved to: {}", output_path.display());
                        }
                    }
                }
                meshy_api::TaskStatus::Failed => {
                    error!("❌ Task failed: {}", result.error.unwrap_or_default());
                    std::process::exit(1);
                }
                _ => {
                    error!("⏸️ Task in unexpected state: {:?}", result.status);
                    std::process::exit(1);
                }
            }
        }

        Commands::ImageTo3d {
            input: _input,
            output: _output,
        } => {
            // TODO: Implement image-to-3D functionality
            error!("Image-to-3D functionality not yet implemented");
            std::process::exit(1);
        }

        Commands::Balance => {
            let balance = client.get_balance().await?;
            println!("💰 Account Balance: {}", balance.balance);
        }

        Commands::Tasks { limit } => {
            let per_page = std::cmp::min(limit, 50); // API max is 50
            let tasks = client.list_tasks(Some(1), Some(per_page)).await?;

            println!("📋 Recent Text-to-3D Tasks:");
            for task in tasks.iter().take(limit as usize) {
                println!(
                    "  {} - {} ({})",
                    task.id,
                    task.status,
                    task.created_at.format("%Y-%m-%d %H:%M")
                );
                if let Some(url) = task.model_url() {
                    println!("    📦 GLB: {}", url);
                }
            }

            if tasks.len() as u32 == per_page {
                println!(
                    "  ... (showing {} tasks, use pagination for more)",
                    tasks.len()
                );
            }
        }
    }

    Ok(())
}
