//! Whether the project has adopted the handbook, and whether files of one machine stay out of its
//! commits. None of these findings carries a fix.
//!
//! A project from version 0.12.0 or earlier declares no handbook. It is asked to adopt one, and
//! for the worktree rule.

pub(crate) mod finding;

use std::path::Path;

use self::finding::AgentsFinding;
use super::Inputs;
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
    out.extend(private_paths(inputs.present.iter().map(|p| p.as_path())));
}

/// A finding for each of `paths` that belongs to one machine. Pass directories too, since one of
/// the rules names a directory.
///
/// `commits` asks this of every commit, whose files are otherwise judged at the newest alone. See
/// `design@check@files-of-one-machine-stay-out-of-commits`.
pub(crate) fn private_paths<'a>(paths: impl Iterator<Item = &'a Path>) -> Vec<Finding> {
    paths
        .filter(|path| {
            PRIVATE_RULES.iter().any(|rule| {
                path.components()
                    .map(|p| p.as_os_str().to_ascii_lowercase())
                    .eq(Path::new(rule.trim_matches('/')).iter())
            })
        })
        .map(|path| on_file(AgentsFinding::PrivatePath, path))
        .collect()
}

/// The finding that asks a project to adopt the handbook. None for a commit, which cannot be changed
/// to adopt it. See `design@check@handbook-must-match-its-sources-and-the-running-tool`.
pub(crate) fn adoption(manifest: &Manifest, compare_entry: bool) -> Option<Finding> {
    (compare_entry && !manifest.handbook())
        .then(|| on_file(AgentsFinding::NoHandbook, Path::new(MANIFEST_NAME)))
}

pub(crate) fn check(manifest: &Manifest, inputs: &Inputs) -> Vec<Finding> {
    let mut out = Vec::new();
    if !inputs.worktrees_ignored {
        out.push(on_file(
            AgentsFinding::WorktreesNotIgnored,
            Path::new(".gitignore"),
        ));
    }
    out.extend(adoption(manifest, inputs.compare_entry));
    if manifest.handbook() {
        check_private_paths(&mut out, inputs);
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

    fn run_with(
        manifest: &Manifest,
        present: &HashSet<PathBuf>,
        local_document_ignored: Option<bool>,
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
            compare_entry: false,
        };
        check(manifest, &inputs)
    }

    /// Even a project that serves no harness can have worktrees.
    #[test]
    fn the_pool_rule_is_independent_of_the_harness() {
        let project = manifest("[agents]\nharness = []");
        let found = run_with(&project, &HashSet::new(), None, false);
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
            let found = run_with(&m, &present, Some(true), true);
            assert!(
                kinds(&found).contains(&(private, AgentsFinding::PrivatePath)),
                "{found:?}"
            );
        }
    }
}
