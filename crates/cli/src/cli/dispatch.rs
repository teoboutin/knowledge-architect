//! What happens before a command runs: finding the project, and refusing a wrong build or version. See
//! `design@cli@the-commands-are-a-library-module`.
use super::project::{
    history_without_manifest, mutation_root, nearest, refuse_an_enclosing_project, work_tree_top,
    Reach,
};
use super::*;
use knowledge_architect_model::declared::Pin;

/// What the program that offers these commands knows about its own build. It parses its arguments and
/// leaves the rest to [`Embedding::dispatch`].
///
/// The fields are private, so that a later optional fact can come in a method of its own without
/// changing the programs that make one.
pub struct Embedding<'a> {
    libraries: &'a [Library],
    packages: &'a [&'a str],
    checker: &'a [&'a Path],
}

impl<'a> Embedding<'a> {
    /// `libraries` are compared with their copies in other worktrees, `packages` are those linked from
    /// the current workspace, and `checker` holds the source directories that the checker treats as its
    /// own.
    #[must_use]
    pub fn new(libraries: &'a [Library], packages: &'a [&'a str], checker: &'a [&'a Path]) -> Self {
        Self {
            libraries,
            packages,
            checker,
        }
    }

    /// Run any parsed klarch command, including those that need no project.
    ///
    /// # Errors
    ///
    /// The command could not run, and the program exits 2 with the message. Among the causes are no
    /// project at or above the working directory, a project that belongs to another Git work tree,
    /// a build from another checkout where the command judges the project or writes from what the
    /// build holds, a manifest that pins another version, and what the command itself refuses.
    pub fn dispatch(
        &self,
        command: Command,
        extensions: &mut [Box<dyn Extension>],
    ) -> Result<ExitCode, String> {
        // `design@cli@a-manifest-above-the-work-tree-is-another-repository-s` says why these commands run
        // without a project.
        let command = match command {
            Command::Mutate { command } => {
                return Ok(knowledge_architect_mutate::run(&mutation_root()?, &command));
            }
            Command::Init(args) => {
                return init(
                    args,
                    self.libraries,
                    self.packages,
                    self.checker,
                    extensions,
                )
            }
            other => other,
        };
        let found = nearest();
        let command = match command {
            Command::History(args) if history_without_manifest(&found) => {
                let top = work_tree_top("history")?;
                // Without a manifest there is no declared base, and nothing says which files are
                // generated, so a rewrite regenerates none and any conflict stops it.
                return knowledge_architect_history::run(&top, &args.verb.typed()?, None, None);
            }
            other => other,
        };
        let root = found.map_err(|e| e.to_string())?;
        // A new command gets `WorkTree`. That is wrong only for one that acts on the whole repository.
        let reach = match command {
            Command::Worktree(_) => Reach::Repository,
            _ => Reach::WorkTree,
        };
        refuse_an_enclosing_project(&root, reach)?;
        let own_build = refuse_a_foreign_build(&root, self.libraries, self.packages);
        let foreign = own_build.is_err();
        if speaks_for_the_build(&command) {
            own_build?;
        }
        let manifest = Manifest::load(&root)?;
        // `"self"` holds for no build of another checkout, and a command that reads may use one.
        let reads_with_another_checkout = foreign && manifest.pin() == Some(&Pin::OwnBuild);
        if !reads_with_another_checkout {
            refuse_another_version(&manifest, self.checker)?;
        }
        run(command, &manifest, self.checker, extensions)
    }
}

/// Whether the result of `command` depends on the rules, the texts or the templates of the build that
/// runs it: it judges the project, or writes into it. Such a command refuses a build from another
/// checkout, per `design@check@a-foreign-build-is-refused`.
fn speaks_for_the_build(command: &Command) -> bool {
    match command {
        Command::Check(_)
        | Command::Commits(_)
        | Command::Model
        | Command::Generate(_)
        | Command::Setup { .. }
        | Command::Migration { .. }
        | Command::NewComponent(_)
        | Command::Init(_) => true,
        // In a project, these two write the generated files of each commit again. A new verb that
        // does so has to be added here, and the compiler will not ask.
        Command::History(args) => matches!(
            args.verb,
            HistoryVerb::MoveCommits(_) | HistoryVerb::SquashScattered(_)
        ),
        Command::Show(_)
        | Command::Id(_)
        | Command::Issues(_)
        | Command::Anchors
        | Command::Partition { .. }
        | Command::Changelog(_)
        | Command::Transcript(_)
        | Command::Worktree(_)
        | Command::Mutate { .. } => false,
    }
}
