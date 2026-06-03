# earthtask

A minimalist, high-performance CLI utility for monitoring long-running tasks. It wraps your terminal commands and sends a concise notification (Success/Failure) to Telegram upon completion.

## Features
* **Command Wrapping:** Runs your commands natively while monitoring their exit status.
* **Instant Feedback:** Sends a Telegram notification when the task finishes.
* **Status Tracking:** Reports whether the task finished successfully (`✅ Success`) or crashed (`❌ Failed`).
* **Custom Labels:** Use the `-m` flag to attach a description to your tasks.
* **Exit Code Integrity:** Transparently passes through the original command's exit code, making it compatible with existing automation scripts or CI/CD pipelines.

## Installation
1. **Prerequisites:** Ensure you have Rust and Cargo installed.
2. **Build and Install:**
```bash
   git clone https://github.com/earthphum/earthtask.git
   cd earthtask
   cargo build --release
   sudo cp target/release/earthtask /usr/local/bin/
   ```

## Configuration
`earthtask` requires your Telegram Bot details. Add these to your `.bashrc`, `.zshrc`, or environment configuration:

```bash
export TELEGRAM_BOT_TOKEN="your_bot_token_here"
export TELEGRAM_CHAT_ID="your_chat_id_here"
```

## Usage
Use the `-t` flag to enable notifications and `-m` for optional descriptions.
**Important:** Use `--` to separate `earthtask` flags from your actual command.

Basic command:
```bash
earthtask -t -- cargo run --release
```

With a description:
```bash
earthtask -t -m "Compiling backend services" -- cargo build
```

## Why earthtask?
* **Focus:** Run long builds (30m+) and get on with other work without checking the terminal.
* **Error Detection:** Instantly know if a background process failed via your phone.
* **Clean Terminal:** Zero terminal clutter. It behaves exactly like the original command you are running.
