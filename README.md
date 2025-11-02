# meshy.ai API SDKs

See [PLAN.md](./PLAN.md) for our detailed step-by-step discussion for developing this library and dependent libraries.

**Short-term (2025)**: Rust SDK crates with feature parity.
**Long-term (2026)**: Python & Typescript SDKs built from the Rust SDK.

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

## Development Status (_changes frequently_)

See [PLAN.md](./PLAN.md) for our detailed step-by-step discussion for developing this library and dependent libraries.
