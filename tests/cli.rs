use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use flate2::Compression;
use sha2::{Digest, Sha256};

fn orbis(home: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_orbis"));
    // ORBIS_HOME works on every OS; dirs ignores env vars on windows
    cmd.env("ORBIS_HOME", home)
        .env("HOME", home)
        .env("USERPROFILE", home);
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

    let tool = home.join("toolchains/openorbis/v0.5.4/bin/tool");
    assert!(tool.is_file(), "toolchain was not unpacked");

    let out = run(orbis(&home).args(["toolchain", "list"]));
    assert!(String::from_utf8_lossy(&out.stdout).contains("active"));

    let out = run(orbis(&home).args(["env"]));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("OO_PS4_TOOLCHAIN"));
    assert!(stdout.contains("v0.5.4"));

    run(orbis(&home).args(["toolchain", "remove", "openorbis"]));
    assert!(!home.join("toolchains/openorbis/v0.5.4").exists());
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
    assert!(!home.join("toolchains/openorbis/v0.5.4").exists());
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn templates_scaffold_without_leftover_placeholders() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let work = dir.path().join("work");
    std::fs::create_dir_all(&work).unwrap();

    for template in ["ps4-homebrew-hello", "ps5-payload-hello", "cheat", "patch"] {
        let name = format!("proj-{template}");
        let mut cmd = orbis(&home);
        cmd.current_dir(&work).args([
            "new",
            &name,
            "--template",
            template,
            "--title-id",
            "CUSA12345",
        ]);
        run(&mut cmd);

        let project = work.join(&name);
        assert!(
            project.join("orbis.toml").is_file(),
            "{template} has no orbis.toml"
        );

        let mut files = Vec::new();
        walk(&project, &mut files);
        for file in files {
            if let Ok(text) = std::fs::read_to_string(&file) {
                assert!(
                    !text.contains("{{"),
                    "{} still has a placeholder",
                    file.display()
                );
            }
        }
    }
}

#[test]
fn new_refuses_to_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let work = dir.path().join("work");
    std::fs::create_dir_all(&work).unwrap();

    let mut cmd = orbis(&home);
    cmd.current_dir(&work).args([
        "new",
        "demo",
        "--template",
        "patch",
        "--title-id",
        "CUSA12345",
    ]);
    run(&mut cmd);

    let output = orbis(&home)
        .current_dir(&work)
        .args([
            "new",
            "demo",
            "--template",
            "patch",
            "--title-id",
            "CUSA12345",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("already exists"));
}

#[test]
fn validate_accepts_generated_patch() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let work = dir.path().join("work");
    std::fs::create_dir_all(&work).unwrap();

    let mut cmd = orbis(&home);
    cmd.current_dir(&work).args([
        "new",
        "fix",
        "--template",
        "patch",
        "--title-id",
        "CUSA12345",
    ]);
    run(&mut cmd);

    let mut cmd = orbis(&home);
    cmd.current_dir(work.join("fix")).arg("validate");
    run(&mut cmd);
}

#[test]
fn validate_rejects_broken_patch() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let work = dir.path().join("work");
    std::fs::create_dir_all(&work).unwrap();

    let mut cmd = orbis(&home);
    cmd.current_dir(&work).args([
        "new",
        "fix",
        "--template",
        "patch",
        "--title-id",
        "CUSA12345",
    ]);
    run(&mut cmd);

    std::fs::write(work.join("fix/CUSA12345.xml"), "<Patch>").unwrap();

    let output = orbis(&home)
        .current_dir(work.join("fix"))
        .arg("validate")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("not valid xml"));
}

#[test]
fn send_writes_the_file_to_a_socket() {
    use std::io::Read;
    use std::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();

    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let payload = b"hello payload".to_vec();
    let file = dir.path().join("payload.elf");
    std::fs::write(&file, &payload).unwrap();

    let receiver = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut buffer = Vec::new();
        socket.read_to_end(&mut buffer).unwrap();
        buffer
    });

    let mut cmd = orbis(&home);
    cmd.args([
        "send",
        file.to_str().unwrap(),
        "--ip",
        "127.0.0.1",
        "--port",
        &port.to_string(),
    ]);
    run(&mut cmd);

    assert_eq!(receiver.join().unwrap(), payload);
}

#[test]
fn registry_add_list_remove() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();

    let extra = dir.path().join("extra.toml");
    std::fs::write(
        &extra,
        r#"
[[toolchain]]
name = "custom"
version = "1.0"
url = "https://example.com/custom.tar.gz"
sha256 = "00"
archive = "tar.gz"
"#,
    )
    .unwrap();

    let mut cmd = orbis(&home);
    cmd.args(["registry", "add", "extra", extra.to_str().unwrap()]);
    run(&mut cmd);

    let out = run(orbis(&home).args(["registry", "list"]));
    assert!(String::from_utf8_lossy(&out.stdout).contains("extra"));

    let out = run(orbis(&home).args(["toolchain", "list"]));
    assert!(String::from_utf8_lossy(&out.stdout).contains("custom"));

    run(orbis(&home).args(["registry", "remove", "extra"]));
    let out = run(orbis(&home).args(["registry", "list"]));
    assert!(!String::from_utf8_lossy(&out.stdout).contains("extra"));
}
