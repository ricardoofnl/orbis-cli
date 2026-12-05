use anyhow::Result;

use crate::cli::{EnvArgs, Shell};
use crate::config::{self, GlobalConfig};
use crate::platform;

pub fn run(args: EnvArgs) -> Result<()> {
    let home = config::orbis_home()?;
    let config = GlobalConfig::load(&config::config_path()?)?;

    if config.active.is_empty() {
        println!("# no active toolchains; run `orbis toolchain use <name>@<version>`");
        return Ok(());
    }

    for (name, version) in &config.active {
        let Some(var) = platform::env_var_for(name) else {
            continue;
        };
        let root = platform::toolchain_dir(&home, name, version);
        println!("{}", export(args.shell, var, &root.display().to_string()));

        if name == "openorbis" {
            let bin = platform::openorbis_bin(&root);
            println!("{}", prepend_path(args.shell, &bin.display().to_string()));
        }
    }
    Ok(())
}

fn export(shell: Shell, name: &str, value: &str) -> String {
    match shell {
        Shell::Bash | Shell::Zsh => format!("export {name}=\"{value}\""),
        Shell::Fish => format!("set -gx {name} \"{value}\""),
        Shell::Powershell => format!("$env:{name} = \"{value}\""),
    }
}

fn prepend_path(shell: Shell, dir: &str) -> String {
    match shell {
        Shell::Bash | Shell::Zsh => format!("export PATH=\"{dir}:$PATH\""),
        Shell::Fish => format!("set -gx PATH \"{dir}\" $PATH"),
        Shell::Powershell => format!("$env:PATH = \"{dir};$env:PATH\""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bash_export_quotes_value() {
        assert_eq!(
            export(Shell::Bash, "OO_PS4_TOOLCHAIN", "/opt/ps4"),
            "export OO_PS4_TOOLCHAIN=\"/opt/ps4\""
        );
    }

    #[test]
    fn powershell_export_uses_env_prefix() {
        assert_eq!(
            export(Shell::Powershell, "PS5_PAYLOAD_SDK", "C:/sdk"),
            "$env:PS5_PAYLOAD_SDK = \"C:/sdk\""
        );
    }

    #[test]
    fn fish_prepends_path() {
        assert_eq!(
            prepend_path(Shell::Fish, "/opt/bin"),
            "set -gx PATH \"/opt/bin\" $PATH"
        );
    }
}
