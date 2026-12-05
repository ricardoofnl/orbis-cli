use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

use crate::cli::BuildArgs;
use crate::config::{self, GlobalConfig};
use crate::platform;
use crate::project::{Project, ProjectConfig, ProjectKind};
use crate::sfo::Sfo;

pub fn run(args: BuildArgs) -> Result<()> {
    let (path, config) = ProjectConfig::find()?;
    let root = path.parent().context("orbis.toml has no parent")?;
    let target = args.target.as_deref().unwrap_or("all");

    config.project.validate()?;

    match config.project.kind {
        ProjectKind::Ps4App => build_ps4(root, &config, target, args.release),
        ProjectKind::Ps5Payload => build_ps5(root, &config, target, args.release),
        ProjectKind::GoldhenPlugin => build_plugin(root, &config, target, args.release),
        ProjectKind::Cheat | ProjectKind::Patch => {
            println!(
                "{} project has nothing to build; copy the files to the console",
                config.project.name
            );
            Ok(())
        }
    }
}

fn build_ps4(root: &Path, config: &ProjectConfig, target: &str, release: bool) -> Result<()> {
    let project = &config.project;
    let toolchain = toolchain_root(project, "openorbis")?;
    let build = root.join("build");
    std::fs::create_dir_all(&build)
        .with_context(|| format!("cannot create {}", build.display()))?;

    let objects = compile(
        root,
        &build,
        &toolchain,
        &config.build.sources,
        &config.build.includes,
        &config.build.flags,
        release,
    )?;

    let elf = build.join(format!("{}.elf", project.name));
    link_ps4(&toolchain, &objects, &elf, &config.build.libs)?;
    println!("built {}", elf.display());
    if target == "elf" {
        return Ok(());
    }

    let fself = tool(&toolchain, "create-fself")?;
    let oelf = build.join(format!("{}.oelf", project.name));
    let eboot = build.join("eboot.bin");
    let mut cmd = Command::new(fself);
    cmd.arg(format!("-in={}", elf.display()))
        .arg(format!("-out={}", oelf.display()))
        .arg("--eboot")
        .arg(&eboot)
        .arg("--paid")
        .arg("0x3800000000000011");
    exec(&mut cmd, "create-fself")?;
    println!("built {}", eboot.display());
    if target == "eboot" {
        return Ok(());
    }

    write_param_sfo(root, project)?;
    build_pkg(root, &toolchain, project)
}

fn build_ps5(root: &Path, config: &ProjectConfig, target: &str, release: bool) -> Result<()> {
    if target == "pkg" {
        bail!("ps5-payload builds a raw ELF; there is no pkg step for payloads");
    }
    let project = &config.project;
    let toolchain = toolchain_root(project, "ps5-sdk")?;
    let build = root.join("build");
    std::fs::create_dir_all(&build)
        .with_context(|| format!("cannot create {}", build.display()))?;

    let clang = toolchain.join("bin").join(if cfg!(windows) {
        "prospero-clang.cmd"
    } else {
        "prospero-clang"
    });
    if !clang.is_file() {
        bail!("{} is missing; reinstall ps5-sdk", clang.display());
    }

    let elf = build.join(format!("{}.elf", project.name));
    let mut cmd = Command::new(clang);
    cmd.args(["-Wall", "-Werror", "-g"]);
    if release {
        cmd.arg("-O2");
    }
    for flag in &config.build.flags {
        cmd.arg(flag);
    }
    cmd.arg("-o").arg(&elf);
    for source in &config.build.sources {
        cmd.arg(root.join(source));
    }
    cmd.env("PS5_PAYLOAD_SDK", &toolchain);
    exec(&mut cmd, "prospero-clang")?;
    println!("built {}", elf.display());
    Ok(())
}

