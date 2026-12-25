//! Whether the project has adopted the handbook, and whether files of one machine stay out of its
//! commits. None of these findings carries a fix.
//!
//! A project from version 0.12.0 or earlier declares no handbook. It is asked to adopt one, for the
//! worktree rule and, if it serves `claude`, about CLAUDE.local.md.

pub(crate) mod finding;

use std::path::Path;

use self::finding::AgentsFinding;
use super::Inputs;
use crate::model::declared::LOCAL_AGENT_DOCUMENT;
use crate::model::foundation::PRIVATE_RULES;
use crate::model::{Found, Manifest, MANIFEST_NAME};
use crate::Finding;

fn on_file(kind: AgentsFinding, rel: &Path) -> Finding {
    Found::in_file(kind, rel).into()
}

/// The checks on private paths for a project with a handbook.
///
/// `local_document_ignored` is also `Some(false)` when a rule is so broad that it hides the handbook.
fn check_private_paths(out: &mut Vec<Finding>, inputs: &Inputs) {
    let rules = inputs
        .outside
        .iter()
        .find(|(path, _)| path == Path::new(".gitignore"))
        .and_then(|(_, state)| state.text())
        .unwrap_or_default()
        .trim_start_matches('\u{feff}');
    if inputs.local_document_ignored == Some(false)
        || PRIVATE_RULES
            .iter()
            .any(|rule| !rules.lines().any(|line| line == *rule))
    {
        out.push(on_file(
            AgentsFinding::PrivateRules,
            Path::new(".gitignore"),
        ));
    }
    for path in inputs.present {
        if PRIVATE_RULES.iter().any(|rule| {
            path.components()
                .map(|p| p.as_os_str().to_ascii_lowercase())
                .eq(Path::new(rule.trim_matches('/')).iter())
        }) {
            out.push(on_file(AgentsFinding::PrivatePath, path));
        }
    }
}

