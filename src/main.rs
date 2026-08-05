mod qr;

use anyhow::{Context, Result};
use clap::Parser;
use std::io::{self, Write};
use std::path::PathBuf;

/// QR Code Generator written in Rust
#[derive(Parser, Debug)]
#[command(author, version, about = "Generate QR codes for URLs or text in Rust", long_about = None)]
struct Args {
    /// URL or text to encode into QR code.
    #[arg(value_name = "URL_OR_TEXT")]
    url: Option<String>,

    /// Output file path (e.g., qrcode.png, qrcode.svg).
    #[arg(short, long, default_value = "qrcode.png")]
    output: PathBuf,

    /// Minimum image resolution size in pixels.
    #[arg(short, long, default_value_t = 300)]
    size: u32,

    /// Error Correction Level: L (Low), M (Medium), Q (Quartile), H (High).
    #[arg(short, long, default_value = "M")]
    ecc: String,

    /// Suppress printing QR code in terminal.
    #[arg(short, long)]
    quiet: bool,
}

fn main() -> Result<()> {
    let mut args = Args::parse();

    // If URL is not passed via CLI argument, prompt the user interactively
    let target_url = match args.url.take() {
        Some(u) if !u.trim().is_empty() => u,
        _ => {
            print!("Enter URL or text to encode into QR code: ");
            io::stdout().flush().context("Failed to flush stdout")?;
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .context("Failed to read input")?;
            let trimmed = input.trim().to_string();
            if trimmed.is_empty() {
                anyhow::bail!("URL or text cannot be empty.");
            }
            trimmed
        }
    };

    let ecc_level = qr::parse_ecc_level(&args.ecc)?;

    if !args.quiet {
        println!("\nGenerating QR code for: {}\n", target_url);
        match qr::generate_terminal_string(&target_url, ecc_level) {
            Ok(terminal_qr) => {
                println!("{}", terminal_qr);
            }
            Err(err) => {
                eprintln!("Warning: Could not render terminal QR code: {}", err);
            }
        }
    }

    qr::save_qr_code(&target_url, &args.output, ecc_level, args.size)?;

    println!("\n✅ QR code successfully saved to: {}", args.output.display());

    Ok(())
}