fn build_plugin(root: &Path, config: &ProjectConfig, target: &str, release: bool) -> Result<()> {
    let project = &config.project;
    let toolchain = toolchain_root(project, "openorbis")?;
    let sdk = root.join("vendor/goldhen-sdk");
    if !sdk.is_dir() {
        bail!(
            "vendor/goldhen-sdk is missing; recreate the project from the goldhen-plugin template"
        );
    }

    let mut make = Command::new("make");
    make.current_dir(&sdk).env("OO_PS4_TOOLCHAIN", &toolchain);
    exec(&mut make, "make (goldhen sdk)")?;

    let build = root.join("build");
    std::fs::create_dir_all(&build)
        .with_context(|| format!("cannot create {}", build.display()))?;

    let mut includes = vec![sdk.join("include")];
    includes.extend(config.build.includes.iter().map(|inc| root.join(inc)));
    let objects = compile(
        root,
        &build,
        &toolchain,
        &config.build.sources,
        &includes
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>(),
        &config.build.flags,
        release,
    )?;

    let elf = build.join(format!("{}.elf", project.name));
    let mut cmd = Command::new("ld.lld");
    cmd.arg(sdk.join("build/crtprx.o"))
        .args(&objects)
        .arg("-o")
        .arg(&elf)
        .args(["-m", "elf_x86_64", "-pie", "--script"])
        .arg(toolchain.join("link.x"))
        .arg("-e")
        .arg("_init")
        .arg("--eh-frame-hdr")
        .arg("-L")
        .arg(toolchain.join("lib"))
        .arg("-L")
        .arg(&sdk);
    for lib in effective_libs(&config.build.libs, &["-lSceLibcInternal", "-lGoldHEN_Hook"]) {
        cmd.arg(lib);
    }
    exec(&mut cmd, "ld.lld")?;
    println!("built {}", elf.display());
    if target == "elf" {
        return Ok(());
    }

    let fself = tool(&toolchain, "create-fself")?;
    let oelf = build.join(format!("{}.oelf", project.name));
    let prx = build.join(format!("{}.prx", project.name));
    let mut cmd = Command::new(fself);
    cmd.arg(format!("-in={}", elf.display()))
        .arg(format!("-out={}", oelf.display()))
        .arg(format!("--lib={}", prx.display()))
        .arg("--paid")
        .arg("0x3800000000000011");
    exec(&mut cmd, "create-fself")?;
    println!("built {}", prx.display());
    Ok(())
}

fn compile(
    root: &Path,
    build: &Path,
    toolchain: &Path,
    sources: &[String],
    includes: &[String],
    flags: &[String],
    release: bool,
) -> Result<Vec<PathBuf>> {
    if sources.is_empty() {
        bail!("no sources configured under [build] in orbis.toml");
    }
    let mut objects = Vec::new();
    for source in sources {
        let source = root.join(source);
        let object = build.join(object_name(source.to_string_lossy().as_ref()));
        let mut cmd = Command::new("clang");
        cmd.args([
            "--target=x86_64-pc-freebsd12-elf",
            "-fPIC",
            "-funwind-tables",
            "-c",
        ])
        .arg("-isysroot")
        .arg(toolchain)
        .arg("-isystem")
        .arg(toolchain.join("include"));
        for include in includes {
            cmd.arg("-I").arg(include);
        }
        if release {
            cmd.arg("-O2");
        }
        for flag in flags {
            cmd.arg(flag);
        }
        cmd.arg("-o").arg(&object).arg(&source);
        exec(&mut cmd, "clang")?;
        objects.push(object);
    }
    Ok(objects)
}

fn link_ps4(toolchain: &Path, objects: &[PathBuf], elf: &Path, libs: &[String]) -> Result<()> {
    let mut cmd = Command::new("ld.lld");
    cmd.args(objects)
        .arg("-o")
        .arg(elf)
        .args(["-m", "elf_x86_64", "-pie", "--script"])
        .arg(toolchain.join("link.x"))
        .arg("--eh-frame-hdr")
        .arg("-L")
        .arg(toolchain.join("lib"));
    for lib in effective_libs(libs, &["-lc", "-lkernel"]) {
        cmd.arg(lib);
    }
    cmd.arg(toolchain.join("lib/crt1.o"));
    exec(&mut cmd, "ld.lld")
}

