use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use include_dir::{include_dir, Dir};

static TEMPLATES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates");

pub struct TemplateInfo {
    pub name: &'static str,
    pub description: &'static str,
}

pub const TEMPLATE_INFO: &[TemplateInfo] = &[
    TemplateInfo {
        name: "ps4-homebrew-hello",
        description: "PS4 homebrew app with OpenOrbis, builds ELF, eboot, and pkg",
    },
    TemplateInfo {
        name: "ps5-payload-hello",
        description: "PS5 payload with ps5-payload-sdk, builds a raw ELF",
    },
    TemplateInfo {
        name: "goldhen-plugin",
        description: "GoldHEN plugin with the SDK vendored into the project",
    },
    TemplateInfo {
        name: "cheat",
        description: "GoldHEN cheat file in json and shn form",
    },
    TemplateInfo {
        name: "patch",
        description: "GoldHEN patch XML file",
    },
];

pub fn list() -> &'static [TemplateInfo] {
    TEMPLATE_INFO
}

pub fn find(name: &str) -> Result<&'static Dir<'static>> {
    TEMPLATES
        .get_dir(name)
        .with_context(|| format!("unknown template {name}; run `orbis template list`"))
}

pub fn scaffold(template: &str, dest: &Path, vars: &BTreeMap<String, String>) -> Result<()> {
    let dir = find(template)?;
    if dest.exists() {
        bail!("{} already exists", dest.display());
    }
    std::fs::create_dir_all(dest).with_context(|| format!("cannot create {}", dest.display()))?;
    write_dir(dir, dir.path(), dest, vars)
}

fn write_dir(
    dir: &Dir<'_>,
    base: &Path,
    dest: &Path,
    vars: &BTreeMap<String, String>,
) -> Result<()> {
    for sub in dir.dirs() {
        let rel = sub.path().strip_prefix(base).unwrap_or(sub.path());
        let rel = PathBuf::from(render(&rel.to_string_lossy(), vars));
        let out = dest.join(rel);
        std::fs::create_dir_all(&out)
            .with_context(|| format!("cannot create {}", out.display()))?;
        write_dir(sub, base, dest, vars)?;
    }
    for file in dir.files() {
        let rel = file.path().strip_prefix(base).unwrap_or(file.path());
        let rel = PathBuf::from(render(&rel.to_string_lossy(), vars));
        let out = dest.join(rel);
        let out = match out.extension().and_then(|e| e.to_str()) {
            Some("tpl") => out.with_extension(""),
            _ => out,
        };
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        match file.contents_utf8() {
            Some(text) => std::fs::write(&out, render(text, vars))
                .with_context(|| format!("cannot write {}", out.display()))?,
            None => std::fs::write(&out, file.contents())
                .with_context(|| format!("cannot write {}", out.display()))?,
        }
    }
    Ok(())
}

fn render(text: &str, vars: &BTreeMap<String, String>) -> String {
    let mut out = text.to_string();
    for (key, value) in vars {
        out = out.replace(&format!("{{{{{key}}}}}"), value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_template_exists() {
        for info in list() {
            assert!(find(info.name).is_ok(), "{} is missing", info.name);
        }
    }

    #[test]
    fn placeholders_are_replaced() {
        let mut vars = BTreeMap::new();
        vars.insert("project_name".to_string(), "demo".to_string());
        assert_eq!(
            render("name = \"{{project_name}}\"", &vars),
            "name = \"demo\""
        );
    }

    #[test]
    fn unknown_placeholders_stay() {
        let vars = BTreeMap::new();
        assert_eq!(render("{{nope}}", &vars), "{{nope}}");
    }
}
