use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{bail, Context, Result};

use crate::cli::{NewArgs, Platform};
use crate::config::{self, GlobalConfig};
use crate::platform;
use crate::scaffold;

pub fn run(args: NewArgs) -> Result<()> {
    let name = &args.name;
    if name.is_empty() || name.contains(['/', '\\']) || name == "." || name == ".." {
        bail!("invalid project name {name:?}");
    }

    let dest = std::env::current_dir()
        .context("cannot determine current directory")?
        .join(name);
    let platform = args
        .platform
        .unwrap_or_else(|| default_platform(&args.template));
    let title_id = args
        .title_id
        .unwrap_or_else(|| default_title_id(platform).to_string());
    let content_id = format!("UP0000-{title_id}_00-0000000000000000");

    let mut vars = BTreeMap::new();
    vars.insert("project_name".to_string(), name.clone());
    vars.insert(
        "title".to_string(),
        args.title.unwrap_or_else(|| name.clone()),
    );
    vars.insert("title_id".to_string(), title_id);
    vars.insert("content_id".to_string(), content_id);
    vars.insert("version".to_string(), "01.00".to_string());
    vars.insert("app_ver".to_string(), "01.00".to_string());
    vars.insert(
        "author".to_string(),
        args.author
            .or_else(|| std::env::var("USER").ok())
            .unwrap_or_else(|| "unknown".to_string()),
    );
    vars.insert("year".to_string(), current_year());

    scaffold::scaffold(&args.template, &dest, &vars)?;

    if args.template == "goldhen-plugin" {
        vendor_sdk(&dest)?;
    }

    println!("created {name} from {}", args.template);
    println!("next: cd {name} && orbis build");
    Ok(())
}

fn default_platform(template: &str) -> Platform {
    if template.starts_with("ps5") {
        Platform::Ps5
    } else {
        Platform::Ps4
    }
}

fn default_title_id(platform: Platform) -> &'static str {
    match platform {
        Platform::Ps4 => "CUSA00000",
        Platform::Ps5 => "PPSA00000",
    }
}

fn vendor_sdk(dest: &Path) -> Result<()> {
    let home = config::orbis_home()?;
    let config = GlobalConfig::load(&config::config_path()?)?;
    let version = config
        .active
        .get("goldhen-sdk")
        .with_context(|| "goldhen-sdk is not active; run `orbis toolchain install goldhen-sdk`")?;
    let source = platform::toolchain_dir(&home, "goldhen-sdk", version);
    if !source.is_dir() {
        bail!("goldhen-sdk {version} is not installed; run `orbis toolchain install goldhen-sdk`");
    }

    let target = dest.join("vendor/goldhen-sdk");
    copy_dir(&source, &target)?;
    println!("vendored goldhen-sdk {version}");
    Ok(())
}

fn copy_dir(source: &Path, target: &Path) -> Result<()> {
    std::fs::create_dir_all(target)
        .with_context(|| format!("cannot create {}", target.display()))?;
    for entry in
        std::fs::read_dir(source).with_context(|| format!("cannot read {}", source.display()))?
    {
        let entry = entry?;
        let from = entry.path();
        let to = target.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            std::fs::copy(&from, &to).with_context(|| format!("cannot copy {}", from.display()))?;
        }
    }
    Ok(())
}

fn current_year() -> String {
    // shortcut: rough year from epoch seconds, swap for a date crate if exactness matters
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    (1970 + secs / 31_556_952).to_string()
}
