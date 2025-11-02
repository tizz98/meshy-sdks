# meshy.ai API SDKs

[![CI](https://github.com/tizz98/meshy-sdks/actions/workflows/ci.yml/badge.svg)](https://github.com/tizz98/meshy-sdks/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)

A comprehensive Rust library for the [Meshy AI API](https://meshy.ai), providing AI-powered 3D model generation from text and images.

See [PLAN.md](./PLAN.md) for our detailed step-by-step discussion for developing this library and dependent libraries.

**Short-term (2025)**: Rust SDK crates with feature parity.
**Long-term (2026)**: Python & Typescript SDKs built from the Rust SDK.

## Features

- ✅ **Complete Text-to-3D API Support** - Generate 3D models from text descriptions
- ✅ **Async/Await** - Built on tokio for efficient concurrent operations
- ✅ **Type-Safe** - Strongly typed requests and responses with builder patterns
- ✅ **CLI Tool** - Command-line interface for quick model generation
- ✅ **Webhook Server** - Real-time task status updates via webhooks
- ✅ **Automatic Polling** - Smart polling with exponential backoff
- ✅ **Environment Configuration** - Flexible API key and secret management
- ✅ **ngrok Integration** - Automatic public URLs for webhook development
- 🚧 **Image-to-3D** - Coming soon
- 🚧 **Bambu Lab Integration** - 3D printer workflow optimization (planned)

## Quick Start

```rust
use meshy_api::{MeshyClient, TextTo3DRequest, ArtStyle, GenerationMode};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = MeshyClient::new("your-api-key")?;

    let request = TextTo3DRequest::builder()
        .prompt("A cute cat sitting on a table")
        .art_style(ArtStyle::Realistic)
        .mode(GenerationMode::Preview)
        .build();

    let task = client.create_text_to_3d(request).await?;
    let result = client.poll_task_until_complete(task.id().clone()).await?;

    if let Some(model_url) = result.model_url() {
        println!("Model ready: {}", model_url);
    }

    Ok(())
}
```

## Configuration

### Environment Variables

The Meshy API tools support multiple ways to provide configuration:

1. **Command line arguments** (highest priority)
2. **Environment variables**
3. **`.env` file in current directory**
4. **`.meshy.env` file in home directory** (lowest priority)

#### Supported Environment Variables

- `MESHY_API_KEY` or `API_KEY` - Your Meshy API key
- `MESHY_WEBHOOK_SECRET` or `WEBHOOK_SECRET` - Secret for webhook validation

#### Setting up .env files

Create a `.env` file in your project directory or `.meshy.env` in your home directory:

```bash
# Copy the example file
cp .env.example .env

# Edit with your credentials
MESHY_API_KEY=your_api_key_here
MESHY_WEBHOOK_SECRET=your_webhook_secret_here
```

### ngrok Integration

The webhook server automatically detects and uses [ngrok](https://ngrok.com/) if available in your PATH, providing a public URL for webhook testing. **The same ngrok URL is automatically reused** across sessions to avoid needing to reconfigure webhooks repeatedly.

#### Installation

```bash
# Install ngrok (example for macOS)
brew install ngrok

# Or download from https://ngrok.com/download
```

#### Usage

```bash
# Auto-detect and use ngrok if available
cargo run --package meshy-webhooks --bin meshy-webhook-server

# Force ngrok usage
cargo run --package meshy-webhooks --bin meshy-webhook-server -- --ngrok

# Disable ngrok even if available
cargo run --package meshy-webhooks --bin meshy-webhook-server -- --no-ngrok
```

#### Persistent URLs

When ngrok starts for the first time, you'll see:
```
🚇 Starting new ngrok tunnel for port 3000
🌐 ngrok tunnel established: https://abc123.ngrok.io
💾 Saved ngrok URL to .env for reuse
🎣 Configure your webhook URL in Meshy dashboard to: https://abc123.ngrok.io/webhook
🔗 Webhook settings: https://www.meshy.ai/settings/api
```

On subsequent runs, it will reuse the same URL:
```
🔄 Reusing existing ngrok tunnel: https://abc123.ngrok.io
🎣 Configure your webhook URL in Meshy dashboard to: https://abc123.ngrok.io/webhook
🔗 Webhook settings: https://www.meshy.ai/settings/api
```

The ngrok URL is automatically saved to your `.env` file as `MESHY_NGROK_URL=https://abc123.ngrok.io` and reused until the tunnel expires or becomes inactive.

## Usage

### Command Line Interface

The CLI supports various commands for interacting with the Meshy API:

```bash
# Check account balance
cargo run --package meshy-cli --bin meshy -- balance

# Generate 3D model from text
cargo run --package meshy-cli --bin meshy -- text-to3d "a cute cat" --style realistic --output cat.glb

# List recent tasks
cargo run --package meshy-cli --bin meshy -- tasks --limit 5

# Get help for any command
cargo run --package meshy-cli --bin meshy -- --help
cargo run --package meshy-cli --bin meshy -- text-to3d --help
```

### API Key Configuration

The CLI will automatically load your API key from:
1. `--api-key` command line argument
2. `MESHY_API_KEY` environment variable
3. `.env` file in current directory
4. `.meshy.env` file in home directory

For testing without a real API key:
```bash
# Set test key in .env file
echo "MESHY_API_KEY=msy_dummy_api_key_for_test_mode_12345678" > .env

# Or pass directly via command line
cargo run --package meshy-cli --bin meshy -- --api-key msy_dummy_api_key_for_test_mode_12345678 balance
```

### Webhook Development

Start a webhook server to receive real-time events:

```bash
# Basic webhook server (will use ngrok if available)
cargo run --package meshy-webhooks --bin meshy-webhook-server

# Specify port and webhook secret
cargo run --package meshy-webhooks --bin meshy-webhook-server -- --address 127.0.0.1:8080 --secret your_secret

# Force or disable ngrok
cargo run --package meshy-webhooks --bin meshy-webhook-server -- --ngrok
cargo run --package meshy-webhooks --bin meshy-webhook-server -- --no-ngrok
```

## Testing

Run the full test suite:

```bash
# Run all tests
cargo test --all --all-features

# Run tests with verbose output
cargo test --all --all-features -- --nocapture

# Run clippy lints
cargo clippy --all --all-features -- -D warnings

# Check formatting
cargo fmt --all -- --check
```

The CI pipeline automatically runs all tests, lints, and formatting checks on every push to main and on all pull requests.

## Development

### Project Structure

This is a Cargo workspace with three crates:

- **meshy-api** - Core library with API client and models
- **meshy-cli** - Command-line interface for end users
- **meshy-webhooks** - Standalone webhook server binary

### Building

```bash
# Build all packages
cargo build --all --all-features

# Build examples
cargo build --examples --all-features

# Run a specific example
cargo run --example text_to_3d_basic
```

### Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests and linting: `cargo test --all && cargo clippy --all --all-features -- -D warnings`
5. Format code: `cargo fmt --all`
6. Submit a pull request

All pull requests must pass CI checks before merging.

## Development Status (_changes frequently_)

See [PLAN.md](./PLAN.md) for our detailed step-by-step discussion for developing this library and dependent libraries.
