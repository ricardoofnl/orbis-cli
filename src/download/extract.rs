use std::fs::File;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::registry::Archive;

/// join `rel` under `dest`, refusing anything that escapes it
pub fn safe_join(dest: &Path, rel: &Path) -> Result<PathBuf> {
    let mut out = dest.to_path_buf();
    for component in rel.components() {
        match component {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            _ => bail!("archive contains an unsafe path: {}", rel.display()),
        }
    }
    Ok(out)
}

/// strip `prefix` components from an archive path
pub fn strip(prefix: Option<&str>, path: &Path) -> PathBuf {
    let Some(prefix) = prefix else {
        return path.to_path_buf();
    };
    let prefix: Vec<_> = Path::new(prefix).components().collect();
    let parts: Vec<_> = path.components().collect();
    if parts.len() > prefix.len() && parts[..prefix.len()] == prefix[..] {
        parts[prefix.len()..].iter().collect()
    } else {
        path.to_path_buf()
    }
}

pub fn extract(archive: Archive, file: &Path, dest: &Path, prefix: Option<&str>) -> Result<()> {
    match archive {
        Archive::TarGz => extract_tar_gz(file, dest, prefix),
        Archive::Zip => extract_zip(file, dest, prefix),
    }
}

fn extract_tar_gz(file: &Path, dest: &Path, prefix: Option<&str>) -> Result<()> {
    let reader = File::open(file).with_context(|| format!("cannot open {}", file.display()))?;
    let decoder = flate2::read::GzDecoder::new(reader);
    let mut archive = tar::Archive::new(decoder);

    for entry in archive.entries().context("cannot read tar archive")? {
        let mut entry = entry.context("cannot read tar entry")?;
        let path = entry.path().context("tar entry has no path")?;
        let rel = strip(prefix, &path);
        if rel.as_os_str().is_empty() {
            continue;
        }
        let out = safe_join(dest, &rel)?;
        if entry.header().entry_type().is_dir() {
            std::fs::create_dir_all(&out)
                .with_context(|| format!("cannot create {}", out.display()))?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        entry
            .unpack(&out)
            .with_context(|| format!("cannot extract {}", out.display()))?;
    }
    Ok(())
}

fn extract_zip(file: &Path, dest: &Path, prefix: Option<&str>) -> Result<()> {
    let file = File::open(file).with_context(|| format!("cannot open {}", file.display()))?;
    let mut archive = zip::ZipArchive::new(file).context("cannot read zip archive")?;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).context("cannot read zip entry")?;
        let Some(path) = entry.enclosed_name() else {
            bail!("zip contains an unsafe path: {}", entry.name());
        };
        let rel = strip(prefix, &path);
        if rel.as_os_str().is_empty() {
            continue;
        }
        let out = safe_join(dest, &rel)?;
        if entry.is_dir() {
            std::fs::create_dir_all(&out)
                .with_context(|| format!("cannot create {}", out.display()))?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        let mut writer =
            File::create(&out).with_context(|| format!("cannot create {}", out.display()))?;
        std::io::copy(&mut entry, &mut writer)
            .with_context(|| format!("cannot extract {}", out.display()))?;
        #[cfg(unix)]
        if let Some(mode) = entry.unix_mode() {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&out, std::fs::Permissions::from_mode(mode));
        }
    }
    Ok(())
}

pub fn sha256_file(path: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn verify(path: &Path, expected: &str) -> Result<()> {
    let actual = sha256_file(path)?;
    if !actual.eq_ignore_ascii_case(expected) {
        bail!(
            "checksum mismatch for {}\n  expected {}\n  actual   {}",
            path.display(),
            expected,
            actual
        );
    }
    Ok(())
}

#[allow(dead_code)]
fn touch(path: &Path) -> Result<()> {
    File::create(path)?.write_all(b"")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_archive_prefix() {
        let rel = strip(
            Some("OpenOrbis/PS4Toolchain"),
            Path::new("OpenOrbis/PS4Toolchain/bin/linux/create-fself"),
        );
        assert_eq!(rel, PathBuf::from("bin/linux/create-fself"));
    }

    #[test]
    fn leaves_unrelated_paths_alone() {
        let rel = strip(Some("prefix"), Path::new("other/file"));
        assert_eq!(rel, PathBuf::from("other/file"));
    }

    #[test]
    fn rejects_parent_traversal() {
        assert!(safe_join(Path::new("/tmp/dest"), Path::new("../evil")).is_err());
    }

    #[test]
    fn checksum_of_known_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("data");
        std::fs::write(&file, b"abc").unwrap();
        assert_eq!(
            sha256_file(&file).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