pub(crate) fn check(manifest: &Manifest, inputs: &Inputs) -> Vec<Finding> {
    let mut out = Vec::new();
    if !inputs.worktrees_ignored {
        out.push(on_file(
            AgentsFinding::WorktreesNotIgnored,
            Path::new(".gitignore"),
        ));
    }
    // Checks placed below this return never run on a project with a handbook.
    if manifest.handbook() {
        check_private_paths(&mut out, inputs);
        return out;
    }
    // An old commit cannot be changed to adopt the handbook. Only ask for it in the working tree
    // and the index, per `design@check@shared-entry`.
    if inputs.compare_entry {
        out.push(on_file(AgentsFinding::NoHandbook, Path::new(MANIFEST_NAME)));
    }
    if !manifest.installed_suite() {
        return out;
    }
    // The harness loads CLAUDE.local.md on one machine, so a commit would give that machine's facts
    // to everyone. We ask about the ignore rules even when the file does not exist yet, per
    // `design@check@local-file-ignored`.
    //
    // If the rules cover a file that Git tracks anyway, a run over the working tree or the index
    // has already stopped in phase 2. A commit has no index, so ask separately whether its tree
    // holds the file.
    if inputs.local_document_committed {
        out.push(on_file(
            AgentsFinding::LocalFileCommitted,
            Path::new(LOCAL_AGENT_DOCUMENT),
        ));
    }
    if inputs.local_document_ignored == Some(false) {
        out.push(on_file(
            AgentsFinding::LocalFileNotIgnored,
            Path::new(LOCAL_AGENT_DOCUMENT),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::RenderContext;
    use std::collections::{HashMap, HashSet};
    use std::path::PathBuf;

    fn manifest(extra: &str) -> Manifest {
        let text = format!(
            "[project]\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n{extra}\n\
             [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n"
        );
        Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
    }

    fn run_local(
        manifest: &Manifest,
        local_document_ignored: Option<bool>,
        local_document_committed: bool,
        worktrees_ignored: bool,
    ) -> Vec<Finding> {
        run_with(
            manifest,
            &HashSet::new(),
            local_document_ignored,
            local_document_committed,
            worktrees_ignored,
        )
    }

    fn run_with(
        manifest: &Manifest,
        present: &HashSet<PathBuf>,
        local_document_ignored: Option<bool>,
        local_document_committed: bool,
        worktrees_ignored: bool,
    ) -> Vec<Finding> {
        let empty_set = HashSet::new();
        let empty_map = HashMap::new();
        let inputs = Inputs {
            committed: &empty_map,
            configs: &empty_map,
            configs_not_text: &std::collections::HashSet::new(),
            generated_unreadable: &std::collections::HashSet::new(),
            present,
            directories: &empty_set,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
            worktrees_ignored,
            local_document_ignored,
            local_document_committed,
            compare_entry: false,
        };
        check(manifest, &inputs)
    }

    /// Even a project that serves no harness can have worktrees.
    #[test]
    fn the_pool_rule_is_independent_of_the_harness() {
        let project = manifest("[agents]\nharness = []");
        let found = run_local(&project, None, false, false);
        assert_eq!(
            kinds(&found),
            [(".gitignore", AgentsFinding::WorktreesNotIgnored)]
        );
        assert!(texts(&AgentsFinding::WorktreesNotIgnored)
            .1
            .contains("/.knowledge-architect/worktrees/"));
    }

    fn kind(finding: &Finding) -> &AgentsFinding {
        match finding {
            Finding::Agents(found) => &found.kind,
            other => panic!("not a finding of `agents`: {other:?}"),
        }
    }

    fn kinds(found: &[Finding]) -> Vec<(&str, AgentsFinding)> {
        found
            .iter()
            .map(|f| {
                let path = f.path().expect("a path").to_str().expect("UTF-8");
                (path, kind(f).clone())
            })
            .collect()
    }

    fn texts(kind: &AgentsFinding) -> (String, String) {
        kind.texts(&RenderContext::default())
    }

    /// Where names ignore case, Git tracks `Local.md` despite the rule for `local.md`. A rule with a final
    /// slash covers a directory only, so a file or link named `worktrees` can be tracked too.
    #[test]
    fn a_private_path_in_the_tree_is_a_finding() {
        let m = manifest("handbook = 'v1'");
        for private in [
            ".knowledge-architect/Local.md",
            ".knowledge-architect/worktrees",
        ] {
            let present = HashSet::from([PathBuf::from(private)]);
            let found = run_with(&m, &present, Some(true), false, true);
            assert!(
                kinds(&found).contains(&(private, AgentsFinding::PrivatePath)),
                "{found:?}"
            );
        }
    }

    /// `None` means that nobody asked Git, and must not be reported as a missing rule.
    #[test]
    fn an_unignored_local_instruction_file_is_one_finding() {
        let m = manifest("");
        let found = run_local(&m, Some(false), false, true);
        assert_eq!(
            kinds(&found),
            [("CLAUDE.local.md", AgentsFinding::LocalFileNotIgnored)],
            "{found:?}"
        );
        let (_, action) = texts(&AgentsFinding::LocalFileNotIgnored);
        assert!(
            action.starts_with("add the line `CLAUDE.local.md` to the .gitignore"),
            "{action}"
        );
        assert!(run_local(&m, Some(true), false, true).is_empty());
        assert!(run_local(&m, None, false, true).is_empty());
    }

    /// The ignore rules cover the file here. They must not excuse a commit that already holds it.
    #[test]
    fn a_commit_that_holds_the_local_instruction_file_is_one_finding() {
        let m = manifest("");
        let found = run_local(&m, Some(true), true, true);
        assert_eq!(
            kinds(&found),
            [("CLAUDE.local.md", AgentsFinding::LocalFileCommitted)],
            "{found:?}"
        );
        let (what, action) = texts(&AgentsFinding::LocalFileCommitted);
        assert!(what.starts_with("this commit holds"), "{what}");
        assert!(action.contains("history"), "{action}");
    }

    /// Without the `claude` harness nothing loads CLAUDE.local.md, so nobody is asked about it.
    #[test]
    fn no_harness_checks_nothing() {
        let m = manifest("\n[agents]\nharness = []\n");
        assert!(run_local(&m, Some(false), true, true).is_empty());
    }
}
