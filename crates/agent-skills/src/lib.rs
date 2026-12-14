//! The files `knowledge-architect` installs into a project's agent configuration: skills,
//! subagent definitions and the primer.
//!
//! Internal as a library: knowledge-architect's own crates use it, and it is not intended for use
//! outside knowledge-architect; its API may change in any release, with no entry in its changelog.
//! The text it installs is part of knowledge-architect's consumer interface, whose changes this
//! crate's changelog enters, per `design@knowledge-architect@this-repository-s-consumer-interface` and
//! `design@agent-skills@installed-text-is-the-crate-s-consumer-interface`.
//!
//! Each entry is the path the file is installed at, relative to the project root, and its text, which
//! [`render`] fills with a project's declared command.
//! The list is generated from this crate's content/ directory by its build script, each file
//! rendered with the snippets of snippets/ that its placeholder lines name.

// Read so that cargo rebuilds this crate when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A build outside this repository's
// cargo configuration, such as one from crates.io, sees it unset, and nothing changes.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// Every file the installer writes, as its install path and its text, in path order. A text holds LF
/// line endings, whatever those of the checkout it was built from.
pub static FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/files.rs"));

/// Every file of the snippets the setup skill inlines, as its file name and its text, in name
/// order: `klarch init --rust` writes every one of them but `ci.yml`, so a project gets what the
/// skill shows. A text holds LF line endings, as those of [`FILES`] do.
pub static SNIPPETS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/snippets.rs"));

/// What a project's declared command takes the place of in a shipped text.
pub const COMMAND_PLACEHOLDER: &str = "{{command}}";

/// The shipped text `template`, installed at `path`, with every [`COMMAND_PLACEHOLDER`] replaced by
/// the project's declared `command`. In a saved workflow, a `.js` file, every placeholder sits in a
/// single-quoted string literal or a `//` comment, so the command is written escaped for such a
/// literal: a backslash and a single quote, which bend or end the literal, and U+2028 and U+2029,
/// which end a `//` comment, each as its JavaScript escape; the script then holds the command as
/// declared, and a comment shows its escape. Elsewhere the command is written as it is. A line feed
/// and a carriage return, which neither a literal nor a comment holds, the manifest refuses, per
/// `design@check@declared-command`. The rule lives beside the text it serves, whose saved workflows
/// this crate's `node` test parses as rendered.
pub fn render(path: &str, template: &str, command: &str) -> String {
    template.replace(COMMAND_PLACEHOLDER, &command_for(path, command))
}

/// The text a placeholder takes in the installed file at `path`, as [`render`] says.
fn command_for(path: &str, command: &str) -> String {
    if !path.ends_with(".js") {
        return command.to_string();
    }
    let mut out = String::with_capacity(command.len());
    for c in command.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            _ => out.push(c),
        }
    }
    out
}

/// This crate's directory, compiled in, so a binary that links it can refuse a build made from
/// another checkout, per `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// This crate's package name, for the same refusal.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");

#[cfg(test)]
mod render;

#[cfg(test)]
mod workflow_parse;

#[cfg(test)]
mod tests {
    use super::FILES;

    /// The setup skill ships the maintenance crate's main that xtask's example compiles.
    #[test]
    fn the_setup_skill_ships_the_compiled_snippet() {
        let (_, setup) = FILES
            .iter()
            .find(|(path, _)| *path == ".claude/skills/knowledge-architect-setup/SKILL.md")
            .expect("the setup skill is shipped");
        // The build drops the snippet's own final line break and keeps the placeholder line's.
        let snippet = crate::render::lf(include_str!("../snippets/xtask-main.rs"));
        let snippet = snippet.trim_end_matches('\n');
        assert!(
            setup.contains(&format!("```rust\n{snippet}\n```\n")),
            "the setup skill does not hold snippets/xtask-main.rs as a fenced block"
        );
    }

