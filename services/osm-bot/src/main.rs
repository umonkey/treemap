//! OpenStreetMap synchronisation bot.
//!
//! Pulls tree nodes from Overpass into the application, and pushes local tree
//! changes to OSM by consuming the application journal. It talks to the app
//! only through the authenticated public API and keeps its own disposable
//! SQLite state.

mod cli;
mod config;
mod database;
mod domain;
mod infra;
mod secrets;
mod services;

use anyhow::bail;
use cli::run_command;
use cli::status_command;
use cli::RunOptions;

const USAGE: &str = "\
Usage: osm-bot [command] [options]

Commands:
  run      -- run the sync loop (default)
  status   -- exit 0 when the last successful sync is recent

Options for run:
  --once        -- run a single cycle and exit
  --pull-only   -- skip the push phase
  --push-only   -- skip the pull phase
  --dry-run     -- log intended actions and skip OSM and app writes
";

enum Command {
    Run(RunOptions),
    Status,
    Help,
}

#[tokio::main]
async fn main() {
    env_logger::init();

    let args: Vec<String> = std::env::args().skip(1).collect();

    match parse(&args) {
        Ok(Command::Help) => println!("{USAGE}"),
        Ok(Command::Status) => match status_command().await {
            Ok(true) => {}
            Ok(false) => std::process::exit(1),
            Err(error) => {
                log::error!("Status check failed: {error:#}");
                std::process::exit(1);
            }
        },
        Ok(Command::Run(options)) => {
            if let Err(error) = run_command(options).await {
                log::error!("{error:#}");
                std::process::exit(1);
            }
        }
        Err(error) => {
            println!("{error}\n\n{USAGE}");
            std::process::exit(2);
        }
    }
}

fn parse(args: &[String]) -> anyhow::Result<Command> {
    let Some(first) = args.first() else {
        return Ok(Command::Run(RunOptions::default()));
    };

    if first == "status" {
        if args.len() > 1 {
            bail!("status takes no arguments");
        }

        return Ok(Command::Status);
    }

    let rest = if first == "run" {
        &args[1..]
    } else if first.starts_with("--") {
        args
    } else {
        bail!("Unknown command: {first}");
    };

    let mut options = RunOptions::default();

    for argument in rest {
        match argument.as_str() {
            "--once" => options.once = true,
            "--pull-only" => options.pull_only = true,
            "--push-only" => options.push_only = true,
            "--dry-run" => options.dry_run = true,
            "-h" | "--help" => return Ok(Command::Help),
            other => bail!("Unknown option: {other}"),
        }
    }

    Ok(Command::Run(options))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn run_options(command: Command) -> RunOptions {
        match command {
            Command::Run(options) => options,
            _ => panic!("Expected a run command."),
        }
    }

    #[test]
    fn defaults_to_run_without_flags() {
        let options = run_options(parse(&[]).expect("Parse failed."));

        assert!(!options.once);
        assert!(!options.pull_only);
        assert!(!options.push_only);
        assert!(!options.dry_run);
    }

    #[test]
    fn accepts_flags_with_and_without_the_run_command() {
        let options = run_options(parse(&args(&["run", "--once", "--dry-run"])).expect("Parse"));

        assert!(options.once);
        assert!(options.dry_run);

        let options = run_options(parse(&args(&["--pull-only"])).expect("Parse"));

        assert!(options.pull_only);
    }

    #[test]
    fn recognises_status_and_help() {
        assert!(matches!(
            parse(&args(&["status"])).expect("Parse failed."),
            Command::Status
        ));
        assert!(matches!(
            parse(&args(&["--help"])).expect("Parse failed."),
            Command::Help
        ));
    }

    #[test]
    fn rejects_unknown_input() {
        assert!(parse(&args(&["bogus"])).is_err());
        assert!(parse(&args(&["run", "--bogus"])).is_err());
        assert!(parse(&args(&["status", "extra"])).is_err());
    }
}
