use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Linux,
    Macos,
    Windows,
}

impl Os {
    pub fn current() -> Self {
        if cfg!(target_os = "windows") {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::Macos
        } else {
            Os::Linux
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Os::Linux => "linux",
            Os::Macos => "macos",
            Os::Windows => "windows",
        }
    }
}

pub fn arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else {
        "unknown"
    }
}

/// openorbis ships per-os binaries under `bin/<os>`
pub fn openorbis_bin(root: &Path) -> PathBuf {
    root.join("bin").join(Os::current().as_str())
}

/// where a toolchain version is unpacked: `~/.orbis/toolchains/<name>/<version>`
pub fn toolchain_dir(home: &Path, name: &str, version: &str) -> PathBuf {
    home.join("toolchains").join(name).join(version)
}

/// environment variable each toolchain expects
pub fn env_var_for(name: &str) -> Option<&'static str> {
    match name {
        "openorbis" => Some("OO_PS4_TOOLCHAIN"),
        "ps5-sdk" => Some("PS5_PAYLOAD_SDK"),
        "goldhen-sdk" => Some("GOLDHEN_SDK"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolchain_dir_is_nested_by_version() {
        let dir = toolchain_dir(Path::new("/home/u/.orbis"), "openorbis", "v0.5.4");
        assert_eq!(
            dir,
            PathBuf::from("/home/u/.orbis/toolchains/openorbis/v0.5.4")
        );
    }

    #[test]
    fn known_toolchains_have_env_vars() {
        assert_eq!(env_var_for("openorbis"), Some("OO_PS4_TOOLCHAIN"));
        assert_eq!(env_var_for("ps5-sdk"), Some("PS5_PAYLOAD_SDK"));
        assert_eq!(env_var_for("nope"), None);
    }
}
