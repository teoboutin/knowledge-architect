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
    /// The hand mutation: apply one mutation you write and run a command against it, or restore
    /// a run that was killed.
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
            knowledge_architect_gates::run(&root, &rust_project(checker, "origin/main"), &args)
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
            // `init` creates the project the other commands locate, so it goes first, and
            // `history` also runs where no manifest of the repository is found.
            let outcome = match command {
                cli::Command::Mcp => cli::mcp(&libraries, &packages, &[own], &mut []),
                cli::Command::Init(args) => cli::init(args, &libraries, &packages, &[own], &mut []),
                command => match (command, cli::locate_typed()) {
                    (cli::Command::History(args), found)
                        if cli::history_without_manifest(&found) =>
                    {
                        cli::history(args, &libraries, &packages)
                    }
                    (command, found) => found.map_err(|e| e.to_string()).and_then(|manifest| {
                        cli::refuse_a_foreign_build(manifest.root(), &libraries, &packages)?;
                        cli::refuse_another_version(&manifest, &[own])?;
                        cli::run(command, &manifest, &[own], &mut [])
                    }),
                },
            };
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
