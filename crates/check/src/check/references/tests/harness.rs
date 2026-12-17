use super::*;

/// The harness kinds' references, against walked documents and installed copies.
fn harness_checked(
    walked: Vec<(&str, &str)>,
    installed: Vec<(&str, &str)>,
) -> (Vec<String>, Counts) {
    let mut model = Model::from_documents(
        walked
            .into_iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    model.set_installed(
        installed
            .into_iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    let committed = HashMap::new();
    let present = HashSet::new();
    let directories = HashSet::new();
    let inputs = Inputs {
        committed: &committed,
        configs: &HashMap::new(),
        configs_not_text: &std::collections::HashSet::new(),
        generated_unreadable: &std::collections::HashSet::new(),
        present: &present,
        directories: &directories,
        outside: &[],
        ignored: &HashSet::new(),
        tracked_and_ignored: &[],
        refused: &[],
        links: &[],
        installed: &[],
        shipped: &[],
        unlisted_shipped: &[],
        worktrees_ignored: true,
        local_document_ignored: None,
        local_document_committed: false,
        compare_entry: true,
    };
    let (found, counts) = check_under(
        &model,
        &inputs,
        &Anchors::of(&manifest(), &[] as &[std::path::PathBuf]),
        &CitationFree::default(),
    );
    (found.iter().map(|f| f.to_string()).collect(), counts)
}

/// The claim: a harness kind's reference resolves to a skill, an agent or a section that
/// exists, and to nothing with the finding its repair needs: the missing skill named as the
/// skill, a section only under the skill that defines it. Mutation checked: resolving a
/// section by its slug across every skill passes a section of one skill cited through another.
#[test]
fn a_harness_reference_resolves_to_what_its_owner_defines() {
    let a = "# A\n\n## A part `##a-part`\n";
    let b = "# B\n\n## B part `##b-part`\n";
    let citing = "See `skill@a-skill`, `skill@a-skill@a-part`, `skill@b-skill@b-part`, `primer@goals-bind`.\n\
                      Not `skill@b-skill@a-part`, `skill@c-skill@a-part`, `skill@c-skill`, `primer@nothing`.\n";
    let (found, counts) = harness_checked(
        vec![
            (".claude/skills/a-skill/SKILL.md", a),
            (".claude/skills/b-skill/SKILL.md", b),
            ("notes/prose.md", citing),
        ],
        vec![(
            ".claude/knowledge-architect/PRIMER.md",
            "# P\n\n## Goals bind `##goals-bind`\n",
        )],
    );
    assert_eq!(counts.references, 8);
    assert_eq!(found.len(), 4, "{found:#?}");
    // Each finding is told by the text its variant renders from its bricks, the skill or the
    // primer and the section it names.
    assert!(
        found[0].contains("is referenced and the skill `b-skill` defines no section `a-part`"),
        "{found:#?}"
    );
    assert!(
        found[1].contains("no skill is named `c-skill`"),
        "{found:#?}"
    );
    assert!(
        found[2].contains("no skill is named `c-skill`"),
        "{found:#?}"
    );
    assert!(
        found[3].contains("is referenced and the primer defines no section `nothing`"),
        "{found:#?}"
    );
}

/// The claim: an installed copy defines entities and is walked for no reference, so a
/// dangling reference in one is reported by nothing. Mutation checked: judging the installed
/// copies with the walked documents reports the planted reference.
#[test]
fn an_installed_copy_is_read_for_definitions_and_not_for_references() {
    let copy = "# R\n\n## The axes `##review-axes`\n\nSee `design@a-project@nothing`.\n";
    let (found, _) = harness_checked(
        vec![(
            "notes/prose.md",
            "See `skill@knowledge-architect-review@review-axes`.\n",
        )],
        vec![(".claude/skills/knowledge-architect-review/SKILL.md", copy)],
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

/// The claim: a backticked span that is exactly an id the table defines is reported with its
/// reference as the repair, in a fenced block and in a Rust comment too: the name of a skill
/// or an agent, installed or the project's own, a skill's section slug and a register entry's
/// slug. A span naming nothing here is silent: a crate's name carrying the installer's prefix,
/// a removed agent's name. Where a skill and an agent share a name, the finding lists both and
/// chooses neither. Mutations checked: matching any span with the installer's prefix reports
/// the crate's name and the removed agent's; keeping the first candidate alone names the skill
/// for `twin-name-name`.
#[test]
fn a_bare_name_of_a_skill_or_an_agent_is_reported() {
    let (found, _) = harness_checked(
        vec![
            (
                ".claude/skills/a-skill/SKILL.md",
                "# A\n\n## A part `##a-part`\n",
            ),
            (
                ".claude/agents/an-agent.md",
                "---\nname: an-agent\n---\n# An agent\n",
            ),
            (".claude/skills/twin-name/SKILL.md", "# Twin\n"),
            (".claude/agents/twin-name.md", "---\nname: twin-name\n---\n# Twin\n"),
            (
                "parts/a-part/docs/design.md",
                "# D\n\n### A decision `##a-decision`\n",
            ),
            (
                "notes/prose.md",
                "Run `knowledge-architect-review`, then `a-skill` and `an-agent`.\n\
                     Then `knowledge-architect-gates`, `knowledge-architect-gone-reviewer`, `a-part`, \
                     `a-decision`.\n\
                     ```\n`twin-name`\n```\n",
            ),
            ("src/lib.rs", "//! Run `a-skill`.\n"),
        ],
        vec![(".claude/skills/knowledge-architect-review/SKILL.md", "# R\n")],
    );
    let mut found = found;
    found.sort();
    assert_eq!(
        found,
        vec![
            "notes/prose.md:1  `a-skill` is written in backticks without its kind, and names \
                 `skill@a-skill`\n    → write `skill@a-skill`",
            "notes/prose.md:1  `an-agent` is written in backticks without its kind, and names \
                 `agent@an-agent`\n    → write `agent@an-agent`",
            "notes/prose.md:1  `knowledge-architect-review` is written in backticks without its \
                 kind, and names `skill@knowledge-architect-review`\n    \
                 → write `skill@knowledge-architect-review`",
            "notes/prose.md:2  `a-decision` is written in backticks without its kind, and names \
                 `design@a-part@a-decision`\n    → write `design@a-part@a-decision`",
            "notes/prose.md:2  `a-part` is written in backticks without its kind, and names \
                 `skill@a-skill@a-part`\n    → write `skill@a-skill@a-part`",
            "notes/prose.md:4  `twin-name` is written in backticks without its kind, and 2 \
                 entries define it\n    → write the reference meant, one of `agent@twin-name`, \
                 `skill@twin-name`",
            "src/lib.rs:1  `a-skill` is written in backticks without its kind, and names \
                 `skill@a-skill`\n    → write `skill@a-skill`",
        ],
        "{found:#?}"
    );
}

/// The claim: a harness reference that resolves to nothing is reported at the line that
/// writes it. Mutation checked: in `judge_part`, the harness arm's `l.line` made `l.line + 1`.
#[test]
fn a_harness_finding_is_at_the_line_of_its_reference() {
    let (found, _) = checked(
        &manifest(),
        "# Notes\n\nSee `skill@no-such-skill`.\n",
        &tree(),
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].starts_with("notes/prose.md:3 "), "{found:#?}");
    assert!(found[0].contains("`skill@no-such-skill`"), "{found:#?}");
}