fn write_param_sfo(root: &Path, project: &Project) -> Result<()> {
    let sce_sys = root.join("sce_sys");
    std::fs::create_dir_all(&sce_sys)
        .with_context(|| format!("cannot create {}", sce_sys.display()))?;

    let mut sfo = Sfo::new();
    sfo.set_int("APP_TYPE", 1);
    sfo.set_str("APP_VER", &project.app_ver);
    sfo.set_int("ATTRIBUTE", 0);
    sfo.set_str("CATEGORY", "gd");
    sfo.set_str("CONTENT_ID", &project.content_id);
    sfo.set_int("DOWNLOAD_DATA_SIZE", 0);
    sfo.set_int("SYSTEM_VER", 0);
    sfo.set_str("TITLE", &project.title);
    sfo.set_str("TITLE_ID", &project.title_id);
    sfo.set_str("VERSION", &project.version);

    let path = sce_sys.join("param.sfo");
    std::fs::write(&path, sfo.to_bytes())
        .with_context(|| format!("cannot write {}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(())
}

fn build_pkg(root: &Path, toolchain: &Path, project: &Project) -> Result<()> {
    if cfg!(target_os = "linux") && !has_libssl_11() {
        bail!(
            "PkgTool.Core needs libssl.so.1.1, which this system does not have.\n\
             install openssl-1.1 (AUR) or run `orbis build eboot` instead"
        );
    }

    let mut files = vec!["eboot.bin".to_string(), "sce_sys/param.sfo".to_string()];
    for candidate in ["sce_sys/icon0.png", "sce_sys/about/right.sprx"] {
        if root.join(candidate).is_file() {
            files.push(candidate.to_string());
        }
    }
    if let Ok(entries) = std::fs::read_dir(root.join("sce_module")) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if name.ends_with(".prx") {
                    files.push(format!("sce_module/{name}"));
                }
            }
        }
    }

    let gp4 = root.join("build/pkg.gp4");
    let mut cmd = Command::new(tool(toolchain, "create-gp4")?);
    cmd.current_dir(root)
        .arg("-out")
        .arg(&gp4)
        .arg(format!("--content-id={}", project.content_id))
        .arg("--files")
        .arg(files.join(" "));
    exec(&mut cmd, "create-gp4")?;

    let mut cmd = Command::new(tool(toolchain, "PkgTool.Core")?);
    cmd.current_dir(root)
        .env("DOTNET_SYSTEM_GLOBALIZATION_INVARIANT", "1")
        .arg("pkg_build")
        .arg("build/pkg.gp4")
        .arg("build");
    exec(&mut cmd, "PkgTool.Core")?;
    println!("built build/{}.pkg", project.content_id);
    Ok(())
}

fn has_libssl_11() -> bool {
    Command::new("ldconfig")
        .arg("-p")
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).contains("libssl.so.1.1"))
        .unwrap_or(true)
}

fn toolchain_root(project: &Project, name: &str) -> Result<PathBuf> {
    let home = config::orbis_home()?;
    let version = match project.toolchain.get(name) {
        Some(version) => version.clone(),
        None => GlobalConfig::load(&config::config_path()?)?
            .active
            .get(name)
            .cloned()
            .with_context(|| {
                format!("{name} is not active; run `orbis toolchain install {name}`")
            })?,
    };
    let dir = platform::toolchain_dir(&home, name, &version);
    if !dir.is_dir() {
        bail!("{name} {version} is not installed; run `orbis toolchain install {name}@{version}`");
    }
    Ok(dir)
}

fn tool(toolchain: &Path, name: &str) -> Result<PathBuf> {
    let path = toolchain
        .join("bin")
        .join(platform::Os::current().as_str())
        .join(name);
    if !path.is_file() {
        bail!("{} is missing; reinstall the toolchain", path.display());
    }
    Ok(path)
}

fn effective_libs(configured: &[String], defaults: &[&str]) -> Vec<String> {
    if configured.is_empty() {
        return defaults.iter().map(|lib| lib.to_string()).collect();
    }
    configured
        .iter()
        .map(|lib| {
            if lib.starts_with('-') {
                lib.clone()
            } else {
                format!("-l{lib}")
            }
        })
        .collect()
}

fn object_name(source: &str) -> String {
    let stem = Path::new(source)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("object");
    format!("{stem}.o")
}

fn exec(cmd: &mut Command, label: &str) -> Result<()> {
    let output = cmd
        .output()
        .with_context(|| format!("cannot run {label}"))?;
    if !output.status.success() {
        bail!(
            "{label} failed\n{}\n{}",
            String::from_utf8_lossy(&output.stdout).trim(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libs_get_a_dash_l_prefix() {
        assert_eq!(
            effective_libs(&["kernel".into()], &[]),
            vec!["-lkernel".to_string()]
        );
    }

    #[test]
    fn libs_with_a_dash_are_kept() {
        assert_eq!(
            effective_libs(&["-lc".into()], &[]),
            vec!["-lc".to_string()]
        );
    }

    #[test]
    fn empty_libs_use_defaults() {
        assert_eq!(effective_libs(&[], &["-lc"]), vec!["-lc".to_string()]);
    }

    #[test]
    fn object_name_uses_the_stem() {
        assert_eq!(object_name("source/main.c"), "main.o");
    }
}
