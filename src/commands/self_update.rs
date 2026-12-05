use std::path::Path;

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

    let asset_name = format!("orbiscli-{}.zip", target_triple());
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
    let archive = exe.with_extension("zip");
    let staged = exe.with_extension("new");
    crate::download::fetch(download, &archive, false)?;
    extract_binary(&archive, &staged)?;
    replace(&exe, &staged)?;
    let _ = std::fs::remove_file(&archive);
    println!("updated orbis {current} -> {tag}");
    Ok(())
}

fn extract_binary(archive: &Path, dest: &Path) -> Result<()> {
    let file = std::fs::File::open(archive)
        .with_context(|| format!("cannot open {}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file).context("cannot read the update archive")?;
    let index = (0..zip.len())
        .find(|index| {
            zip.by_index(*index)
                .ok()
                .and_then(|entry| entry.enclosed_name().map(|p| p.to_path_buf()))
                .and_then(|path| {
                    path.file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                })
                .is_some_and(|name| name.starts_with("orbiscli"))
        })
        .context("the update archive has no orbiscli binary")?;

    let mut entry = zip.by_index(index)?;
    let mut out =
        std::fs::File::create(dest).with_context(|| format!("cannot create {}", dest.display()))?;
    std::io::copy(&mut entry, &mut out).context("cannot extract the update binary")?;
    Ok(())
}

fn replace(exe: &Path, staged: &Path) -> Result<()> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn extracts_the_binary_from_the_zip() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("update.zip");
        let file = std::fs::File::create(&archive).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        writer
            .start_file("orbiscli", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"binary").unwrap();
        writer.finish().unwrap();

        let dest = dir.path().join("orbiscli");
        extract_binary(&archive, &dest).unwrap();
        assert_eq!(std::fs::read(dest).unwrap(), b"binary");
    }

    #[test]
    fn missing_binary_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("update.zip");
        let file = std::fs::File::create(&archive).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        writer
            .start_file("readme.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"nope").unwrap();
        writer.finish().unwrap();

        assert!(extract_binary(&archive, &dir.path().join("out")).is_err());
    }
}