    /// Every shipped skill and agent declares, as the `name` of its frontmatter, the name it is
    /// installed under: its directory's for a skill, its file's stem for an agent. The harness
    /// identifies a skill or an agent by that field, so one that differs is dispatched under
    /// neither name, and the check raises no finding of its own on an installed copy.
    #[test]
    fn every_shipped_skill_and_agent_names_itself_as_installed() {
        let mut seen = 0;
        for (path, text) in FILES {
            let installed = if let Some(rest) = path.strip_prefix(".claude/skills/") {
                match rest.strip_suffix("/SKILL.md") {
                    Some(name) => name,
                    None => continue,
                }
            } else if let Some(rest) = path.strip_prefix(".claude/agents/") {
                match rest.strip_suffix(".md") {
                    Some(name) => name,
                    None => continue,
                }
            } else {
                continue;
            };
            let mut lines = text.lines();
            assert_eq!(
                lines.next(),
                Some("---"),
                "{path} opens with no frontmatter"
            );
            let declared = lines
                .take_while(|l| *l != "---")
                .find_map(|l| l.strip_prefix("name:"))
                .map(str::trim);
            assert_eq!(declared, Some(installed), "the frontmatter name of {path}");
            seen += 1;
        }
        assert!(seen > 0, "no shipped skill or agent was read");
    }

    /// No shipped file holds a `%%` line: the build removes each comment line, and refuses one it
    /// would ship, per `design@agent-skills@shipped-text-line-comments`. The rules of the pass
    /// itself are held by the tests of `render`.
    #[test]
    fn no_shipped_file_holds_a_comment_line() {
        for (path, text) in FILES {
            assert!(
                !text.lines().any(|line| line.trim_start().starts_with("%%")),
                "{path} ships a `%%` line"
            );
        }
    }

    /// No shipped file holds an unfilled substitution placeholder. The text holds `{{` only as the
    /// install's `{{command}}` and as the `${{ ` that opens a GitHub Actions expression, which the
    /// setup skill writes with a space.
    #[test]
    fn no_shipped_file_holds_an_unfilled_placeholder() {
        for (path, text) in FILES {
            let rest = text.replace("{{command}}", "").replace("${{ ", "");
            assert!(!rest.contains("{{"), "{path} ships an unfilled placeholder");
        }
    }

