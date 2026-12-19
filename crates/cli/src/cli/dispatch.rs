use super::*;

/// Build inventory and invocation convention supplied by the embedding program.
/// The executable owns argument parsing. Knowledge-architect owns project
/// discovery and the order in which the checks apply.
pub struct Embedding<'a> {
    /// Libraries checked against copies in other worktrees.
    pub libraries: &'a [Library],
    /// Packages linked from the current workspace.
    pub packages: &'a [&'a str],
    /// Source directories the checker treats as its own.
    pub checker: &'a [&'a Path],
    /// Arguments before a klarch subcommand in this executable. Empty for
    /// standalone klarch and `&["klarch"]` for the generated maintenance crate.
    pub prefix: &'a [&'a str],
}

impl Embedding<'_> {
    /// Dispatch any parsed klarch command, including setup and MCP startup.
    ///
    /// # Errors
    /// A required project or compatible build is unavailable, or execution failed.
    pub fn dispatch(
        &self,
        command: Command,
        extensions: &mut [Box<dyn Extension>],
    ) -> Result<ExitCode, String> {
        match command {
            #[cfg(target_os = "linux")]
            Command::InternalCheck { digest } => {
                knowledge_architect_orchestration::investigations::Worksheet::check_local(
                    Path::new("."),
                    &digest,
                )?;
                return Ok(ExitCode::SUCCESS);
            }
            Command::Mutate { command } => {
                let root = mutation_root()?;
                refuse_a_foreign_build(&root, self.libraries, self.packages)?;
                return Ok(knowledge_architect_mutate::run(&root, &command));
            }
            Command::Mcp => {
                return workflow::embedded(
                    self.libraries,
                    self.packages,
                    self.checker,
                    extensions,
                    Some(self.prefix),
                )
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
            _ => (),
        }
        let found = locate_typed();
        let command = match command {
            Command::History(args) if history_without_manifest(&found) => {
                return history(args, self.libraries, self.packages);
            }
            other => other,
        };
        let manifest = found.map_err(|e| e.to_string())?;
        refuse_a_foreign_build(manifest.root(), self.libraries, self.packages)?;
        refuse_another_version(&manifest, self.checker)?;
        #[cfg(target_os = "linux")]
        match command {
            Command::InternalWorker { operation, runner } => {
                operation::internal(&manifest, self.prefix, operation, runner)?;
                return Ok(ExitCode::SUCCESS);
            }
            Command::Operation(request) => {
                let mut manifest = manifest;
                if request.selects_register() {
                    crate::extension::configure(&mut manifest, extensions);
                }
                let mut record = request
                    .observe()
                    .then(|| capture::Invocation::cli(manifest.root()))
                    .flatten();
                let result =
                    request.execute(&manifest, self.prefix, false, record.as_mut(), self.checker);
                return match result {
                    Ok(text) => {
                        capture::deliver(record, format!("{text}\n"), Ok(ExitCode::SUCCESS))
                    }
                    Err(reason) => capture::deliver(record, String::new(), Err(reason)),
                };
            }
            _ => (),
        }
        run(command, &manifest, self.checker, extensions)
    }
}
