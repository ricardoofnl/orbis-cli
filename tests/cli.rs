use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use flate2::Compression;
use sha2::{Digest, Sha256};

fn orbis(home: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_orbis"));
    cmd.env("HOME", home);
    cmd
}

fn make_archive(dir: &Path) -> (PathBuf, String) {
    let src = dir.join("src");
    std::fs::create_dir_all(src.join("bin")).unwrap();
    std::fs::write(src.join("bin/tool"), b"#!/bin/sh\necho ok\n").unwrap();

    let path = dir.join("toolchain.tar.gz");
    let file = File::create(&path).unwrap();
    let encoder = flate2::write::GzEncoder::new(file, Compression::default());
    let mut builder = tar::Builder::new(encoder);
    builder
        .append_dir_all("OpenOrbis/PS4Toolchain", &src)
        .unwrap();
    builder.into_inner().unwrap().finish().unwrap();

    let bytes = std::fs::read(&path).unwrap();
    let hash = format!("{:x}", Sha256::digest(&bytes));
    (path, hash)
}

fn write_registry(dir: &Path, sha256: &str) -> PathBuf {
    let path = dir.join("registry.toml");
    std::fs::write(
        &path,
        format!(
            r#"
[[toolchain]]
name = "openorbis"
version = "v0.5.4"
url = "https://invalid.example/toolchain.tar.gz"
sha256 = "{sha256}"
archive = "tar.gz"
strip_prefix = "OpenOrbis/PS4Toolchain"
"#
        ),
    )
    .unwrap();
    path
}

fn run(cmd: &mut Command) -> Output {
    let output = cmd.output().unwrap();
    assert!(
        output.status.success(),
        "command failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[test]
fn install_list_use_remove_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();

    let (archive, hash) = make_archive(dir.path());
    let registry = write_registry(dir.path(), &hash);

    run(orbis(&home).args([
        "toolchain",
        "install",
        "openorbis",
        "--from-file",
        archive.to_str().unwrap(),
        "--registry",
        registry.to_str().unwrap(),
    ]));

    let tool = home.join(".orbis/toolchains/openorbis/v0.5.4/bin/tool");
    assert!(tool.is_file(), "toolchain was not unpacked");

    let out = run(orbis(&home).args(["toolchain", "list"]));
    assert!(String::from_utf8_lossy(&out.stdout).contains("active"));

    let out = run(orbis(&home).args(["env"]));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("OO_PS4_TOOLCHAIN"));
    assert!(stdout.contains("v0.5.4"));

    run(orbis(&home).args(["toolchain", "remove", "openorbis"]));
    assert!(!home.join(".orbis/toolchains/openorbis/v0.5.4").exists());
}

#[test]
fn checksum_mismatch_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();

    let (archive, _) = make_archive(dir.path());
    let registry = write_registry(dir.path(), &"0".repeat(64));

    let output = orbis(&home)
        .args([
            "toolchain",
            "install",
            "openorbis",
            "--from-file",
            archive.to_str().unwrap(),
            "--registry",
            registry.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("checksum mismatch"), "got: {stderr}");
    assert!(!home.join(".orbis/toolchains/openorbis/v0.5.4").exists());
}
