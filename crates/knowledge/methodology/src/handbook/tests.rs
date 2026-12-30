use super::*;

fn mapped(map: &str) -> Orientation<'_> {
    Orientation {
        map,
        ..Orientation::default()
    }
}

fn bundle() -> Sources {
    Sources::from([
        (
            CONFIG.into(),
            r#"version = 2
[fragments]
why = "reason.md"
[[method]]
id = "plan"
description = "Prepare a change"
source = "plan.md"
[[role]]
id = "reader"
description = "Investigate the record"
source = "reader.md"
"#
            .into(),
        ),
        (PROJECT.into(), "Start here.".into()),
        (
            INTRO.into(),
            "Main only. Run {{command}}.\n\n{{goals}}\n\n{{discovery-rows}}\n\n{{map}}\n\n{{methods}}\n\n{{references}}\n".into(),
        ),
        ("plan.md".into(), "# Plan\n\n{{fragment:why}}".into()),
        ("reader.md".into(), "Inspect the sources.".into()),
        (
            "reason.md".into(),
            "%% ignored\nA reader needs the reasoning.".into(),
        ),
    ])
}

fn project() -> Sources {
    Sources::from([
        (
            CONFIG.into(),
            r#"version = 2
[fragments]
why = "reason.md"
[[reference]]
id = "units"
description = "Look up physical units"
source = "units.md"
[[method]]
id = "plan"
description = "Plan a measurement"
source = "measure.md"
[[addition]]
id = "units"
target = "roles/reader"
source = "more.md"
[[addition]]
id = "units-plan"
target = "methods/project/plan"
source = "more.md"
"#
            .into(),
        ),
        (PROJECT.into(), "".into()),
        (INTRO.into(), "%% Empty is fine".into()),
        ("units.md".into(), "# Measurements".into()),
        ("measure.md".into(), "Use the apparatus.".into()),
        ("more.md".into(), "%% local\n{{fragment:why}}".into()),
        (
            "reason.md".into(),
            "Check [units](handbook:references/project/units.md).".into(),
        ),
    ])
}

#[test]
fn comparison_examples_use_one_shell_argument_and_leave_fences_literal() {
    let mut shared = bundle();
    shared.insert(
        "plan.md".into(),
        "{{command}} run --base {{base}}\n~~~\n{{base}}\n~~~".into(),
    );
    for (base, expected) in [
        (None, "main"),
        (Some("upstream/trunk"), "upstream/trunk"),
        (Some("team's/$topic"), "'team'\\''s/$topic'"),
    ] {
        let pages = assemble(
            &shared,
            &project(),
            "cargo k",
            base,
            &Orientation::default(),
            &[],
        )
        .unwrap();
        let plan = &pages[&PathBuf::from(format!("{ROOT}/methods/plan.md"))];
        assert!(
            plan.contains(&format!("cargo k run --base {expected}\n")),
            "{plan}"
        );
        assert!(plan.contains("~~~\n{{base}}\n~~~"));
    }
}

#[test]
fn one_edition_from_independent_sources() {
    let mut shared = bundle();
    let mut local = project();
    let edition = assemble(
        &shared,
        &local,
        "cargo k",
        None,
        &mapped("sample  .\n"),
        &[],
    )
    .unwrap();
    let read = |path: &str| edition[&PathBuf::from(path)].as_str();
    assert_eq!(edition.len(), 6);
    let entry = read("AGENTS.md");
    for expected in [
        "Start here.",
        "cargo k",
        "- project/plan.md — ",
        "- plan.md — ",
        "Look up physical units",
    ] {
        assert!(entry.contains(expected), "{entry}");
    }
    assert!(read(&format!("{ROOT}/methods/plan.md")).contains("the reasoning"));
    let role = read(&format!("{ROOT}/roles/reader.md"));
    assert!(
        role.contains("Project addition") && role.contains("(../references/project/units.md)"),
        "{role}"
    );
    assert!(read(&format!("{ROOT}/methods/project/plan.md"))
        .contains("(../../references/project/units.md)"));
    assert!(!edition.values().any(|text| text.contains("%%")));
    shared.insert(
        "reason.md".into(),
        "%% changed\nA reader needs the reasoning.".into(),
    );
    local.insert(INTRO.into(), "".into());
    assert_eq!(
        assemble(
            &shared,
            &local,
            "cargo k",
            None,
            &mapped("sample  .\n"),
            &[]
        )
        .unwrap(),
        edition
    );
}

