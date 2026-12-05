use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::project::{Project, ProjectConfig, ProjectKind};
use crate::sfo::Sfo;

pub fn run() -> Result<()> {
    let (path, config) = ProjectConfig::find()?;
    let root = path.parent().context("orbis.toml has no parent")?;
    let project = &config.project;

    project.validate()?;
    println!("ok    orbis.toml");

    match project.kind {
        ProjectKind::Ps4App => check_sce_sys(root, project)?,
        ProjectKind::Cheat => check_cheats(root, project)?,
        ProjectKind::Patch => check_patches(root, project)?,
        ProjectKind::Ps5Payload | ProjectKind::GoldhenPlugin => {}
    }

    Ok(())
}

fn check_sce_sys(root: &Path, project: &Project) -> Result<()> {
    let sce_sys = root.join("sce_sys");
    if !sce_sys.is_dir() {
        bail!("sce_sys/ is missing");
    }

    let icon = sce_sys.join("icon0.png");
    if !icon.is_file() {
        bail!("sce_sys/icon0.png is missing");
    }
    let (width, height, color) = png_header(&icon)?;
    if (width, height) != (512, 512) || color != 2 {
        bail!(
            "sce_sys/icon0.png must be 512x512 24-bit RGB, got {width}x{height} color type {color}"
        );
    }
    println!("ok    sce_sys/icon0.png");

    if !sce_sys.join("about/right.sprx").is_file() {
        bail!("sce_sys/about/right.sprx is missing");
    }
    println!("ok    sce_sys/about/right.sprx");

    let sfo_path = sce_sys.join("param.sfo");
    if !sfo_path.is_file() {
        println!("warn  sce_sys/param.sfo is missing; `orbis build` writes it");
        return Ok(());
    }
    let bytes = std::fs::read(&sfo_path)?;
    let sfo = Sfo::parse(&bytes)?;
    for key in [
        "APP_TYPE",
        "APP_VER",
        "ATTRIBUTE",
        "CATEGORY",
        "CONTENT_ID",
        "DOWNLOAD_DATA_SIZE",
        "SYSTEM_VER",
        "TITLE",
        "TITLE_ID",
        "VERSION",
    ] {
        if !sfo.entries().any(|(name, _)| name == key) {
            bail!("sce_sys/param.sfo is missing {key}");
        }
    }
    if let Some((_, value)) = sfo.entries().find(|(name, _)| name.as_str() == "TITLE_ID") {
        let text = match value {
            crate::sfo::Value::Str(text) => text.as_str(),
            _ => "",
        };
        if text != project.title_id {
            bail!(
                "sce_sys/param.sfo TITLE_ID is {text:?}, orbis.toml says {:?}",
                project.title_id
            );
        }
    }
    println!("ok    sce_sys/param.sfo");
    Ok(())
}

fn check_cheats(root: &Path, project: &Project) -> Result<()> {
    let mut found = 0;
    for file in files_with(root, &["json", "shn", "mc4"])? {
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !name.starts_with(&project.title_id) {
            bail!("{name} does not start with title id {}", project.title_id);
        }
        match file.extension().and_then(|e| e.to_str()) {
            Some("json") => check_cheat_json(&file)?,
            Some("shn") => check_xml(&file, "Trainer")?,
            _ => {}
        }
        println!("ok    {}", file.display());
        found += 1;
    }
    if found == 0 {
        bail!("no cheat files found in {}", root.display());
    }
    Ok(())
}

fn check_cheat_json(file: &Path) -> Result<()> {
    let text = std::fs::read_to_string(file)?;
    let value: serde_json::Value = serde_json::from_str(&text)
        .with_context(|| format!("{} is not valid json", file.display()))?;
    for key in ["name", "id", "version", "mods"] {
        if value.get(key).is_none() {
            bail!("{} is missing {key}", file.display());
        }
    }
    Ok(())
}

fn check_patches(root: &Path, project: &Project) -> Result<()> {
    let expected = root.join(format!("{}.xml", project.title_id));
    if !expected.is_file() {
        bail!("{} is missing", expected.display());
    }
    check_xml(&expected, "Patch")?;
    println!("ok    {}", expected.display());
    Ok(())
}

fn check_xml(file: &Path, root_tag: &str) -> Result<()> {
    let text = std::fs::read_to_string(file)?;
    let doc = roxmltree::Document::parse(&text)
        .with_context(|| format!("{} is not valid xml", file.display()))?;
    if doc.root_element().tag_name().name() != root_tag {
        bail!("{} must have a <{root_tag}> root element", file.display());
    }
    Ok(())
}

fn files_with(root: &Path, extensions: &[&str]) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in
        std::fs::read_dir(root).with_context(|| format!("cannot read {}", root.display()))?
    {
        let path = entry?.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|ext| extensions.contains(&ext))
        {
            out.push(path);
        }
    }
    Ok(out)
}

fn png_header(path: &Path) -> Result<(u32, u32, u8)> {
    let bytes = std::fs::read(path)?;
    if bytes.len() < 33 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
        bail!("{} is not a png", path.display());
    }
    if &bytes[12..16] != b"IHDR" {
        bail!("{} has no IHDR chunk", path.display());
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    Ok((width, height, bytes[25]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_header_reads_size_and_color() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("icon.png");
        let mut bytes = vec![0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
        bytes.extend_from_slice(&[0, 0, 0, 13]);
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&512u32.to_be_bytes());
        bytes.extend_from_slice(&512u32.to_be_bytes());
        bytes.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
        std::fs::write(&path, bytes).unwrap();
        assert_eq!(png_header(&path).unwrap(), (512, 512, 2));
    }

    #[test]
    fn non_png_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("icon.png");
        std::fs::write(&path, b"nope").unwrap();
        assert!(png_header(&path).is_err());
    }
}
