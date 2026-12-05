use anyhow::{bail, Context, Result};

const DEFAULT_REPO: &str = "orbis-cli/orbis-cli";

pub fn run() -> Result<()> {
    let repo = std::env::var("ORBIS_UPDATE_REPO").unwrap_or_else(|_| DEFAULT_REPO.to_string());
    let client = reqwest::blocking::Client::builder()
        .user_agent(concat!("orbis-cli/", env!("CARGO_PKG_VERSION")))
        .build()
        .context("cannot build http client")?;

    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let response = client.get(&url).send().context("cannot reach github")?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        bail!("no releases are published for {repo} yet");
    }
    if !response.status().is_success() {
        bail!("github returned {}", response.status());
    }

    let text = response.text().context("cannot read release")?;
    let release: serde_json::Value = serde_json::from_str(&text).context("cannot parse release")?;
    let tag = release["tag_name"]
        .as_str()
        .context("release has no tag_name")?;
    let current = env!("CARGO_PKG_VERSION");
    if tag.trim_start_matches('v') == current {
        println!("orbis {current} is up to date");
        return Ok(());
    }

    let asset_name = format!("orbis-{}", target_triple());
    let asset = release["assets"]
        .as_array()
        .and_then(|assets| {
            assets
                .iter()
                .find(|asset| asset["name"].as_str() == Some(asset_name.as_str()))
        })
        .with_context(|| format!("release {tag} has no {asset_name} asset"))?;
    let download = asset["browser_download_url"]
        .as_str()
        .context("asset has no download url")?;

    let exe = std::env::current_exe().context("cannot find the running binary")?;
    let staged = exe.with_extension("new");
    crate::download::fetch(download, &staged, false)?;
    replace(&exe, &staged)?;
    println!("updated orbis {current} -> {tag}");
    Ok(())
}

fn replace(exe: &std::path::Path, staged: &std::path::Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(staged, std::fs::Permissions::from_mode(0o755))?;
    }
    #[cfg(windows)]
    {
        let old = exe.with_extension("old");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(exe, &old).context("cannot move the running binary aside")?;
    }
    std::fs::rename(staged, exe).with_context(|| format!("cannot replace {}", exe.display()))?;
    Ok(())
}

fn target_triple() -> &'static str {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        "x86_64-unknown-linux-gnu"
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        "aarch64-unknown-linux-gnu"
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        "x86_64-apple-darwin"
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        "aarch64-apple-darwin"
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        "x86_64-pc-windows-msvc"
    }
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "windows", target_arch = "x86_64")
    )))]
    {
        "unsupported"
    }
}
