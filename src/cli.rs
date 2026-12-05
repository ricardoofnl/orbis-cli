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
    /// Create a new project from a template
    New(NewArgs),
    /// List available project templates
    Template(TemplateArgs),
    /// Build the project in the current directory
    Build(BuildArgs),
    /// Read and write param.sfo files
    Sfo(SfoArgs),
    /// Validate orbis.toml and project files
    Validate,
    /// Print shell completions
    Completions(CompletionsArgs),
    /// Update orbis to the latest release
    SelfUpdate,
    /// Send a file to a console over the local network
    Send(SendArgs),
    /// Manage extra toolchain registries
    Registry(RegistryArgs),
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

#[derive(Debug, Args)]
pub struct NewArgs {
    /// Project directory name
    pub name: String,

    /// Template to use; see `orbis template list`
    #[arg(short, long, value_name = "TEMPLATE")]
    pub template: String,

    /// Target platform, used for default title ids
    #[arg(long, value_enum)]
    pub platform: Option<Platform>,

    /// Human readable title
    #[arg(long)]
    pub title: Option<String>,

    /// Nine character title id, e.g. CUSA00000
    #[arg(long, value_name = "ID")]
    pub title_id: Option<String>,

    /// Author name written into generated files
    #[arg(long)]
    pub author: Option<String>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Platform {
    Ps4,
    Ps5,
}

#[derive(Debug, Args)]
pub struct TemplateArgs {
    #[command(subcommand)]
    pub command: TemplateCommand,
}

#[derive(Debug, Subcommand)]
pub enum TemplateCommand {
    /// List available templates
    List,
}

#[derive(Debug, Args)]
pub struct BuildArgs {
    /// elf, eboot, pkg, prx, or all
    pub target: Option<String>,

    /// Build with optimizations
    #[arg(long)]
    pub release: bool,
}

#[derive(Debug, Args)]
pub struct SfoArgs {
    #[command(subcommand)]
    pub command: SfoCommand,
}

#[derive(Debug, Subcommand)]
pub enum SfoCommand {
    /// Print every key in a param.sfo
    Dump { file: PathBuf },
    /// Create a minimal game param.sfo
    New {
        file: PathBuf,
        #[arg(long)]
        title: String,
        #[arg(long, value_name = "ID")]
        title_id: String,
        #[arg(long, value_name = "ID")]
        content_id: String,
    },
    /// Set one key in a param.sfo
    Edit {
        file: PathBuf,
        key: String,
        value: String,
        /// Store the value as a u32 instead of a string
        #[arg(long)]
        int: bool,
    },
}

#[derive(Debug, Args)]
pub struct CompletionsArgs {
    /// Shell to generate completions for
    #[arg(value_enum)]
    pub shell: clap_complete::Shell,
}

#[derive(Debug, Args)]
pub struct SendArgs {
    /// File to send, usually an ELF payload
    pub file: PathBuf,

    /// Console IP or hostname
    #[arg(long, value_name = "IP")]
    pub ip: String,

    /// 9021 for elfldr, 9090 for GoldHEN BinLoader
    #[arg(long, default_value_t = 9021)]
    pub port: u16,
}

#[derive(Debug, Args)]
pub struct RegistryArgs {
    #[command(subcommand)]
    pub command: RegistryCommand,
}

#[derive(Debug, Subcommand)]
pub enum RegistryCommand {
    /// List built-in and configured registries
    List,
    /// Add a registry from a local path or url
    Add { name: String, location: String },
    /// Remove a configured registry
    Remove { name: String },
}