/// A shared text that lost the place of a list would publish an introduction without the map.
#[test]
fn a_list_without_its_place_stops_the_edition() {
    let mut shared = bundle();
    let text = shared.get_mut(INTRO).unwrap();
    *text = text.replace("{{map}}\n", "");
    let refused = assemble(&shared, &project(), "k", None, &mapped("sample  .\n"), &[]);
    assert!(refused.unwrap_err().contains("{{map}}"));
}

#[test]
fn the_words_of_a_project_are_no_place_for_a_list() {
    let edition = assemble(
        &bundle(),
        &project(),
        "k",
        None,
        &Orientation {
            map: "sample  .  — Fill {{references}}\n",
            goals: "- Fill {{methods}} in a page\n",
            discovery_rows: "| {{map}} |\n",
        },
        &[],
    )
    .unwrap();
    let entry = &edition[&PathBuf::from("AGENTS.md")];
    for written in [
        "sample  .  — Fill {{references}}\n",
        "- Fill {{methods}} in a page\n",
        "| {{map}} |\n",
    ] {
        assert!(entry.contains(written), "{entry}");
    }
}

#[test]
fn the_project_introduces_itself_before_shared_guidance() {
    let mut local = project();
    local.insert(INTRO.into(), "Local purpose".into());
    let edition = assemble(&bundle(), &local, "k", None, &mapped("sample  .\n"), &[]).unwrap();
    let entry = &edition[&PathBuf::from("AGENTS.md")];
    assert!(entry.starts_with("Local purpose\n\nStart here."), "{entry}");
}

#[test]
fn examples_survive_expansion() {
    let mut local = project();
    let example = "~~~\n%% literal\n{{fragment:missing}}\n[units](handbook:missing.md)\n~~~";
    local.insert("units.md".into(), example.into());
    let edition = assemble(&bundle(), &local, "k", None, &mapped("sample  .\n"), &[]).unwrap();
    assert_eq!(
        edition[&PathBuf::from(format!("{ROOT}/references/project/units.md"))].trim(),
        example
    );
}

#[test]
fn nested_references_keep_links_relative_to_each_published_page() {
    let mut shared = bundle();
    shared.get_mut(CONFIG).unwrap().push_str(
        r#"[[reference]]
id = "testing/oracles"
description = "Choose an oracle"
source = "oracle.md"
"#,
    );
    shared.insert(
        "oracle.md".into(),
        "See [plan](handbook:methods/plan.md).".into(),
    );
    let mut local = project();
    let config = local[CONFIG].replacen("id = \"units\"", "id = \"physics/si/units\"", 1);
    local.insert(CONFIG.into(), config);
    local.insert(
        "reason.md".into(),
        "See [units](handbook:references/project/physics/si/units.md).".into(),
    );
    local.insert(
        "units.md".into(),
        "See [oracle](handbook:references/testing/oracles.md).".into(),
    );
    let edition = assemble(
        &shared,
        &local,
        "cargo k",
        None,
        &Orientation::default(),
        &[],
    )
    .unwrap();
    let page = |path: &str| edition[&PathBuf::from(format!("{ROOT}/{path}.md"))].as_str();
    assert!(page("references/project/physics/si/units")
        .contains("(../../../../references/testing/oracles.md)"));
    assert!(page("references/testing/oracles").contains("(../../methods/plan.md)"));
    assert!(page("roles/reader").contains("(../references/project/physics/si/units.md)"));
    assert!(edition[&PathBuf::from("AGENTS.md")].contains("- project/physics/si/units.md — "));
    assert!(edition[&PathBuf::from(format!("{ROOT}/README.md"))]
        .contains("[project/physics/si/units](references/project/physics/si/units.md)"));

    for id in ["a//b", "/a", "a/", "a/../b", "project/local"] {
        let mut bad = shared.clone();
        bad.insert(CONFIG.into(), shared[CONFIG].replace("testing/oracles", id));
        assert!(
            assemble(
                &bad,
                &project(),
                "cargo k",
                None,
                &Orientation::default(),
                &[]
            )
            .is_err(),
            "{id}"
        );
    }
}

