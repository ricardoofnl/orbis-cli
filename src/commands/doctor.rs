use anyhow::Result;

use crate::config::{self, GlobalConfig};
use crate::platform::{self, Os};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug)]
struct Check {
    name: String,
    detail: String,
    status: Status,
}

impl Check {
    fn new(name: impl Into<String>, detail: impl Into<String>, status: Status) -> Self {
        Self {
            name: name.into(),
            detail: detail.into(),
            status,
        }
    }
}

pub fn run() -> Result<()> {
    let mut checks = Vec::new();

    checks.push(Check::new(
        "platform",
        format!("{} {}", Os::current().as_str(), platform::arch()),
        Status::Ok,
    ));

    let home = config::orbis_home()?;
    let home_ok = std::fs::create_dir_all(&home).is_ok();
    checks.push(Check::new(
        "orbis home",
        home.display().to_string(),
        if home_ok { Status::Ok } else { Status::Fail },
    ));

    let config_path = config::config_path()?;
    let config = GlobalConfig::load(&config_path);
    match &config {
        Ok(_) => checks.push(Check::new(
            "config",
            config_path.display().to_string(),
            Status::Ok,
        )),
        Err(err) => checks.push(Check::new("config", format!("{err:#}"), Status::Fail)),
    }

    if let Ok(config) = &config {
        if config.active.is_empty() {
            checks.push(Check::new(
                "toolchains",
                "none active; run `orbis toolchain install openorbis`",
                Status::Warn,
            ));
        }
        for (name, version) in &config.active {
            let dir = platform::toolchain_dir(&home, name, version);
            let installed = dir.is_dir();
            checks.push(Check::new(
                format!("toolchain {name}"),
                if installed {
                    format!("{version} at {}", dir.display())
                } else {
                    format!(
                        "{version} not installed; run `orbis toolchain install {name}@{version}`"
                    )
                },
                if installed { Status::Ok } else { Status::Warn },
            ));
        }
    }

    for tool in ["clang", "ld.lld", "make", "git"] {
        match which::which(tool) {
            Ok(path) => checks.push(Check::new(tool, path.display().to_string(), Status::Ok)),
            Err(_) => checks.push(Check::new(
                tool,
                "not found in PATH; required to build homebrew",
                Status::Warn,
            )),
        }
    }

    print_report(&checks);

    let failed = checks.iter().filter(|c| c.status == Status::Fail).count();
    if failed > 0 {
        anyhow::bail!("{failed} check(s) failed");
    }
    Ok(())
}

fn print_report(checks: &[Check]) {
    let width = checks.iter().map(|c| c.name.len()).max().unwrap_or(0);
    println!();
    for check in checks {
        println!(
            "{:<width$}  {:<4}  {}",
            check.name,
            label(check.status),
            check.detail,
            width = width
        );
    }
    println!();
}

fn label(status: Status) -> &'static str {
    match status {
        Status::Ok => "ok",
        Status::Warn => "warn",
        Status::Fail => "fail",
    }
}
