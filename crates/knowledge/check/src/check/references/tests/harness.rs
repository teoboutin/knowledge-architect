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

/// A section belongs to one skill. Looked up by its slug alone, `a-part` would pass when cited
/// through the wrong skill.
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

/// An installed copy is the tool's, so the project could not repair a citation in it. Its headings
/// can still be cited.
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

/// Only a name that exists here is reported, whatever its prefix. `knowledge-architect-gates` is a
/// crate, and `knowledge-architect-gone-reviewer` stands for an agent that was removed. Where a
/// skill and an agent share a name, the finding lists both and chooses neither.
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
                "parts/a-part/docs/design/decisions.md",
                "# D\n\n## A decision `subject:a-decision`\n",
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
        [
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
        ]
        .map(|f| format!(
            "{f}; if the sentence is about another entry that had this id and was removed, say so \
             in words and cite what replaced it, if anything did"
        )),
        "{found:#?}"
    );
}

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
