use clap::{Args, Parser, Subcommand, ValueEnum};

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