#[test]
fn invalid_inputs_never_yield_a_partial_edition() {
    for (path, bad, reason) in [
        ("units.md", "%% no content", "empty"),
        ("measure.md", "{{fragment:absent}}", "missing fragment"),
        ("reason.md", "{{fragment:why}}", "recursive"),
        ("more.md", "[missing](handbook:methods/absent.md)", "absent"),
        ("extra.md", "unused", "undeclared"),
    ] {
        let mut local = project();
        local.insert(path.into(), bad.into());
        let err = assemble(&bundle(), &local, "k", None, &mapped("sample  .\n"), &[]).unwrap_err();
        assert!(err.contains(reason), "{err}");
    }
    for (old, new) in [
        ("roles/reader", "roles/absent"),
        ("units-plan", "units"),
        ("units.md", "../units.md"),
    ] {
        let mut local = project();
        local.insert(CONFIG.into(), local[CONFIG].replace(old, new));
        assert!(assemble(&bundle(), &local, "k", None, &mapped("sample  .\n"), &[]).is_err());
    }
}

#[test]
fn only_explicit_procedures_cross_fragment_scopes() {
    let mut shared = bundle();
    shared
        .get_mut(CONFIG)
        .unwrap()
        .push_str("\n[replaceable]\nmerge = 'merge.md'\nstart = 'start.md'\n");
    shared.insert("merge.md".into(), "Local merge".into());
    shared.insert("start.md".into(), "Start here".into());
    shared.insert(
        "plan.md".into(),
        "{{fragment:start}}\n{{fragment:merge}}\n{{fragment:why}}".into(),
    );
    let mut local = project();
    let plan = PathBuf::from(format!("{ROOT}/methods/plan.md"));
    let render = |sources: &Sources| {
        assemble(&shared, sources, "k", None, &Orientation::default(), &[])
            .map(|pages| pages[&plan].clone())
    };
    assert!(render(&local).unwrap().contains("Local merge"));
    local
        .get_mut(CONFIG)
        .unwrap()
        .push_str("\n[replace]\nmerge = 'host.md'\n");
    local.insert(
        "host.md".into(),
        "%% local\nHost {{command}}\n{{fragment:why}}\n~~~\n{{fragment:example}}\n~~~".into(),
    );
    let text = render(&local).unwrap();
    assert!(
        text.contains("Start here\nHost k\nCheck [units](../references/project/units.md)."),
        "{text}"
    );
    assert!(text.contains("{{fragment:example}}") && text.contains("A reader needs"));
    assert!(!text.contains("Local merge") && !text.contains("%%"));
    for (source, why) in [
        ("%% empty", "empty guidance"),
        ("{{fragment:start}}", "missing fragment"),
    ] {
        local.insert("host.md".into(), source.into());
        assert!(render(&local).unwrap_err().contains(why));
    }
    local.insert("host.md".into(), "Hosted".into());
    local.get_mut(CONFIG).unwrap().push_str("why = 'host.md'\n");
    assert!(render(&local)
        .unwrap_err()
        .contains("why is not a replaceable"));
}

#[test]
fn a_published_role_carries_its_frame_and_leaves_the_project_context_to_agents_md() {
    let mut shared = defining_bundle();
    shared.insert(PROJECT.into(), "Guide\nEnd.".into());
    let mut local = project();
    local.insert(
        PROJECT.into(),
        "%% private comment\nObserve {{command}} [units](handbook:references/project/units.md)"
            .into(),
    );
    local.insert(INTRO.into(), "Prepare a worktree.".into());
    local.get_mut(CONFIG).unwrap().push_str(
        r#"
[[role]]
id = "observer"
description = "Inspect the measurements"
source = "observer.md"
"#,
    );
    local.insert(
        "observer.md".into(),
        "# Observer\n\nObserve the run.".into(),
    );
    let edition = assemble(
        &shared,
        &local,
        "cargo k",
        None,
        &Orientation {
            discovery_rows: "Local discovery\n",
            ..mapped("sample  .\n")
        },
        &[],
    )
    .unwrap();
    let context = [
        "Observe cargo k",
        "Local discovery",
        "sample  .",
        "Plan a measurement",
        "Main only.",
        "Prepare a worktree.",
    ];
    let entry = &edition[&PathBuf::from("AGENTS.md")];
    for expected in context {
        assert!(entry.contains(expected), "AGENTS.md is missing {expected}");
    }
    let path = format!("{ROOT}/roles/project/observer.md");
    assert_eq!(
        edition[&PathBuf::from(&path)],
        format!(
            "# Observer\n\nYou have an assignment.\nLinks in this role are relative to its file in that checkout,\n\
             `{path}`.\n\nObserve the run.\n\nLeave a report.\n"
        )
    );
    let reader = &edition[&PathBuf::from(format!("{ROOT}/roles/reader.md"))];
    assert!(reader.contains("You have an assignment."), "{reader}");
    for unexpected in context {
        assert!(
            !reader.contains(unexpected),
            "the role repeats {unexpected}"
        );
    }
}

