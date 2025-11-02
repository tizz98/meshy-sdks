//! Utility functions for the Meshy API library

use std::path::PathBuf;
use tracing::{debug, info, warn};

/// Load environment variables from .env files
///
/// This function will look for .env files in the following order:
/// 1. Current working directory (.env)
/// 2. User's home directory (.meshy.env)
///
/// Environment variables from earlier files take precedence over later ones.
pub fn load_env_files() {
    let mut loaded_files = Vec::new();

    // Try to load from current working directory first
    match std::env::current_dir() {
        Ok(cwd) => {
            let env_path = cwd.join(".env");
            if env_path.exists() {
                match dotenvy::from_path(&env_path) {
                    Ok(_) => {
                        debug!("Loaded environment from: {}", env_path.display());
                        loaded_files.push(env_path);
                    }
                    Err(e) => {
                        warn!("Failed to load .env from {}: {}", env_path.display(), e);
                    }
                }
            }
        }
        Err(e) => {
            warn!("Could not get current directory: {}", e);
        }
    }

    // Try to load from user's home directory
    if let Some(home_dir) = dirs::home_dir() {
        let meshy_env_path = home_dir.join(".meshy.env");
        if meshy_env_path.exists() {
            // Only load if we haven't already loaded a .env file to preserve precedence
            match dotenvy::from_path(&meshy_env_path) {
                Ok(_) => {
                    debug!("Loaded environment from: {}", meshy_env_path.display());
                    loaded_files.push(meshy_env_path);
                }
                Err(e) => {
                    warn!(
                        "Failed to load .meshy.env from {}: {}",
                        meshy_env_path.display(),
                        e
                    );
                }
            }
        }
    }

    if !loaded_files.is_empty() {
        info!(
            "Loaded environment variables from: {}",
            loaded_files
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
    } else {
        debug!("No .env files found");
    }
}

/// Get the API key from environment variables or .env files
///
/// Checks the following environment variables in order:
/// 1. MESHY_API_KEY
/// 2. API_KEY
pub fn get_api_key_from_env() -> Option<String> {
    std::env::var("MESHY_API_KEY")
        .or_else(|_| std::env::var("API_KEY"))
        .ok()
}

/// Get the webhook secret from environment variables or .env files
///
/// Checks the following environment variables in order:
/// 1. MESHY_WEBHOOK_SECRET
/// 2. WEBHOOK_SECRET
pub fn get_webhook_secret_from_env() -> Option<String> {
    std::env::var("MESHY_WEBHOOK_SECRET")
        .or_else(|_| std::env::var("WEBHOOK_SECRET"))
        .ok()
}

/// Get the saved ngrok URL from environment variables
pub fn get_saved_ngrok_url() -> Option<String> {
    std::env::var("MESHY_NGROK_URL").ok()
}

/// Save the ngrok URL to the .env file for reuse
pub fn save_ngrok_url_to_env(
    ngrok_url: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Try to find and update existing .env file, or create one in current directory
    let env_path = std::env::current_dir()?.join(".env");

    // Read existing .env content if it exists
    let mut env_content = if env_path.exists() {
        std::fs::read_to_string(&env_path)?
    } else {
        String::new()
    };

    // Check if MESHY_NGROK_URL already exists
    let ngrok_line = format!("MESHY_NGROK_URL={}", ngrok_url);

    if env_content.contains("MESHY_NGROK_URL=") {
        // Replace existing MESHY_NGROK_URL line
        let lines: Vec<&str> = env_content.lines().collect();
        let mut new_lines = Vec::new();

        for line in lines {
            if line.starts_with("MESHY_NGROK_URL=") {
                new_lines.push(ngrok_line.as_str());
            } else {
                new_lines.push(line);
            }
        }
        env_content = new_lines.join("\n");
    } else {
        // Add new line
        if !env_content.is_empty() && !env_content.ends_with('\n') {
            env_content.push('\n');
        }
        env_content.push_str(&format!(
            "\n# Saved ngrok URL for webhook development\n{}\n",
            ngrok_line
        ));
    }

    // Write back to .env file
    std::fs::write(&env_path, env_content)?;
    debug!("Saved ngrok URL to .env file: {}", ngrok_url);

    Ok(())
}

/// Check if ngrok is available in PATH
pub fn is_ngrok_available() -> bool {
    which_ngrok().is_some()
}

/// Find ngrok executable in PATH
pub fn which_ngrok() -> Option<PathBuf> {
    // Check common ngrok binary names
    let ngrok_names = ["ngrok", "ngrok.exe"];

    if let Ok(path_var) = std::env::var("PATH") {
        let paths = std::env::split_paths(&path_var);

        for path in paths {
            for ngrok_name in &ngrok_names {
                let ngrok_path = path.join(ngrok_name);
                if ngrok_path.exists() && ngrok_path.is_file() {
                    return Some(ngrok_path);
                }
            }
        }
    }

    None
}

/// Start ngrok tunnel for the given port
///
/// Returns the public URL if successful. Attempts to reuse existing tunnel if available.
pub async fn start_ngrok_tunnel(
    port: u16,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let ngrok_path = which_ngrok().ok_or("ngrok not found in PATH")?;

    // First, check if we have a saved ngrok URL and if it's still active
    if let Some(saved_url) = get_saved_ngrok_url() {
        if is_ngrok_tunnel_active(&saved_url).await {
            info!("🔄 Reusing existing ngrok tunnel: {}", saved_url);
            info!(
                "🎣 Configure your webhook URL in Meshy dashboard to: {}/webhook",
                saved_url
            );
            info!("🔗 Webhook settings: https://www.meshy.ai/settings/api");
            return Ok(saved_url);
        } else {
            info!("💀 Saved ngrok tunnel is no longer active, creating new one");
        }
    }

    info!("🚇 Starting new ngrok tunnel for port {}", port);

    // Start ngrok in the background
    let mut child = tokio::process::Command::new(&ngrok_path)
        .args(["http", &port.to_string()])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()?;

    // Give ngrok a moment to start
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    // Get the public URL from ngrok API
    let public_url = get_ngrok_public_url().await?;

    info!("🌐 ngrok tunnel established: {}", public_url);
    info!(
        "🎣 Configure your webhook URL in Meshy dashboard to: {}/webhook",
        public_url
    );
    info!("🔗 Webhook settings: https://www.meshy.ai/settings/api");

    // Save the URL to .env for future reuse
    if let Err(e) = save_ngrok_url_to_env(&public_url) {
        warn!("Failed to save ngrok URL to .env: {}", e);
    } else {
        info!("💾 Saved ngrok URL to .env for reuse");
    }

    // Spawn a task to keep ngrok running and clean up when the program exits
    tokio::spawn(async move {
        let _ = child.wait().await;
    });

    Ok(public_url)
}

/// Check if a saved ngrok tunnel is still active by testing the URL
async fn is_ngrok_tunnel_active(url: &str) -> bool {
    let client = reqwest::Client::new();

    // Try to make a simple request to the ngrok URL
    // We expect it to return some response (even an error from our webhook server)
    match client
        .get(url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
    {
        Ok(_) => {
            debug!("Saved ngrok tunnel is still active: {}", url);
            true
        }
        Err(_) => {
            debug!("Saved ngrok tunnel is not responding: {}", url);
            false
        }
    }
}

/// Get the public URL from ngrok's local API
async fn get_ngrok_public_url() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    use std::time::Duration;

    let client = reqwest::Client::new();
    let mut attempts = 0;
    const MAX_ATTEMPTS: u32 = 10;

    while attempts < MAX_ATTEMPTS {
        match client.get("http://127.0.0.1:4040/api/tunnels").send().await {
            Ok(response) => {
                if let Ok(json) = response.json::<serde_json::Value>().await {
                    if let Some(tunnels) = json["tunnels"].as_array() {
                        for tunnel in tunnels {
                            if let Some(public_url) = tunnel["public_url"].as_str() {
                                if public_url.starts_with("https://") {
                                    return Ok(public_url.to_string());
                                }
                            }
                        }
                    }
                }
            }
            Err(_) => {
                // ngrok API not ready yet, wait and retry
                tokio::time::sleep(Duration::from_millis(500)).await;
                attempts += 1;
                continue;
            }
        }

        tokio::time::sleep(Duration::from_millis(500)).await;
        attempts += 1;
    }

    Err("Could not get ngrok public URL after multiple attempts".into())
}
