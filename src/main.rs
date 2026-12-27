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

    /// Extractor arguments forwarded to yt-dlp (e.g. "generic:impersonate"); repeatable
    #[arg(long = "extractor-args", value_name = "IE_KEY:ARGS")]
    extractor_args: Vec<String>,

    /// Client to impersonate for requests (e.g. "chrome", "chrome:macos-15")
    #[arg(long, value_name = "CLIENT[:OS]")]
    impersonate: Option<String>,

    /// Netscape-format cookie file to send to the site
    #[arg(long, value_name = "FILE")]
    cookies: Option<String>,

    /// Load cookies from a browser (e.g. "chrome", "safari:Default")
    #[arg(long, value_name = "BROWSER[:PROFILE]")]
    cookies_from_browser: Option<String>,

    /// Additional arguments passed verbatim to yt-dlp after "--"
    #[arg(last = true, value_name = "YT_DLP_ARGS")]
    yt_dlp_args: Vec<String>,
}

fn build_command(args: &Args) -> Command {
    let mut cmd = Command::new("yt-dlp");

    if args.list_formats {
        cmd.arg("-F");
    } else {
        cmd.arg("-f").arg(&args.format);
        cmd.arg("-o").arg(&args.output);
    }

    if args.no_playlist {
        cmd.arg("--no-playlist");
    }

    for extractor_arg in &args.extractor_args {
        cmd.arg("--extractor-args").arg(extractor_arg);
    }

    if let Some(impersonate) = &args.impersonate {
        cmd.arg("--impersonate").arg(impersonate);
    }

    if let Some(cookies) = &args.cookies {
        cmd.arg("--cookies").arg(cookies);
    }

    if let Some(browser) = &args.cookies_from_browser {
        cmd.arg("--cookies-from-browser").arg(browser);
    }

    cmd.args(&args.yt_dlp_args);
    cmd.arg(&args.url);
    cmd
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure_ytdlp()?;

    let mut cmd = build_command(&args);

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

#[cfg(test)]
mod tests {
    use super::*;

    fn args_for(argv: &[&str]) -> Vec<String> {
        let args = Args::parse_from(argv);
        build_command(&args)
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn forwards_extractor_args_impersonate_and_cookies() {
        let got = args_for(&[
            "media-fetch",
            "https://example.com/video",
            "--extractor-args",
            "generic:impersonate",
            "--impersonate",
            "chrome",
            "--cookies-from-browser",
            "safari",
        ]);

        assert_eq!(
            got,
            vec![
                "-f",
                "bv*+ba/b",
                "-o",
                "%(title)s.%(ext)s",
                "--extractor-args",
                "generic:impersonate",
                "--impersonate",
                "chrome",
                "--cookies-from-browser",
                "safari",
                "https://example.com/video",
            ]
        );
    }

    #[test]
    fn forwards_trailing_yt_dlp_args() {
        let got = args_for(&[
            "media-fetch",
            "https://example.com/video",
            "--",
            "--extractor-args",
            "generic:impersonate",
        ]);

        assert_eq!(
            got,
            vec![
                "-f",
                "bv*+ba/b",
                "-o",
                "%(title)s.%(ext)s",
                "--extractor-args",
                "generic:impersonate",
                "https://example.com/video",
            ]
        );
    }
}
