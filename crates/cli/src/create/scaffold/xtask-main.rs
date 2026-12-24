// Stderr is written with `writeln!`, its error ignored: `eprintln!` panics, exit 101, on a stderr
// whose reader has closed, where a command that could not run exits 2.
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use knowledge_architect::cli;
use knowledge_architect_gates::{project_root, rust_project, Checker, GatesArgs};

// Ties this crate's build to its checkout.
const _: Option<&str> = option_env!("<PROJECT>_CHECKOUT");

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run every gate a branch must pass before it merges.
    Gates(GatesArgs),
    /// The knowledge-architect checker, at the version this crate pins.
    Klarch {
        #[command(subcommand)]
        command: cli::Command,
    },
    /// Apply one mutation you write and run a command against it, or put the file back after a run
    /// that was killed.
    Mutate {
        #[command(subcommand)]
        command: knowledge_architect_mutate::MutateCommand,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Gates(args) => {
            let cwd = std::env::current_dir().expect("a working directory");
            let Some(root) = project_root(&cwd, knowledge_architect::MANIFEST_NAME) else {
                let _ = writeln!(std::io::stderr(), "xtask: not inside the project");
                return ExitCode::from(2);
            };
            let checker = Checker {
                package: "xtask",
                prefix: &["klarch"],
            };
            // The branch that changes are compared with is `[project] base`. A manifest that cannot
            // be read gives `main`, so that the gates still run and `check` reports it.
            let manifest = cli::locate().ok();
            let base = manifest.as_ref().and_then(|m| m.base()).unwrap_or("main");
            knowledge_architect_gates::run(&root, &rust_project(checker, base), &args)
        }
        Command::Klarch { command } => {
            let own = Path::new(env!("CARGO_MANIFEST_DIR"));
            let libraries = [
                cli::this_library(),
                cli::Library {
                    crate_dir: own.to_path_buf(),
                    package: env!("CARGO_PKG_NAME"),
                },
            ];
            let packages = [env!("CARGO_PKG_NAME")];
            let outcome = cli::Embedding {
                libraries: &libraries,
                packages: &packages,
                checker: &[own],
            }
            .dispatch(command, &mut []);
            outcome.unwrap_or_else(|e| {
                let _ = writeln!(std::io::stderr(), "error: {e}");
                ExitCode::from(2)
            })
        }
        Command::Mutate { command } => {
            let cwd = std::env::current_dir().expect("a working directory");
            let Some(root) = project_root(&cwd, knowledge_architect::MANIFEST_NAME) else {
                let _ = writeln!(std::io::stderr(), "xtask: not inside the project");
                return ExitCode::from(2);
            };
            knowledge_architect_mutate::run(&root, &command)
        }
    }
}
