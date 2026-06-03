use clap::Parser;
use std::process::Command;

#[derive(Parser)]
#[command(author, version, about = "Minimalist task notifier with message")]
struct Cli {
    #[arg(short, long)]
    telegram: bool,
    #[arg(short, long)]
    message: Option<String>,

    #[arg(trailing_var_arg = true, allow_hyphen_values = true, required = true)]
    run: Vec<String>,
}

fn main() {
    let args = Cli::parse();

    let output = Command::new(&args.run[0])
        .args(&args.run[1..])
        .status()
        .expect("Failed to execute command");

    if args.telegram {
        let status = if output.success() {
            "✅ Success"
        } else {
            "❌ Failed"
        };
        let cmd = args.run.join(" ");
        let msg_text = match args.message {
            Some(m) => format!("{} | Task: `{}`\nDesc: *{}*", status, cmd, m),
            None => format!("{} | Task: `{}`", status, cmd),
        };

        let _ = send_telegram(&msg_text);
    }

    std::process::exit(output.code().unwrap_or(0));
}

fn send_telegram(message: &str) -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN")?;
    let chat_id = std::env::var("TELEGRAM_CHAT_ID")?;
    let url = format!("https://api.telegram.org/bot{}/sendMessage", token);

    let client = reqwest::blocking::Client::new();
    client
        .post(url)
        .json(&serde_json::json!({
            "chat_id": chat_id,
            "text": message,
            "parse_mode": "Markdown"
        }))
        .send()?;

    Ok(())
}
