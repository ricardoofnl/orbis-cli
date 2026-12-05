use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub project: Project,
    #[serde(default)]
    pub build: Build,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub kind: ProjectKind,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub title_id: String,
    #[serde(default)]
    pub content_id: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub app_ver: String,
    #[serde(default)]
    pub author: String,
    /// pinned toolchain versions, overriding the global active version
    #[serde(default)]
    pub toolchain: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectKind {
    Ps4App,
    Ps5Payload,
    GoldhenPlugin,
    Cheat,
    Patch,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Build {
    #[serde(default)]
    pub sources: Vec<String>,
    #[serde(default)]
    pub includes: Vec<String>,
    #[serde(default)]
    pub libs: Vec<String>,
    #[serde(default)]
    pub flags: Vec<String>,
}

impl ProjectConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))
    }

    /// find `orbis.toml` in the current directory
    pub fn find() -> Result<(PathBuf, Self)> {
        let path = std::env::current_dir()
            .context("cannot determine current directory")?
            .join("orbis.toml");
        if !path.is_file() {
            bail!("no orbis.toml here; run this inside a project or create one with `orbis new`");
        }
        let config = Self::load(&path)?;
        Ok((path, config))
    }
}

impl Project {
    pub fn validate(&self) -> Result<()> {
        let needs_title_id = matches!(
            self.kind,
            ProjectKind::Ps4App | ProjectKind::Cheat | ProjectKind::Patch
        );
        if needs_title_id
            && (self.title_id.len() != 9
                || !self.title_id.chars().all(|c| c.is_ascii_alphanumeric()))
        {
            bail!(
                "title_id must be 9 alphanumeric characters, got {:?}",
                self.title_id
            );
        }
        if self.kind == ProjectKind::Ps4App {
            if self.content_id.len() != 36 {
                bail!(
                    "content_id must be 36 characters, got {} ({:?})",
                    self.content_id.len(),
                    self.content_id
                );
            }
            let bytes = self.content_id.as_bytes();
            if bytes[6] != b'-' || bytes[16] != b'_' || bytes[19] != b'-' {
                bail!("content_id must look like UP0000-CUSA00000_00-0000000000000000");
            }
            if self.content_id[7..16] != self.title_id {
                bail!(
                    "content_id must contain title_id {} at offset 7",
                    self.title_id
                );
            }
        }
        if !self.app_ver.is_empty() && !is_app_ver(&self.app_ver) {
            bail!("app_ver must look like 01.00, got {:?}", self.app_ver);
        }
        if !self.version.is_empty() && !is_version(&self.version) {
            bail!("version must look like 1.00, got {:?}", self.version);
        }
        Ok(())
    }
}

fn is_app_ver(value: &str) -> bool {
    value.len() == 5
        && value.as_bytes()[2] == b'.'
        && value
            .chars()
            .enumerate()
            .all(|(i, c)| i == 2 || c.is_ascii_digit())
}

fn is_version(value: &str) -> bool {
    let Some((major, minor)) = value.split_once('.') else {
        return false;
    };
    (1..=2).contains(&major.len())
        && major.chars().all(|c| c.is_ascii_digit())
        && minor.len() == 2
        && minor.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(kind: ProjectKind) -> Project {
        Project {
            name: "demo".into(),
            kind,
            title: "Demo".into(),
            title_id: "CUSA00000".into(),
            content_id: "UP0000-CUSA00000_00-0000000000000000".into(),
            version: "1.00".into(),
            app_ver: "01.00".into(),
            author: "me".into(),
            toolchain: BTreeMap::new(),
        }
    }

    #[test]
    fn valid_ps4_project_passes() {
        project(ProjectKind::Ps4App).validate().unwrap();
    }

    #[test]
    fn bad_title_id_is_rejected() {
        let mut p = project(ProjectKind::Ps4App);
        p.title_id = "CUSA1".into();
        assert!(p.validate().is_err());
    }

    #[test]
    fn content_id_must_match_title_id() {
        let mut p = project(ProjectKind::Ps4App);
        p.content_id = "UP0000-CUSA99999_00-0000000000000000".into();
        assert!(p.validate().is_err());
    }

    #[test]
    fn bad_version_is_rejected() {
        let mut p = project(ProjectKind::Ps5Payload);
        p.version = "1.0".into();
        assert!(p.validate().is_err());
    }

    #[test]
    fn ps5_project_skips_content_id() {
        let mut p = project(ProjectKind::Ps5Payload);
        p.content_id.clear();
        p.validate().unwrap();
    }
}
