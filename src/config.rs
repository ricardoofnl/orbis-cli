use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// global state kept in `~/.orbis/config.toml`
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct GlobalConfig {
    /// active version per toolchain name, e.g. `openorbis = "v0.5.4"`
    #[serde(default)]
    pub active: BTreeMap<String, String>,

    /// extra registries, name -> local path or url
    #[serde(default)]
    pub registries: BTreeMap<String, String>,
}

impl GlobalConfig {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        let text = toml::to_string_pretty(self).context("cannot serialize config")?;
        std::fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))
    }
}

pub fn orbis_home() -> Result<PathBuf> {
    if let Ok(home) = std::env::var("ORBIS_HOME") {
        return Ok(PathBuf::from(home));
    }
    let home = dirs::home_dir().context("cannot determine home directory")?;
    Ok(home.join(".orbis"))
}

pub fn config_path() -> Result<PathBuf> {
    Ok(orbis_home()?.join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_active_versions() {
        let mut config = GlobalConfig::default();
        config.active.insert("openorbis".into(), "v0.5.4".into());
        config.active.insert("ps5-sdk".into(), "v0.50".into());

        let text = toml::to_string(&config).unwrap();
        let parsed: GlobalConfig = toml::from_str(&text).unwrap();

        assert_eq!(parsed.active["openorbis"], "v0.5.4");
        assert_eq!(parsed.active.len(), 2);
    }

    #[test]
    fn empty_file_is_valid() {
        let parsed: GlobalConfig = toml::from_str("").unwrap();
        assert!(parsed.active.is_empty());
    }
}
