use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use indicatif::{ProgressBar, ProgressStyle};

pub mod extract;

const ATTEMPTS: u32 = 3;

/// download `url` to `dest`, resuming a partial file when the server allows it
pub fn fetch(url: &str, dest: &Path, quiet: bool) -> Result<()> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }

    let client = client()?;

    let mut last_error = None;
    for attempt in 1..=ATTEMPTS {
        match attempt_download(&client, url, dest, quiet) {
            Ok(()) => return Ok(()),
            Err(err) => {
                last_error = Some(err);
                if attempt < ATTEMPTS {
                    std::thread::sleep(Duration::from_secs(2 * attempt as u64));
                }
            }
        }
    }
    Err(last_error.unwrap_or_else(|| anyhow::anyhow!("download failed")))
}

fn attempt_download(
    client: &reqwest::blocking::Client,
    url: &str,
    dest: &Path,
    quiet: bool,
) -> Result<()> {
    let existing = std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0);

    let mut request = client.get(url);
    if existing > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={existing}-"));
    }
    let mut response = request.send().context("request failed")?;

    let resumed = response.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    if !response.status().is_success() {
        bail!("server returned {}", response.status());
    }

    let total = response
        .content_length()
        .map(|len| len + if resumed { existing } else { 0 });
    let bar = progress(total, quiet);

    let mut file = if resumed {
        OpenOptions::new().append(true).open(dest)?
    } else {
        std::fs::File::create(dest)?
    };

    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = response.read(&mut buffer).context("read failed")?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read]).context("write failed")?;
        bar.inc(read as u64);
    }
    file.flush()?;
    bar.finish_and_clear();
    Ok(())
}

fn client() -> Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .user_agent(concat!("orbis-cli/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(300))
        .build()
        .context("cannot build http client")
}

/// read a small remote file, used for registries
pub fn fetch_text(url: &str) -> Result<String> {
    let response = client()?.get(url).send().context("request failed")?;
    if !response.status().is_success() {
        bail!("server returned {}", response.status());
    }
    response.text().context("cannot read response")
}

fn progress(total: Option<u64>, quiet: bool) -> ProgressBar {
    if quiet {
        return ProgressBar::hidden();
    }
    match total {
        Some(total) => {
            let bar = ProgressBar::new(total);
            bar.set_style(
                ProgressStyle::with_template("{spinner} {bytes}/{total_bytes} ({eta}) {wide_bar}")
                    .unwrap_or_else(|_| ProgressStyle::default_bar()),
            );
            bar
        }
        None => ProgressBar::new_spinner(),
    }
}