    /// Each host ships every fragment its source names, rendered, once per placeholder: the
    /// fragment pass of the build, `render::render_fragments`, ran over it and its text was not
    /// lost to a later pass. The source of a shipped file is read back through its install path.
    #[test]
    fn every_host_ships_each_fragment_it_names() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut fragments = Vec::new();
        for entry in std::fs::read_dir(root.join("fragments")).expect("fragments/ is readable") {
            let path = entry.expect("fragments/ is readable").path();
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .expect("a UTF-8 name");
            let text = std::fs::read_to_string(&path).expect("a fragment is UTF-8");
            fragments.push((name.to_owned(), crate::render::lf(&text)));
        }
        let shared: Vec<(&str, &str)> = fragments
            .iter()
            .map(|(n, t)| (n.as_str(), t.as_str()))
            .collect();
        let mut hosts = 0;
        for (path, shipped) in FILES {
            let source = match path.strip_prefix(".claude/") {
                Some("knowledge-architect/PRIMER.md") => "PRIMER.md".to_owned(),
                Some(rest) => rest.replacen("knowledge-architect-", "", 1),
                None => panic!("{path} is installed outside .claude/"),
            };
            let text = std::fs::read_to_string(root.join("content").join(&source))
                .unwrap_or_else(|e| panic!("{path} maps to content/{source}, unreadable: {e}"));
            for line in text.lines() {
                if crate::render::fragment_placeholder(line).is_none() {
                    continue;
                }
                hosts += 1;
                let (block, _) = crate::render::render_fragments(
                    &format!("{line}\n"),
                    &shared,
                    std::path::Path::new(&source),
                );
                assert_ne!(
                    block.trim_end(),
                    line,
                    "{source}: `{}` is not rendered as a fragment placeholder",
                    line.trim()
                );
                let placed = text.lines().filter(|l| *l == line).count();
                assert_eq!(
                    shipped.matches(block.as_str()).count(),
                    placed,
                    "{path} does not ship `{}` once per placeholder",
                    line.trim()
                );
            }
        }
        assert!(hosts > 0, "no content file names a fragment");
    }

    /// The hosts of each fragment, by install path: every text whose act applies it whole, and no
    /// other, per `design@agent-skills@shared-text-fragment`. A host that loses its placeholder still
    /// ships and still passes the test above, so this list is what fails: change it with the hosts.
    const FRAGMENT_HOSTS: &[(&str, &[&str])] = &[
        (
            "default-code-shape.md",
            &[
                ".claude/agents/knowledge-architect-code-shape-reviewer.md",
                ".claude/skills/knowledge-architect-development/SKILL.md",
            ],
        ),
        (
            "module-split.md",
            &[
                ".claude/agents/knowledge-architect-code-shape-reviewer.md",
                ".claude/agents/knowledge-architect-code-split-scout.md",
                ".claude/skills/knowledge-architect-development/SKILL.md",
            ],
        ),
        (
            "split-reach.md",
            &[
                ".claude/agents/knowledge-architect-code-shape-reviewer.md",
                ".claude/skills/knowledge-architect-development/SKILL.md",
            ],
        ),
        (
            "when-to-split.md",
            &[
                ".claude/agents/knowledge-architect-code-split-scout.md",
                ".claude/skills/knowledge-architect-design/SKILL.md",
                ".claude/skills/knowledge-architect-development/SKILL.md",
            ],
        ),
        (
            "how-to-split.md",
            &[
                ".claude/skills/knowledge-architect-design/SKILL.md",
                ".claude/skills/knowledge-architect-development/SKILL.md",
            ],
        ),
        (
            "tripwire-admission.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-tripwire-auditor.md",
                ".claude/skills/knowledge-architect-bounded-work/SKILL.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
                ".claude/skills/knowledge-architect-issue-tracking/SKILL.md",
                ".claude/skills/knowledge-architect-plan-execution/SKILL.md",
                ".claude/skills/knowledge-architect-planning/SKILL.md",
            ],
        ),
        (
            "plan-terms.md",
            &[
                ".claude/skills/knowledge-architect-plan-execution/SKILL.md",
                ".claude/skills/knowledge-architect-planning/SKILL.md",
            ],
        ),
        (
            "plan-layout-rules.md",
            &[
                ".claude/skills/knowledge-architect-plan-execution/SKILL.md",
                ".claude/skills/knowledge-architect-planning/SKILL.md",
            ],
        ),
        (
            "plan-splits-and-heads.md",
            &[
                ".claude/skills/knowledge-architect-plan-execution/SKILL.md",
                ".claude/skills/knowledge-architect-planning/SKILL.md",
            ],
        ),
        (
            "tripwire-standard.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-tripwire-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
                ".claude/skills/knowledge-architect-issue-tracking/SKILL.md",
                ".claude/skills/knowledge-architect-plan-execution/SKILL.md",
            ],
        ),
        (
            "shallow-history.md",
            &[
                ".claude/agents/knowledge-architect-standing-state-reviewer.md",
                ".claude/agents/knowledge-architect-tripwire-auditor.md",
            ],
        ),
        (
            "tripwire-lifecycle.md",
            &[
                ".claude/agents/knowledge-architect-standing-state-reviewer.md",
                ".claude/agents/knowledge-architect-tripwire-auditor.md",
                ".claude/skills/knowledge-architect-issue-tracking/SKILL.md",
            ],
        ),
        (
            "function-and-contract.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
                ".claude/skills/knowledge-architect-design/SKILL.md",
                ".claude/skills/knowledge-architect-development/SKILL.md",
                ".claude/skills/knowledge-architect-planning/SKILL.md",
            ],
        ),
        (
            "head-entry-tests.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
                ".claude/skills/knowledge-architect-development/SKILL.md",
                ".claude/skills/knowledge-architect-planning/SKILL.md",
            ],
        ),
        (
            "new-member-routing.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-conformance-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
                ".claude/skills/knowledge-architect-development/SKILL.md",
                ".claude/skills/knowledge-architect-planning/SKILL.md",
            ],
        ),
        (
            "head-ground.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
                ".claude/skills/knowledge-architect-design/SKILL.md",
            ],
        ),
        (
            "reading-a-ground.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/knowledge-architect/PRIMER.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
                ".claude/skills/knowledge-architect-design/SKILL.md",
            ],
        ),
        (
            "attribution.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/agents/knowledge-architect-transcript-reviewer.md",
                ".claude/agents/knowledge-architect-tripwire-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
                ".claude/skills/knowledge-architect-goal-setting/SKILL.md",
                ".claude/skills/knowledge-architect-issue-tracking/SKILL.md",
                ".claude/skills/knowledge-architect-plan-execution/SKILL.md",
                ".claude/skills/knowledge-architect-planning/SKILL.md",
            ],
        ),
        (
            "head-shape.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
            ],
        ),
        (
            "decision-partition.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
                ".claude/skills/knowledge-architect-planning/SKILL.md",
            ],
        ),
        (
            "head-writing.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
            ],
        ),
        (
            "goal-standard.md",
            &[
                ".claude/agents/knowledge-architect-goal-reviewer.md",
                ".claude/skills/knowledge-architect-goal-setting/SKILL.md",
            ],
        ),
        (
            "subject-split.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
            ],
        ),
        (
            "losing-alternatives.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
            ],
        ),
        (
            "principle-standard.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
            ],
        ),
        (
            "owning-component.md",
            &[
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/agents/knowledge-architect-routing-reviewer.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
            ],
        ),
        (
            "three-homes.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
            ],
        ),
        (
            "reversal-check.md",
            &[
                ".claude/agents/knowledge-architect-decision-record-reviewer.md",
                ".claude/skills/knowledge-architect-decision-recording/SKILL.md",
            ],
        ),
        (
            "admission-need-test.md",
            &[
                ".claude/agents/knowledge-architect-agent-text-reviewer.md",
                ".claude/agents/knowledge-architect-workflow-auditor.md",
                ".claude/skills/knowledge-architect-agent-configuration/SKILL.md",
                ".claude/skills/knowledge-architect-retrospective-intake/SKILL.md",
            ],
        ),
        (
            "operating-conditions.md",
            &[
                ".claude/skills/knowledge-architect-design/SKILL.md",
                ".claude/skills/knowledge-architect-development/SKILL.md",
            ],
        ),
        (
            "expectation-sets.md",
            &[
                ".claude/agents/knowledge-architect-agent-text-reviewer.md",
                ".claude/skills/knowledge-architect-agent-configuration/SKILL.md",
                ".claude/skills/knowledge-architect-retrospective-intake/SKILL.md",
                ".claude/skills/knowledge-architect-retrospective/SKILL.md",
            ],
        ),
        (
            "admission-evidence.md",
            &[
                ".claude/agents/knowledge-architect-agent-text-reviewer.md",
                ".claude/skills/knowledge-architect-agent-configuration/SKILL.md",
                ".claude/skills/knowledge-architect-retrospective-intake/SKILL.md",
            ],
        ),
        (
            "admission-repair-shape.md",
            &[
                ".claude/agents/knowledge-architect-agent-text-reviewer.md",
                ".claude/skills/knowledge-architect-agent-configuration/SKILL.md",
                ".claude/skills/knowledge-architect-project-audit/SKILL.md",
                ".claude/skills/knowledge-architect-retrospective-intake/SKILL.md",
                ".claude/skills/knowledge-architect-retrospective/SKILL.md",
            ],
        ),
        (
            "admission-record-check.md",
            &[
                ".claude/agents/knowledge-architect-agent-text-reviewer.md",
                ".claude/agents/knowledge-architect-workflow-auditor.md",
                ".claude/skills/knowledge-architect-agent-configuration/SKILL.md",
                ".claude/skills/knowledge-architect-retrospective-intake/SKILL.md",
            ],
        ),
        (
            "retrospective-two-files.md",
            &[
                ".claude/skills/knowledge-architect-retrospective-intake/SKILL.md",
                ".claude/skills/knowledge-architect-retrospective/SKILL.md",
            ],
        ),
        (
            "retrospective-defect-kinds.md",
            &[
                ".claude/skills/knowledge-architect-retrospective-intake/SKILL.md",
                ".claude/skills/knowledge-architect-retrospective/SKILL.md",
            ],
        ),
        (
            "finding-outcomes.md",
            &[
                ".claude/agents/knowledge-architect-design-record-auditor.md",
                ".claude/agents/knowledge-architect-tripwire-auditor.md",
                ".claude/agents/knowledge-architect-workflow-auditor.md",
                ".claude/skills/knowledge-architect-project-audit/SKILL.md",
            ],
        ),
        (
            "skill-self-sufficient.md",
            &[
                ".claude/agents/knowledge-architect-routing-reviewer.md",
                ".claude/agents/knowledge-architect-workflow-auditor.md",
                ".claude/skills/knowledge-architect-agent-configuration/SKILL.md",
            ],
        ),
        (
            "trigger-test.md",
            &[
                ".claude/agents/knowledge-architect-standing-state-reviewer.md",
                ".claude/skills/knowledge-architect-issue-tracking/SKILL.md",
            ],
        ),
        (
            "record-search-steps.md",
            &[
                ".claude/skills/knowledge-architect-design/SKILL.md",
                ".claude/skills/knowledge-architect-plan-execution/SKILL.md",
                ".claude/skills/knowledge-architect-retrospective-intake/SKILL.md",
            ],
        ),
    ];

    /// Every fragment has its row in the list above: the tests below loop over the rows, so a
    /// fragment with none would gain or lose hosts with no test failing.
    #[test]
    fn every_fragment_has_a_row_of_hosts() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut on_disk: Vec<String> = std::fs::read_dir(root.join("fragments"))
            .expect("the fragments directory is readable")
            .map(|e| {
                e.expect("a fragment entry is readable")
                    .file_name()
                    .into_string()
                    .expect("a fragment's name is UTF-8")
            })
            .collect();
        on_disk.sort();
        let mut listed: Vec<String> = FRAGMENT_HOSTS
            .iter()
            .map(|(f, _)| (*f).to_string())
            .collect();
        listed.sort();
        assert_eq!(
            listed, on_disk,
            "the fragments of FRAGMENT_HOSTS and of fragments/"
        );
    }

    /// Each fragment's first line, a `%%` comment aside, ships in exactly its hosts.
    #[test]
    fn each_fragment_has_its_hosts() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for (fragment, expected) in FRAGMENT_HOSTS {
            let text = std::fs::read_to_string(root.join("fragments").join(fragment))
                .expect("the fragment is readable");
            let first = text
                .lines()
                .find(|l| !l.trim().is_empty() && !l.starts_with("%%"))
                .expect("a fragment holds a line");
            let mut found: Vec<&str> = FILES
                .iter()
                .filter(|(_, shipped)| shipped.lines().any(|l| l.trim() == first.trim()))
                .map(|(path, _)| *path)
                .collect();
            found.sort();
            assert_eq!(&found, expected, "the hosts of fragments/{fragment}");
        }
    }

    /// No line of a fragment's prose ships outside its hosts, and a host ships it as many times as the
    /// fragment holds it, so a paragraph a move left behind in a former home is found, whether or not
    /// that home hosts the fragment: the test above reads a fragment's first line only. A line is
    /// compared when it is long enough to be the fragment's own, more than 60 characters trimmed,
    /// holds no build placeholder, which ships rendered, and stands outside a fenced block, whose
    /// commands other texts show too.
    #[test]
    fn no_fragment_line_ships_outside_its_hosts() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for (fragment, hosts) in FRAGMENT_HOSTS {
            let text = std::fs::read_to_string(root.join("fragments").join(fragment))
                .expect("the fragment is readable");
            let mut fenced = false;
            for line in text.lines() {
                let line = line.trim();
                if line.starts_with("```") {
                    fenced = !fenced;
                    continue;
                }
                if fenced
                    || line.starts_with("%%")
                    || line.contains("{{")
                    || line.chars().count() <= 60
                {
                    continue;
                }
                let in_fragment = text.lines().filter(|l| l.trim() == line).count();
                for (path, shipped) in FILES {
                    let shipped_count = shipped.lines().filter(|l| l.trim() == line).count();
                    if hosts.contains(path) {
                        assert_eq!(
                            shipped_count, in_fragment,
                            "{path} ships a line of fragments/{fragment} another number of times than the fragment holds it: `{line}`"
                        );
                        continue;
                    }
                    assert_eq!(
                        shipped_count, 0,
                        "{path} ships a line of fragments/{fragment}, which it does not host: `{line}`"
                    );
                }
            }
        }
    }

    /// Each host of `head-entry-tests.md` ships `function-and-contract.md` before it, since entry
    /// test 1 reads a reversal "in the words defined above these tests".
    #[test]
    fn the_entry_tests_follow_their_definitions_in_every_host() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let first_line = |fragment: &str| {
            std::fs::read_to_string(root.join("fragments").join(fragment))
                .expect("the fragment is readable")
                .lines()
                .find(|l| !l.trim().is_empty() && !l.starts_with("%%"))
                .expect("a fragment holds a line")
                .trim()
                .to_string()
        };
        let definitions = first_line("function-and-contract.md");
        let tests = first_line("head-entry-tests.md");
        let (_, hosts) = FRAGMENT_HOSTS
            .iter()
            .find(|(f, _)| *f == "head-entry-tests.md")
            .expect("the entry tests have a row");
        for host in *hosts {
            let (_, shipped) = FILES
                .iter()
                .find(|(path, _)| path == host)
                .expect("the host ships");
            let at = |wanted: &str| shipped.lines().position(|l| l.trim() == wanted);
            match (at(&definitions), at(&tests)) {
                (Some(d), Some(t)) => {
                    assert!(
                        d < t,
                        "{host} ships the entry tests before their definitions"
                    )
                }
                _ => panic!("{host} ships the entry tests without their definitions"),
            }
        }
    }

    /// Each host of `tripwire-standard.md` ships `tripwire-admission.md` before it, since the
    /// standard's first sentence judges a cause by the conditions the admission fragment states.
    #[test]
    fn the_tripwire_standard_follows_its_admission_in_every_host() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let first_line = |fragment: &str| {
            std::fs::read_to_string(root.join("fragments").join(fragment))
                .expect("the fragment is readable")
                .lines()
                .find(|l| !l.trim().is_empty() && !l.starts_with("%%"))
                .expect("a fragment holds a line")
                .trim()
                .to_string()
        };
        let admission = first_line("tripwire-admission.md");
        let standard = first_line("tripwire-standard.md");
        let (_, hosts) = FRAGMENT_HOSTS
            .iter()
            .find(|(f, _)| *f == "tripwire-standard.md")
            .expect("the standard has a row");
        for host in *hosts {
            let (_, shipped) = FILES
                .iter()
                .find(|(path, _)| path == host)
                .expect("the host ships");
            let at = |wanted: &str| shipped.lines().position(|l| l.trim() == wanted);
            match (at(&admission), at(&standard)) {
                (Some(a), Some(s)) => {
                    assert!(a < s, "{host} ships the standard before its admission")
                }
                _ => panic!("{host} ships the standard without its admission"),
            }
        }
    }

    /// No shipped file holds a snippet placeholder: a line that is not exactly one, such as an
    /// indented one, is left as it is by the build.
    #[test]
    fn no_shipped_file_holds_a_snippet_placeholder() {
        for (path, text) in FILES {
            assert!(
                !text.contains("{{snippet:"),
                "{path} ships a snippet placeholder"
            );
        }
    }
}
