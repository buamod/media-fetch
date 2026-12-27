use anyhow::{bail, Context, Result};
use clap::Parser;
use std::process::Command;

/// Download public or authorized media via yt-dlp.
#[derive(Parser, Debug)]
#[command(name = "media-fetch", version, about)]
struct Args {
    /// URL of the media to fetch
    url: String,

    /// Output template passed to yt-dlp -o
    #[arg(short, long, default_value = "%(title)s.%(ext)s")]
    output: String,

    /// yt-dlp format selector (e.g. "bv*+ba/b", "bestaudio")
    #[arg(short, long, default_value = "bv*+ba/b")]
    format: String,

    /// List available formats instead of downloading
    #[arg(long)]
    list_formats: bool,

    /// Print the yt-dlp command without running it
    #[arg(long)]
    dry_run: bool,

    /// Pass --no-playlist to yt-dlp
    #[arg(long)]
    no_playlist: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure_ytdlp()?;

    let mut cmd = Command::new("yt-dlp");
    cmd.arg(&args.url);

    if args.list_formats {
        cmd.arg("-F");
    } else {
        cmd.arg("-f").arg(&args.format);
        cmd.arg("-o").arg(&args.output);
    }

    if args.no_playlist {
        cmd.arg("--no-playlist");
    }

    if args.dry_run {
        let rendered: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        println!("yt-dlp {}", rendered.join(" "));
        return Ok(());
    }

    let status = cmd.status().context("failed to spawn yt-dlp")?;
    if !status.success() {
        bail!("yt-dlp exited with {status}");
    }
    Ok(())
}

fn ensure_ytdlp() -> Result<()> {
    let ok = Command::new("yt-dlp")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if ok {
        return Ok(());
    }

    bail!(
        "yt-dlp not found on PATH.\n\
         Install it first, e.g.:\n  \
         pipx install yt-dlp\n  \
         brew install yt-dlp\n  \
         or download a binary from https://github.com/yt-dlp/yt-dlp/releases"
    )
}
