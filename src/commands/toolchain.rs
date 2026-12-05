use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

use crate::cli::{InstallArgs, ToolchainArgs, ToolchainCommand};
use crate::config::{self, GlobalConfig};
use crate::download;
use crate::platform;
use crate::registry::{Entry, Kind, Registry, Spec};

pub fn run(args: ToolchainArgs, quiet: bool) -> Result<()> {
    let config = GlobalConfig::load(&config::config_path()?)?;
    let extra: Vec<(String, String)> = config
        .registries
        .iter()
        .map(|(name, location)| (name.clone(), location.clone()))
        .collect();
    let registry = Registry::load_all(args.registry.as_deref(), &extra)?;
    match args.command {
        ToolchainCommand::List => list(&registry),
        ToolchainCommand::Install(args) => install(&registry, args, quiet),
        ToolchainCommand::Update { name } => update(&registry, name, quiet),
        ToolchainCommand::Remove { spec } => remove(&Spec::parse(&spec)?),
        ToolchainCommand::Use { spec } => use_version(&Spec::parse(&spec)?),
    }
}

fn list(registry: &Registry) -> Result<()> {
    let home = config::orbis_home()?;
    let config = GlobalConfig::load(&config::config_path()?)?;

    println!("{:<12} {:<10} STATUS", "NAME", "VERSION");
    for entry in &registry.toolchain {
        let installed = platform::toolchain_dir(&home, &entry.name, &entry.version).is_dir();
        let active = config
            .active
            .get(&entry.name)
            .is_some_and(|v| v == &entry.version);
        let status = if active {
            "active"
        } else if installed {
            "installed"
        } else {
            "available"
        };
        println!("{:<12} {:<10} {}", entry.name, entry.version, status);
    }
    Ok(())
}

fn install(registry: &Registry, args: InstallArgs, quiet: bool) -> Result<()> {
    let specs = if args.spec == "all" {
        if args.from_file.is_some() {
            bail!("--from-file cannot be combined with `all`");
        }
        registry
            .names()
            .into_iter()
            .map(|name| Spec {
                name: name.to_string(),
                version: None,
            })
            .collect()
    } else {
        vec![Spec::parse(&args.spec)?]
    };

    for spec in specs {
        install_one(registry, &spec, args.from_file.as_deref(), quiet)?;
    }
    Ok(())
}

fn install_one(
    registry: &Registry,
    spec: &Spec,
    from_file: Option<&Path>,
    quiet: bool,
) -> Result<()> {
    let entry = registry.resolve(spec)?;
    let home = config::orbis_home()?;
    let dir = platform::toolchain_dir(&home, &entry.name, &entry.version);

    if dir.is_dir() {
        println!("{} {} is already installed", entry.name, entry.version);
        activate_if_unset(&entry.name, &entry.version)?;
        return Ok(());
    }

    if from_file.is_some() && entry.kind == Kind::Git {
        bail!("--from-file only works with archive toolchains");
    }

    let parent = dir.parent().context("toolchain dir has no parent")?;
    std::fs::create_dir_all(parent)
        .with_context(|| format!("cannot create {}", parent.display()))?;

    let staging = tempfile::Builder::new()
        .prefix(".staging-")
        .tempdir_in(parent)
        .context("cannot create staging directory")?;

    match entry.kind {
        Kind::Archive => fetch_archive(entry, &home, from_file, staging.path(), quiet)?,
        Kind::Git => clone_git(entry, staging.path())?,
    }
    run_post_install(entry, staging.path())?;

    let staging = staging.keep();
    std::fs::rename(&staging, &dir)
        .with_context(|| format!("cannot move toolchain into {}", dir.display()))?;

    println!(
        "installed {} {} at {}",
        entry.name,
        entry.version,
        dir.display()
    );
    activate_if_unset(&entry.name, &entry.version)
}

fn fetch_archive(
    entry: &Entry,
    home: &Path,
    from_file: Option<&Path>,
    dest: &Path,
    quiet: bool,
) -> Result<()> {
    let archive = entry
        .archive
        .with_context(|| format!("{} {} has no archive type", entry.name, entry.version))?;
    let checksum = entry
        .sha256
        .as_deref()
        .with_context(|| format!("{} {} has no sha256", entry.name, entry.version))?;

    let file = match from_file {
        Some(path) => {
            download::extract::verify(path, checksum)?;
            path.to_path_buf()
        }
        None => {
            let name = entry
                .url
                .rsplit('/')
                .next()
                .context("registry url has no file name")?;
            let path = home.join("cache").join(name);
            if download::extract::verify(&path, checksum).is_err() {
                println!("downloading {} {}", entry.name, entry.version);
                download::fetch(&entry.url, &path, quiet)?;
                download::extract::verify(&path, checksum)?;
            }
            path
        }
    };

    download::extract::extract(archive, &file, dest, entry.strip_prefix.as_deref())
}

fn clone_git(entry: &Entry, dest: &Path) -> Result<()> {
    let git = which::which("git").context("git is required to install this toolchain")?;
    let rev = entry.rev.as_deref().unwrap_or("HEAD");

    git_run(&git, &["init", "-q"], Some(dest))?;
    git_run(&git, &["remote", "add", "origin", &entry.url], Some(dest))?;
    git_run(&git, &["fetch", "--depth", "1", "origin", rev], Some(dest))?;
    git_run(
        &git,
        &["checkout", "-q", "--detach", "FETCH_HEAD"],
        Some(dest),
    )?;

    let _ = std::fs::remove_dir_all(dest.join(".git"));
    Ok(())
}

