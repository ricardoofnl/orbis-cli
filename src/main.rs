mod cli;
mod commands;
mod config;
mod download;
mod error;
mod platform;
mod project;
mod registry;
mod scaffold;
mod sfo;

use clap::Parser;
use cli::{Cli, Command};
use error::Result;

fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    init_tracing(cli.verbose, cli.quiet);

    match run(cli) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let quiet = cli.quiet;
    match cli.command {
        Command::Doctor => commands::doctor::run(),
        Command::Env(args) => commands::env::run(args),
        Command::Toolchain(args) => commands::toolchain::run(args, quiet),
        Command::New(args) => commands::new::run(args),
        Command::Template(args) => commands::template::run(args),
        Command::Build(args) => commands::build::run(args),
        Command::Sfo(args) => commands::sfo::run(args),
        Command::Validate => commands::validate::run(),
        Command::Completions(args) => commands::completions::run(args.shell),
        Command::SelfUpdate => commands::self_update::run(),
        Command::Send(args) => commands::send::run(args),
        Command::Registry(args) => commands::registry::run(args),
    }
}

fn init_tracing(verbose: bool, quiet: bool) {
    let level = if quiet {
        "error"
    } else if verbose {
        "debug"
    } else {
        "warn"
    };
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(level));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .without_time()
        .try_init();
}