fn defining_bundle() -> Sources {
    let mut shared = bundle();
    let config = shared.get_mut(CONFIG).unwrap();
    *config = config.replace(
        "id = \"reader\"\n",
        "id = \"reader\"\nagent = \"record-reader\"\n",
    );
    config.push_str("[frame]\nopening = \"open.md\"\nconditions = \"close.md\"\n");
    shared.insert(
        "open.md".into(),
        "%% private\nYou have an assignment.".into(),
    );
    shared.insert("close.md".into(), "Leave a report.".into());
    shared
}

/// The two formats quote differently, so the texts hold what could break either. Each file is read
/// back as its harness would read it.
#[test]
fn each_harness_receives_the_whole_role_with_links_from_the_root() {
    let mut local = project();
    local.get_mut(CONFIG).unwrap().push_str(
        r#"
[[role]]
id = "observer"
description = 'Use when "raw": a \ reading # differs'
source = "observer.md"
"#,
    );
    local.insert(
        "observer.md".into(),
        "# Observer\n\nTry '\"\"\"' and '\'\'\'' on C:\\data.".into(),
    );
    let mut marks = std::collections::BTreeSet::new();
    let all = [Harness::Claude, Harness::Codex];
    let edition = assemble(
        &defining_bundle(),
        &local,
        "k",
        None,
        &mapped("the map\n"),
        &all,
    )
    .unwrap();
    for (name, description, body) in [
        (
            "knowledge-architect-record-reader",
            "Investigate the record",
            format!("[units]({ROOT}/references/project/units.md)"),
        ),
        (
            "observer",
            r#"Use when "raw": a \ reading # differs"#,
            "Try '\"\"\"' and '\'\'\'' on C:\\data.".into(),
        ),
    ] {
        let markdown = &edition[&Harness::Claude.path(name)];
        let (header, prompt) = markdown
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n\n"))
            .unwrap();
        let (first, second) = header.split_once('\n').unwrap();
        assert_eq!(first, format!("name: {name}"));
        let quoted = second.strip_prefix("description: ").unwrap();
        assert_eq!(serde_json::from_str::<String>(quoted).unwrap(), description);

        let table: toml::Table = edition[&Harness::Codex.path(name)].parse().unwrap();
        assert_eq!(table["name"].as_str(), Some(name));
        assert_eq!(table["description"].as_str(), Some(description));
        // Each names its own file in the command that compares the fingerprints, and holds the one it
        // looks for.
        let (_, command) = prompt
            .split_once("git -C <that directory> grep -c ")
            .expect("the command");
        let (mark, rest) = command.split_once(" -- ").unwrap();
        assert_eq!(prompt.matches(mark).count(), 2, "{prompt}");
        assert!(marks.insert(mark.to_string()), "two roles share {mark}");
        let own = format!(".claude/agents/knowledge-architect/{name}.md\n");
        assert!(rest.starts_with(&own), "{rest}");
        let (claude, codex) = (Harness::Claude.path(name), Harness::Codex.path(name));
        let codex_prompt = prompt.replace(
            claude.to_str().unwrap(),
            &codex.display().to_string().replace('\\', "/"),
        );
        assert_eq!(
            table["developer_instructions"].as_str(),
            Some(codex_prompt.as_str())
        );

        let title = if name == "observer" {
            "# Observer\n\n"
        } else {
            ""
        };
        let opening =
            "You have an assignment.\nLinks in this role start at the root of that checkout.\n";
        assert!(prompt.starts_with(&format!("{title}{opening}")), "{prompt}");
        assert!(prompt.contains(&body), "{prompt}");
        assert!(prompt.ends_with("Leave a report.\n"), "{prompt}");
        assert!(!prompt.contains("the map"), "AGENTS.md carries the map");
    }
    let none = assemble(
        &defining_bundle(),
        &local,
        "k",
        None,
        &mapped("the map\n"),
        &[],
    )
    .unwrap();
    assert_eq!(edition.len(), none.len() + 4);
    assert!(none.iter().all(|(path, text)| edition[path] == *text));
}

