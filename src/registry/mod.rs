use std::path::Path;

use anyhow::{bail, Context, Result};
use serde::Deserialize;

pub const DEFAULT_REGISTRY: &str = include_str!("../../registry/registry.toml");

#[derive(Debug, Deserialize)]
pub struct Registry {
    #[serde(default)]
    pub toolchain: Vec<Entry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Entry {
    pub name: String,
    pub version: String,
    /// release asset url, or git remote for `kind = "git"`
    pub url: String,
    #[serde(default)]
    pub kind: Kind,
    /// commit, tag, or branch to check out for `kind = "git"`
    #[serde(default)]
    pub rev: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub archive: Option<Archive>,
    /// directory prefix inside the archive to strip, e.g. `OpenOrbis/PS4Toolchain`
    #[serde(default)]
    pub strip_prefix: Option<String>,
    /// toolchains that must be installed and active first
    #[serde(default)]
    pub requires: Vec<String>,
    /// commands run inside the install dir after unpacking
    #[serde(default)]
    pub post_install: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Archive,
    Git,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Archive {
    #[serde(rename = "tar.gz")]
    TarGz,
    Zip,
}

impl Registry {
    pub fn load(path: Option<&Path>) -> Result<Self> {
        match path {
            Some(path) => {
                let text = std::fs::read_to_string(path)
                    .with_context(|| format!("cannot read registry {}", path.display()))?;
                toml::from_str(&text)
                    .with_context(|| format!("cannot parse registry {}", path.display()))
            }
            None => toml::from_str(DEFAULT_REGISTRY).context("built-in registry is invalid"),
        }
    }

    /// built-in (or `--registry`) entries first, then every configured registry
    pub fn load_all(path: Option<&Path>, extra: &[(String, String)]) -> Result<Self> {
        let mut registry = Self::load(path)?;
        for (name, location) in extra {
            let text = if location.starts_with("http://") || location.starts_with("https://") {
                crate::download::fetch_text(location)
                    .with_context(|| format!("cannot fetch registry {name}"))?
            } else {
                std::fs::read_to_string(location)
                    .with_context(|| format!("cannot read registry {name} at {location}"))?
            };
            let extra: Registry =
                toml::from_str(&text).with_context(|| format!("cannot parse registry {name}"))?;
            registry.toolchain.extend(extra.toolchain);
        }
        Ok(registry)
    }

    /// newest entry for a name; the manifest lists newest first
    pub fn latest(&self, name: &str) -> Option<&Entry> {
        self.toolchain.iter().find(|e| e.name == name)
    }

    pub fn resolve(&self, spec: &Spec) -> Result<&Entry> {
        match &spec.version {
            Some(version) => self
                .toolchain
                .iter()
                .find(|e| e.name == spec.name && &e.version == version)
                .with_context(|| format!("{} {} is not in the registry", spec.name, version)),
            None => self
                .latest(&spec.name)
                .with_context(|| format!("{} is not in the registry", spec.name)),
        }
    }

    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.toolchain.iter().map(|e| e.name.as_str()).collect();
        names.dedup();
        names
    }
}

#[derive(Debug, Clone)]
pub struct Spec {
    pub name: String,
    pub version: Option<String>,
}

impl Spec {
    pub fn parse(input: &str) -> Result<Self> {
        let (name, version) = match input.split_once('@') {
            Some((name, version)) => (name, Some(version.to_string())),
            None => (input, None),
        };
        if name.is_empty() {
            bail!("missing toolchain name; expected <name> or <name>@<version>");
        }
        Ok(Self {
            name: name.to_string(),
            version,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_registry_parses() {
        let registry = Registry::load(None).unwrap();
        assert!(registry.latest("openorbis").is_some());
        assert!(registry.latest("ps5-sdk").is_some());
        assert!(registry.latest("goldhen-sdk").is_some());
    }

    #[test]
    fn goldhen_is_a_git_entry() {
        let registry = Registry::load(None).unwrap();
        let entry = registry.latest("goldhen-sdk").unwrap();
        assert_eq!(entry.kind, Kind::Git);
        assert!(entry.rev.is_some());
        assert_eq!(entry.requires, ["openorbis"]);
    }

    #[test]
    fn extra_registries_are_appended() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("extra.toml");
        std::fs::write(
            &path,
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

        let registry =
            Registry::load_all(None, &[("extra".to_string(), path.display().to_string())]).unwrap();
        assert!(registry.latest("custom").is_some());
        assert!(registry.latest("openorbis").is_some());
    }

    #[test]
    fn spec_without_version() {
        let spec = Spec::parse("openorbis").unwrap();
        assert_eq!(spec.name, "openorbis");
        assert!(spec.version.is_none());
    }

    #[test]
    fn spec_with_version() {
        let spec = Spec::parse("openorbis@v0.5.4").unwrap();
        assert_eq!(spec.version.as_deref(), Some("v0.5.4"));
    }

    #[test]
    fn empty_name_is_rejected() {
        assert!(Spec::parse("@v1").is_err());
    }

    #[test]
    fn unknown_toolchain_errors() {
        let registry = Registry::load(None).unwrap();
        let err = registry.resolve(&Spec::parse("nope").unwrap()).unwrap_err();
        assert!(err.to_string().contains("not in the registry"));
    }
}
