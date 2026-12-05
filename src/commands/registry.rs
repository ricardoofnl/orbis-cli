use anyhow::{bail, Result};

use crate::cli::{RegistryArgs, RegistryCommand};
use crate::config::{self, GlobalConfig};
use crate::registry::Registry;

pub fn run(args: RegistryArgs) -> Result<()> {
    match args.command {
        RegistryCommand::List => list(),
        RegistryCommand::Add { name, location } => add(&name, &location),
        RegistryCommand::Remove { name } => remove(&name),
    }
}

fn list() -> Result<()> {
    let config = GlobalConfig::load(&config::config_path()?)?;
    println!("{:<12} LOCATION", "NAME");
    println!("{:<12} {}", "builtin", "embedded");
    for (name, location) in &config.registries {
        println!("{name:<12} {location}");
    }
    Ok(())
}

fn add(name: &str, location: &str) -> Result<()> {
    if name == "builtin" {
        bail!("builtin is reserved");
    }
    if !location.starts_with("http://") && !location.starts_with("https://") {
        if !std::path::Path::new(location).is_file() {
            bail!("{location} does not exist");
        }
    }
    // fail early on a broken manifest
    Registry::load_all(None, &[(name.to_string(), location.to_string())])?;

    let path = config::config_path()?;
    let mut config = GlobalConfig::load(&path)?;
    config
        .registries
        .insert(name.to_string(), location.to_string());
    config.save(&path)?;
    println!("added registry {name}");
    Ok(())
}

fn remove(name: &str) -> Result<()> {
    let path = config::config_path()?;
    let mut config = GlobalConfig::load(&path)?;
    if config.registries.remove(name).is_none() {
        bail!("no registry named {name}");
    }
    config.save(&path)?;
    println!("removed registry {name}");
    Ok(())
}