/// An agent whose text is older than its checkout notices it by the fingerprint, so another text has to
/// have another one, and the same text the same one in every version. The expected values are published
/// with the algorithm.
#[test]
fn the_fingerprint_of_a_text_is_its_fnv_1a_hash() {
    let fingerprint = super::definition::fingerprint;
    assert_eq!(fingerprint(""), "cbf29ce484222325");
    assert_eq!(fingerprint("a"), "af63dc4c8601ec8c");
    assert_eq!(fingerprint("foobar"), "85944171f73967e8");
}

/// A project writes the links of a role for its page. The definition holds the same text and starts
/// from the root.
#[test]
fn a_definition_keeps_the_links_a_project_wrote_for_the_page() {
    let mut local = project();
    local.get_mut(CONFIG).unwrap().push_str(
        r#"
[[role]]
id = "observer"
description = "Run {{command}} with [the plan](handbook:methods/plan.md) for [goals](../../docs/goals.md)"
source = "observer.md"
"#,
    );
    local.insert(
        "observer.md".into(),
        "See [goals](../../../../docs/goals.md#why), [reader](../reader.md),\n\
         [plan](handbook:methods/plan.md), [here](#end) and [web](https://example.org/a).\n\
         [all](../../../../) and [angle](<../../../../docs/goals.md> \"Why\") and [g].\n\n\
         [g]: ../../../../docs/goals.md\n\
         [t]:../reader.md 'Title'\n\n\
         [^1]: The survey covers it.\n\
         [^2]: survey.md\n\
         [note]: The survey covers it.\n\n\
         ```\n[goals](../../../../docs/goals.md)\n```"
            .into(),
    );
    let edition = assemble(
        &defining_bundle(),
        &local,
        "k",
        None,
        &Orientation::default(),
        &[Harness::Claude],
    )
    .unwrap();
    let definition = &edition[&Harness::Claude.path("observer")];
    for expected in [
        "[goals](docs/goals.md#why)".to_owned(),
        format!("[reader]({ROOT}/roles/reader.md)"),
        format!("[plan]({ROOT}/methods/plan.md)"),
        "[here](#end)".to_owned(),
        "[all](.)".to_owned(),
        "[angle](<docs/goals.md> \"Why\")".to_owned(),
        "[g]: docs/goals.md\n".to_owned(),
        format!("[t]:{ROOT}/roles/reader.md 'Title'\n"),
        "[^1]: The survey covers it.\n[^2]: survey.md\n[note]: The survey covers it.\n".to_owned(),
        "[web](https://example.org/a)".to_owned(),
        "```\n[goals](../../../../docs/goals.md)\n```".to_owned(),
        format!("Run k with [the plan]({ROOT}/methods/plan.md) for [goals](docs/goals.md)\""),
    ] {
        assert!(definition.contains(&expected), "{expected}\n{definition}");
    }
    let page = &edition[&PathBuf::from(format!("{ROOT}/roles/project/observer.md"))];
    assert!(page.contains("[goals](../../../../docs/goals.md#why)"));
}

/// Of two agents with one name Claude Code loads one and says nothing about the other.
#[test]
fn a_name_reaches_one_agent_only() {
    let role = |id: &str, agent: &str| {
        format!("\n[[role]]\nid = \"{id}\"\nagent = \"{agent}\"\ndescription = \"Read\"\nsource = \"more.md\"\n")
    };
    for (added, reason) in [
        (role("one", "same") + &role("two", "same"), "two roles"),
        (role("one", "knowledge-architect-record-reader"), "reserved"),
        (
            role("one", "fine").replace("[[role]]", "[[reference]]"),
            "only a role",
        ),
        (
            "\n[frame]\nopening = \"more.md\"\nconditions = \"more.md\"\n".into(),
            "only the bundle",
        ),
    ] {
        let mut local = project();
        local.get_mut(CONFIG).unwrap().push_str(&added);
        let error = assemble(
            &defining_bundle(),
            &local,
            "k",
            None,
            &Orientation::default(),
            &[Harness::Claude],
        )
        .unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
}
