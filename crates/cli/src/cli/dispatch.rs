use super::project::{
    history_without_manifest, mutation_root, nearest, refuse_an_enclosing_project, work_tree_top,
    Reach,
};
use super::*;

/// What the program that offers these commands knows about its own build. It parses its arguments,
/// adds its extensions, and leaves to [`Embedding::dispatch`] the search for the project and the
/// checks before a command runs.
pub struct Embedding<'a> {
    /// Libraries checked against copies in other worktrees.
    pub libraries: &'a [Library],
    /// Packages linked from the current workspace.
    pub packages: &'a [&'a str],
    /// Source directories the checker treats as its own.
    pub checker: &'a [&'a Path],
}

impl Embedding<'_> {
    /// Run any parsed klarch command, including those that need no project.
    ///
    /// # Errors
    ///
    /// The command could not run, and the program exits 2 with the message. Among the causes are no
    /// project at or above the working directory, a project that belongs to another Git work tree,
    /// a build from another checkout, a manifest that pins another version, and what the command
    /// itself refuses.
    pub fn dispatch(
        &self,
        command: Command,
        extensions: &mut [Box<dyn Extension>],
    ) -> Result<ExitCode, String> {
        // Which commands run without a project, and why, is
        // `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`.
        let command = match command {
            Command::Mutate { command } => {
                let root = mutation_root()?;
                self.refuse_a_foreign_build(&root)?;
                return Ok(knowledge_architect_mutate::run(&root, &command));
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
                self.refuse_a_foreign_build(&top)?;
                // Without a manifest there is no declared base, and nothing says which files are
                // generated, so a rewrite regenerates none and any conflict stops it.
                return knowledge_architect_history::run(&top, &args.verb.typed()?, None, None);
            }
            other => other,
        };
        let root = found.map_err(|e| e.to_string())?;
        let reach = match command {
            Command::Worktree(_) => Reach::Repository,
            _ => Reach::WorkTree,
        };
        refuse_an_enclosing_project(&root, reach)?;
        self.refuse_a_foreign_build(&root)?;
        let manifest = Manifest::load(&root)?;
        refuse_another_version(&manifest, self.checker)?;
        run(command, &manifest, self.checker, extensions)
    }

    fn refuse_a_foreign_build(&self, root: &Path) -> Result<(), String> {
        refuse_a_foreign_build(root, self.libraries, self.packages)
    }
}