fn git_run(git: &Path, args: &[&str], dir: Option<&Path>) -> Result<()> {
    let mut command = Command::new(git);
    command.args(args);
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    let output = command
        .output()
        .with_context(|| format!("cannot run git {}", args.join(" ")))?;
    if !output.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

fn run_post_install(entry: &Entry, dir: &Path) -> Result<()> {
    if entry.post_install.is_empty() {
        return Ok(());
    }
    let env = toolchain_env(&entry.requires)?;
    for command in &entry.post_install {
        let mut cmd = shell(command);
        cmd.current_dir(dir).envs(env.iter().map(|(k, v)| (k, v)));
        let status = cmd
            .status()
            .with_context(|| format!("cannot run `{command}`"))?;
        if !status.success() {
            bail!("`{command}` failed with {status}");
        }
    }
    Ok(())
}

fn shell(command: &str) -> Command {
    if cfg!(windows) {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", command]);
        cmd
    } else {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", command]);
        cmd
    }
}

fn toolchain_env(requires: &[String]) -> Result<Vec<(String, String)>> {
    if requires.is_empty() {
        return Ok(Vec::new());
    }
    let home = config::orbis_home()?;
    let config = GlobalConfig::load(&config::config_path()?)?;
    let mut env = Vec::new();
    for name in requires {
        let version = config.active.get(name).with_context(|| {
            format!("{name} must be installed and active before this toolchain")
        })?;
        let var = platform::env_var_for(name)
            .with_context(|| format!("no environment variable known for {name}"))?;
        let dir = platform::toolchain_dir(&home, name, version);
        if !dir.is_dir() {
            bail!("{name} {version} is not installed; run `orbis toolchain install {name}`");
        }
        env.push((var.to_string(), dir.display().to_string()));
    }
    Ok(env)
}

fn activate_if_unset(name: &str, version: &str) -> Result<()> {
    let path = config::config_path()?;
    let mut config = GlobalConfig::load(&path)?;
    if config.active.contains_key(name) {
        return Ok(());
    }
    config.active.insert(name.to_string(), version.to_string());
    config.save(&path)?;
    println!("activated {name} {version}");
    Ok(())
}

fn use_version(spec: &Spec) -> Result<()> {
    let version = spec
        .version
        .as_deref()
        .context("expected <name>@<version>, e.g. openorbis@v0.5.4")?;
    let home = config::orbis_home()?;
    let dir = platform::toolchain_dir(&home, &spec.name, version);
    if !dir.is_dir() {
        bail!(
            "{} {} is not installed; run `orbis toolchain install {}@{version}`",
            spec.name,
            version,
            spec.name
        );
    }

    let path = config::config_path()?;
    let mut config = GlobalConfig::load(&path)?;
    config.active.insert(spec.name.clone(), version.to_string());
    config.save(&path)?;
    println!("now using {} {version}", spec.name);
    Ok(())
}

fn update(registry: &Registry, name: Option<String>, quiet: bool) -> Result<()> {
    let config = GlobalConfig::load(&config::config_path()?)?;
    let names: Vec<String> = match name {
        Some(name) => vec![name],
        None if config.active.is_empty() => bail!("no active toolchains; pass a name"),
        None => config.active.keys().cloned().collect(),
    };

    for name in names {
        let Some(latest) = registry.latest(&name) else {
            bail!("{name} is not in the registry")
        };
        let home = config::orbis_home()?;
        let dir = platform::toolchain_dir(&home, &name, &latest.version);
        if dir.is_dir() {
            println!("{name} {} is already the latest", latest.version);
            continue;
        }
        install_one(
            registry,
            &Spec {
                name: name.clone(),
                version: Some(latest.version.clone()),
            },
            None,
            quiet,
        )?;
        use_version(&Spec {
            name,
            version: Some(latest.version.clone()),
        })?;
    }
    Ok(())
}

fn remove(spec: &Spec) -> Result<()> {
    let home = config::orbis_home()?;
    let root = home.join("toolchains").join(&spec.name);
    if !root.exists() {
        bail!("{} is not installed", spec.name);
    }

    let targets: Vec<PathBuf> = match &spec.version {
        Some(version) => vec![platform::toolchain_dir(&home, &spec.name, version)],
        None => std::fs::read_dir(&root)
            .with_context(|| format!("cannot read {}", root.display()))?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .collect(),
    };

    let path = config::config_path()?;
    let mut config = GlobalConfig::load(&path)?;
    let mut removed = 0;
    for dir in targets {
        if !dir.is_dir() {
            continue;
        }
        std::fs::remove_dir_all(&dir)
            .with_context(|| format!("cannot remove {}", dir.display()))?;
        removed += 1;
        if spec.version.is_some() {
            if config.active.get(&spec.name).map(String::as_str)
                == dir.file_name().and_then(|n| n.to_str())
            {
                config.active.remove(&spec.name);
            }
        } else {
            config.active.remove(&spec.name);
        }
    }

    if removed == 0 {
        bail!(
            "{} {} is not installed",
            spec.name,
            spec.version.as_deref().unwrap_or("")
        );
    }
    config.save(&path)?;
    println!("removed {removed} version(s) of {}", spec.name);
    Ok(())
}
