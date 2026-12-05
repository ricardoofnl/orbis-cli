use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

/// The Swiss Army Knife for PS4 & PS5 homebrew development.
#[derive(Debug, Parser)]
#[command(name = "orbis", version, about, long_about = None)]
pub struct Cli {
    /// Show debug output
    #[arg(long, global = true, conflicts_with = "quiet")]
    pub verbose: bool,

    /// Suppress non-error output
    #[arg(long, global = true)]
    pub quiet: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check the local environment and report what is missing
    Doctor,
    /// Print shell environment variables for the active toolchains
    Env(EnvArgs),
    /// Install and switch between toolchains
    Toolchain(ToolchainArgs),
}

#[derive(Debug, Args)]
pub struct EnvArgs {
    /// Shell syntax to emit
    #[arg(long, value_enum, default_value_t = Shell::Bash)]
    pub shell: Shell,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    Powershell,
}

#[derive(Debug, Args)]
pub struct ToolchainArgs {
    /// Use a registry file instead of the built-in one
    #[arg(long, global = true, value_name = "PATH")]
    pub registry: Option<PathBuf>,

    #[command(subcommand)]
    pub command: ToolchainCommand,
}

#[derive(Debug, Subcommand)]
pub enum ToolchainCommand {
    /// List toolchains and their install state
    List,
    /// Install a toolchain, optionally pinned to a version
    Install(InstallArgs),
    /// Install the newest version of one or all active toolchains
    Update {
        /// Toolchain name; defaults to every active toolchain
        name: Option<String>,
    },
    /// Remove an installed toolchain
    Remove {
        /// <name> or <name>@<version>
        spec: String,
    },
    /// Set the active version of a toolchain
    Use {
        /// <name>@<version>
        spec: String,
    },
}

#[derive(Debug, Args)]
pub struct InstallArgs {
    /// Toolchain name, <name>@<version>, or `all`
    pub spec: String,

    /// Install from a local archive instead of downloading
    #[arg(long, value_name = "PATH")]
    pub from_file: Option<PathBuf>,
}
