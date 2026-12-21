//! Validate shared entry and private paths. For historical Claude installations
//! only the local file checks apply here. Historical references use the committed
//! definitions in the model. No finding in this family authorizes a repair.

pub(crate) mod finding;

use std::path::Path;

use self::finding::AgentsFinding;
use super::Inputs;
use crate::model::declared::LOCAL_AGENT_DOCUMENT;
use crate::model::listing::Outside;
use crate::model::{Found, Manifest, Model};
use crate::Finding;

fn on_file(kind: AgentsFinding, rel: &Path) -> Finding {
    Found::in_file(kind, rel).into()
}

fn check_entry(out: &mut Vec<Finding>, model: &Model, manifest: &Manifest, inputs: &Inputs) {
    use knowledge_architect_methodology::{introduction, Introduction, Project};
    let entry = Path::new("AGENTS.md");
    let current = manifest.handbook()
        || model
            .documents()
            .iter()
            .find(|doc| doc.rel == entry)
            .is_some_and(|doc| {
                !inputs.compare_entry
                    || introduction(manifest.command(), &doc.text) == Ok(Introduction::Current)
            });
    if !current {
        out.push(on_file(AgentsFinding::Introduction, entry));
    }
    let rules = inputs
        .outside
        .iter()
        .find(|(path, _)| path == Path::new(".gitignore"))
        .and_then(|(_, state)| state.text())
        .unwrap_or_default()
        .trim_start_matches('\u{feff}');
    if inputs.local_document_ignored == Some(false)
        || [
            "/.knowledge-architect/state/",
            "/.knowledge-architect/local.md",
            "/.knowledge-architect/worktrees/",
        ]
        .iter()
        .any(|rule| !rules.lines().any(|line| line == *rule))
    {
        out.push(on_file(
            AgentsFinding::PrivateRules,
            Path::new(".gitignore"),
        ));
    }
    for path in inputs.present {
        if [
            ".knowledge-architect/state",
            ".knowledge-architect/local.md",
            ".knowledge-architect/worktrees",
        ]
        .iter()
        .any(|private| {
            path.components()
                .map(|p| p.as_os_str().to_ascii_lowercase())
                .eq(Path::new(private).iter())
        }) {
            out.push(on_file(AgentsFinding::PrivatePath, path));
        }
    }
    let source = Path::new(".knowledge-architect/methodology.toml");
    if !manifest.handbook() && inputs.present.contains(source) {
        let result = match inputs.outside.iter().find(|(p, _)| p == source) {
            Some((_, Outside::Text(text))) => Project::parse(text).map(|_| ()),
            _ => Err("expected a readable UTF-8 methodology source".into()),
        };
        if let Err(reason) = result {
            out.push(on_file(AgentsFinding::Guidance(reason), source));
        }
    }
}

pub(crate) fn check(model: &Model, manifest: &Manifest, inputs: &Inputs) -> Vec<Finding> {
    let mut out = Vec::new();
    if !inputs.worktrees_ignored {
        out.push(on_file(
            AgentsFinding::WorktreesNotIgnored,
            Path::new(".gitignore"),
        ));
    }
    if manifest.shared_entry() {
        check_entry(&mut out, model, manifest, inputs);
        return out;
    }
    if !manifest.installed_suite() {
        return out;
    }
    // **The machine-local instruction file stays out of every commit.** The harness loads it
    // beside the root CLAUDE.md on one machine alone, so a commit that held it would deliver one
    // machine's facts to every clone. The rules asked are the `.gitignore` files, which a commit
    // holds: neither the clone's exclude file nor one developer's global file passes a project,
    // nor a rule that matches only on a disk that folds case, so the verdict is the same on every
    // clone of the same files. The file need not exist, since what is judged is that the next one
    // written is ignored, and a file the index holds is answered by the rules too: where they
    // cover it, a run over the working tree or the index stops at the phase-2 finding on a tracked
    // and ignored file. A commit holds no index, so a commit whose tree holds the file is a finding
    // of its own, whatever the rules say. The decisions are `design@check@local-file-ignored`,
    // `design@check@local-file-asked-of-gitignore-files` and
    // `design@check@local-file-committed-is-a-finding`.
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
        Manifest::parse_legacy(Path::new("/nowhere"), &text).expect("a declaration")
    }

    fn run_local(
        manifest: &Manifest,
        claude_md: &str,
        local_document_ignored: Option<bool>,
        local_document_committed: bool,
        worktrees_ignored: bool,
    ) -> Vec<Finding> {
        let model =
            Model::from_documents(vec![(PathBuf::from("CLAUDE.md"), claude_md.to_string())]);
        let empty_set = HashSet::new();
        let empty_map = HashMap::new();
        let inputs = Inputs {
            committed: &empty_map,
            configs: &empty_map,
            configs_not_text: &std::collections::HashSet::new(),
            generated_unreadable: &std::collections::HashSet::new(),
            present: &empty_set,
            directories: &empty_set,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
            worktrees_ignored,
            local_document_ignored,
            local_document_committed,
            compare_entry: true,
        };
        check(&model, manifest, &inputs)
    }

    /// Pool coverage applies even when no harness installs a file.
    /// Mutation caught by replacing the missing rule condition with `false`.
    #[test]
    fn the_pool_rule_is_independent_of_the_harness() {
        let project = manifest("[agents]\nharness = []");
        let found = run_local(&project, "", None, false, false);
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

    /// The file of each finding and its kind, in the findings' order.
    fn kinds(found: &[Finding]) -> Vec<(&str, AgentsFinding)> {
        found
            .iter()
            .map(|f| {
                let path = f.path().expect("a path").to_str().expect("UTF-8");
                (path, kind(f).clone())
            })
            .collect()
    }

    /// The texts of `kind` under the command `klarch`, over the working tree.
    fn texts(kind: &AgentsFinding) -> (String, String) {
        kind.texts(&RenderContext::default())
    }

    /// The claim: under the `claude` harness, a local instruction file the ignore rules do not
    /// cover is one finding on its path, naming the line in `.gitignore`; covered, or not asked,
    /// it is none. Mutation: the guard made `!= Some(true)` reports the case nobody asked.
    #[test]
    fn an_unignored_local_instruction_file_is_one_finding() {
        let m = manifest("");
        let found = run_local(&m, "# P\n", Some(false), false, true);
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
        assert!(run_local(&m, "# P\n", Some(true), false, true).is_empty());
        assert!(run_local(&m, "# P\n", None, false, true).is_empty());
    }

    /// The claim: a judged commit that holds the local instruction file is one finding on its
    /// path, naming the history edit, even where the ignore rules cover the file. Mutation: the
    /// guard `if inputs.local_document_committed` made `if false`; caught.
    #[test]
    fn a_commit_that_holds_the_local_instruction_file_is_one_finding() {
        let m = manifest("");
        let found = run_local(&m, "# P\n", Some(true), true, true);
        assert_eq!(
            kinds(&found),
            [("CLAUDE.local.md", AgentsFinding::LocalFileCommitted)],
            "{found:?}"
        );
        let (what, action) = texts(&AgentsFinding::LocalFileCommitted);
        assert!(what.starts_with("this commit holds"), "{what}");
        assert!(action.contains("history"), "{action}");
    }

    /// The claim: under `harness = []` nothing about the agent configuration is checked.
    #[test]
    fn no_harness_checks_nothing() {
        let m = manifest("\n[agents]\nharness = []\n");
        assert!(run_local(&m, "# P\n", Some(false), true, true).is_empty());
    }
}
