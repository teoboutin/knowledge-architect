//! The tests of the manifest's anchors: the components, the locations, the paths they declare
//! and the names they take.

use super::*;

/// The anchor a row of `[project] components` declares, written as `row` and spelling `path`.
fn component_row(row: &str, path: &str) -> Anchor {
    let path = PathBuf::from(path);
    Anchor {
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        path,
        declared: Declaration::ComponentRow {
            written: row.to_string(),
        },
    }
}

#[test]
fn the_component_at_the_root_exists_whether_or_not_anything_is_declared() {
    let m = declaring("");
    let components = m.components();
    assert_eq!(components.all().len(), 1);
    let root = &components.all()[0];
    assert!(root.is_root());
    // Named by the project, because it has no basename to be named by.
    assert_eq!(root.name, "a-project");
}

#[test]
fn a_dot_segment_is_dropped_from_every_declared_path() {
    // A dot-spelled `docs` and a plain one are one declaration: git lists neither a `.`
    // segment nor a trailing separator, and a row spelled with one matched nothing.
    let m = declaring_full(
        "\"./crates/./an-engine/\"",
        "[locations.papers]\npath = \"./docs/papers\"\nregisters = [\"issue\"]\n\n\
         [locations.here]\npath = \".\"\nregisters = [\"issue\"]\n\n",
        "[\"./build\"]",
        "[\"docs/./index.md\"]",
        "[\"./vendor/\"]",
        "[\"./notes/x.md\"]",
    );
    // `.` is the root, spelled the way the root component spells it, and the root is a
    // component already: the one complaint, and the location is no anchor.
    assert_eq!(
        kinds(&m),
        [ManifestFinding::AnchorAtRoot {
            anchor: location("here", "")
        }]
    );
    let components = m.components();
    assert_eq!(components.all()[1].path, PathBuf::from("crates/an-engine"));
    assert_eq!(components.all()[1].name, "an-engine");
    assert_eq!(m.locations()["papers"].path, PathBuf::from("docs/papers"));
    assert!(!m.locations().contains_key("here"));
    assert_eq!(m.walk().skip_dirs, vec![PathBuf::from("build")]);
    assert_eq!(m.walk().skip_files, vec![PathBuf::from("docs/index.md")]);
    assert_eq!(m.walk().exclude, vec![PathBuf::from("vendor")]);
}

#[test]
fn the_refused_anchor_is_the_deeper_one_whatever_the_declaration_order() {
    // `a` is declared first and sits inside `b`'s issue directory. Judged in declaration
    // order `a` would be accepted and `b` refused for holding `a`'s home; judged
    // shallowest first, `b` stands and `a` is the one refused.
    let m = declaring_full(
        "",
        "[locations.a]\npath = \"notes/open-issues/x\"\nregisters = [\"issue\"]\n\n\
         [locations.b]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    assert_eq!(
        kinds(&m),
        [ManifestFinding::AnchorInHome {
            inner: location("a", "notes/open-issues/x"),
            register: "issue".to_string(),
            home: PathBuf::from("notes/open-issues"),
            outer: "b".to_string(),
        }]
    );
    assert!(m.locations().contains_key("b"));
    assert!(!m.locations().contains_key("a"));
}

/// The claim: every kind name is refused as the name of a Component, a location or the
/// project, and a harness kind's name as a register's, per
/// `design@model@anchor-names-unique`. Mutation checked: deleting the anchor
/// refusal accepts the component `parts/design`.
#[test]
fn a_kind_name_is_refused_for_every_anchor_and_a_harness_kind_for_a_register() {
    let m = declaring_full(
        "\"parts/design\", \"parts/skill\"",
        "[registers.agent]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
         [registers.note]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
         [locations.primer]\npath = \"papers\"\nregisters = [\"issue\"]\n\n\
         [locations.note]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let kinds = kinds(&m);
    for anchor in [
        component_row("parts/design", "parts/design"),
        component_row("parts/skill", "parts/skill"),
        location("primer", "papers"),
        location("note", "notes"),
    ] {
        let name = anchor.name.clone();
        assert!(
            kinds.contains(&ManifestFinding::KindAnchorName { anchor }),
            "{name}: {kinds:#?}"
        );
    }
    assert!(
        kinds.contains(&ManifestFinding::HarnessKindRegister {
            name: "agent".to_string()
        }),
        "{kinds:#?}"
    );
    assert!(m.registers().by_name("agent").is_none());
    assert!(m.registers().by_name("note").is_some());
}

/// The same refusals under `harness = []`: the kind names are the tool's words, whatever the
/// harness. Mutation checked: refusing the harness kinds only under `claude` accepts them.
#[test]
fn a_kind_name_is_refused_under_no_harness_too() {
    let m = declaring_full(
        "\"parts/skill\"",
        "[agents]\nharness = []\n\n[registers.agent]\nscope = \"opt-in\"\nshape = \"file\"\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let kinds = kinds(&m);
    assert!(
        kinds.contains(&ManifestFinding::KindAnchorName {
            anchor: component_row("parts/skill", "parts/skill")
        }),
        "{kinds:#?}"
    );
    assert!(
        kinds.contains(&ManifestFinding::HarnessKindRegister {
            name: "agent".to_string()
        }),
        "{kinds:#?}"
    );
}

#[test]
fn a_location_named_register_is_refused_as_a_kind_name() {
    // The claim, per `design@model@anchor-names-unique`: `register` is a kind's
    // name, so an anchor of that name would be shadowed in a reference's head.
    let m = declaring_full(
        "",
        "[locations.register]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    assert_eq!(
        kinds(&m),
        [ManifestFinding::KindAnchorName {
            anchor: location("register", "notes")
        }]
    );
}

#[test]
fn a_location_carrying_two_registers_at_one_directory_keeps_the_first_named() {
    let m = declaring_full(
        "",
        "[registers.note]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"open-issues\"\n\n\
         [locations.papers]\npath = \"papers\"\nregisters = [\"issue\", \"note\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    assert_eq!(
        kinds(&m),
        [ManifestFinding::LocationRegistersShareDir {
            location: "papers".to_string(),
            register: "note".to_string(),
            other: "issue".to_string(),
            dir: "open-issues".to_string(),
        }]
    );
    assert_eq!(m.locations()["papers"].registers, vec!["issue".to_string()]);
}

// The refusal is `design@model@anchor-names-unique`.
#[test]
fn two_anchors_sharing_a_name_keep_the_first_declared() {
    let m = declaring("\"a/widget\", \"b/widget\"");
    assert_eq!(
        kinds(&m),
        [ManifestFinding::AnchorNameTaken {
            first: component_row("a/widget", "a/widget"),
            second: component_row("b/widget", "b/widget"),
        }]
    );
    let components = m.components();
    let paths: Vec<&Path> = components.all().iter().map(|c| c.path.as_path()).collect();
    assert_eq!(paths, vec![Path::new(""), Path::new("a/widget")]);
}

/// The claim: an empty segment of a declared path is dropped with no complaint, as a `.` segment
/// is, so `a//b` and `a/b` are one declaration, per
/// `design@model@declared-path-spelled-as-git-lists-it`.
/// Mutations checked, each caught: in `normalise_one`, `    *path = out;` made
/// `    if !path.to_string_lossy().contains("//") { *path = out; }`, which keeps the segment; and
/// made `    if path.to_string_lossy().contains("//") { return false; } *path = out;`, which
/// refuses the row with no complaint.
#[test]
fn an_empty_segment_of_a_declared_path_is_dropped_with_no_complaint() {
    let mut complaints = Vec::new();
    let mut path = PathBuf::from("a//b");
    assert!(normalise_one(
        "[walk] skip-dirs",
        &mut path,
        &mut complaints
    ));
    // Compared as text: `Path` equality compares components, which hold no empty segment, so
    // `Path::new("a//b") == Path::new("a/b")` holds whether or not the segment was dropped. The
    // text is spelled with `/`, since the path is built again with the system's separator.
    assert_eq!(crate::finding::slashed(&path), "a/b");
    assert!(complaints.is_empty(), "{complaints:?}");
}

#[test]
fn a_parent_segment_or_an_absolute_path_is_a_complaint_and_the_row_is_dropped() {
    // What such a row names depends on where the manifest sits, not on the tree, and
    // the nesting check would read `..` as one more segment of the path.
    let m = declaring_full(
        "\"crates/../crates/an-engine\", \"tools/a-tool\"",
        "[locations.up]\npath = \"docs/../docs\"\nregisters = [\"issue\"]\n\n",
        "[\"/build\"]",
        "[\"../x.md\"]",
        "[\"/vendor\"]",
        "[\"../y.md\"]",
    );
    // The `[ext] files` row belongs to an extension's table, which is the extension's to
    // normalise; the manifest keeps the table as written.
    let refused = |list: &str, path: &str, why| ManifestFinding::PathRefused {
        list: list.to_string(),
        path: PathBuf::from(path),
        why,
    };
    assert_eq!(
        kinds(&m),
        [
            refused(
                "[project] components",
                "crates/../crates/an-engine",
                PathRefusal::ParentSegment
            ),
            refused(
                "[locations.up] path",
                "docs/../docs",
                PathRefusal::ParentSegment
            ),
            refused(
                "[walk] skip-dirs",
                "/build",
                PathRefusal::NotProjectRelative
            ),
            refused("[walk] skip-files", "../x.md", PathRefusal::ParentSegment),
            refused("[walk] exclude", "/vendor", PathRefusal::NotProjectRelative),
        ]
    );
    let components = m.components();
    let names: Vec<&str> = components.all().iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["a-project", "a-tool"],
        "the refused row is gone"
    );
    assert!(m.locations().is_empty());
    assert!(m.walk().skip_dirs.is_empty());
}

#[test]
fn a_declared_component_is_named_by_the_basename_of_its_path() {
    let m = declaring("\"crates/an-engine\", \"tools/a-tool\"");
    let components = m.components();
    let names: Vec<&str> = components.all().iter().map(|c| c.name.as_str()).collect();
    // The root first, then declaration order.
    assert_eq!(names, vec!["a-project", "an-engine", "a-tool"]);
}

#[test]
fn a_document_belongs_to_the_deepest_component_that_holds_it() {
    // Nested on purpose: first-match would give the outer component the inner one's
    // documents, and every slug defined inside the inner one would then answer to the
    // wrong name.
    let m = declaring("\"crates\", \"crates/an-engine\"");
    let components = m.components();
    let owner = |p: &str| components.owning(Path::new(p)).name.clone();
    assert_eq!(owner("crates/an-engine/docs/design.md"), "an-engine");
    assert_eq!(owner("crates/other/docs/design.md"), "crates");
    // Under no declared component: the root's, which is the fallback rather than a case.
    assert_eq!(owner("docs/design.md"), "a-project");
    assert_eq!(owner("README.md"), "a-project");
}

#[test]
fn a_component_is_found_by_the_name_a_reference_spells() {
    let m = declaring("\"crates/an-engine\"");
    let components = m.components();
    assert_eq!(
        components.by_name("an-engine").map(|c| c.path.clone()),
        Some(PathBuf::from("crates/an-engine"))
    );
    assert!(components.by_name("a-project").is_some_and(|c| c.is_root()));
    assert!(
        components.by_name("crates").is_none(),
        "the path is not the name"
    );
}

#[test]
fn a_location_declares_its_path_and_the_registers_it_carries() {
    let m =
        with_registers("[locations.agent-config]\npath = \".claude\"\nregisters = [\"issue\"]\n");
    let l = m.locations().get("agent-config").expect("the location");
    assert_eq!(l.path, PathBuf::from(".claude"));
    assert_eq!(l.registers, vec!["issue"]);
}

/// The claim: an anchor name no reference can spell is repaired where the name comes from:
/// the project's name, a component's directory, a location's table; and a component row that
/// spells the root, `.` or an empty string, is deleted, since its name is empty and no rename
/// of it is possible, the row shown as the manifest writes it, `""` for the empty string.
/// Mutations checked, each caught: in the arm of `UnspellableAnchorName` of
/// `ManifestFinding::texts`, `anchor.is_component() && anchor.name.is_empty()` made `false`, so
/// the row `.` is told to rename its directory; the row shown by its normalised path, so it shows
/// as an empty span.
#[test]
fn an_anchor_name_no_reference_can_spell_is_repaired_where_it_is_declared() {
    let parse = |name: &str, components: &str, extra: &str| {
        Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"{name}\"\n\
                 components = [{components}]\n\n{extra}\
                 [walk]\nskip-dirs = []\nskip-files = []\n"
            ),
        )
        .expect("a declaration")
    };
    let spelled = |m: &Manifest| -> Vec<(String, String)> {
        m.complaints()
            .iter()
            .filter(|f| matches!(kind(f), ManifestFinding::UnspellableAnchorName { .. }))
            .map(texts)
            .collect()
    };
    for (row, shown) in [("\".\"", "."), ("\"./\"", "./"), ("\"\"", "\"\"")] {
        let found = spelled(&parse("a-project", row, ""));
        assert_eq!(
            found,
            [(
                format!(
                    "[project] components row `{shown}` spells the project's root, so it gives \
                     the anchor no name, which cannot be spelled in a reference"
                ),
                "delete the row; it spells the project's root, which is a component already"
                    .to_string()
            )],
            "{row}"
        );
    }
    let found = spelled(&parse("a-project", "\"crates/my engine\"", ""));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0].1,
        "rename the directory and its row, its last segment in letters, digits, `.`, `-` \
         and `_`"
    );
    let found = spelled(&parse(
        "a-project",
        "",
        "[locations.\"side notes\"]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
    ));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0].1,
        "rename the table, in letters, digits, `.`, `-` and `_`"
    );
    let found = spelled(&parse("a project", "", ""));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0].1,
        "rename the project in [project] name, in letters, digits, `.`, `-` and `_`"
    );
}

/// The claim: a complaint that names a location's table prints its key as TOML writes it, quoted
/// where the key is no bare key, so `"a b"` is not printed `[locations.a b]`, which TOML does not
/// read, nor `"a.b"` printed `[locations.a.b]`, a nested table; a bare key stays bare. Mutations
/// checked, each caught: in `toml_key`, `let bare = !key.is_empty()` made
/// `let bare = true || !key.is_empty()`; and `.all(|c| c.is_ascii_alphanumeric() || c == '-'`
/// made `.all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-'`.
#[test]
fn a_location_key_is_printed_as_toml_writes_it() {
    let m = declaring_full(
        "",
        "[locations.\"a b\"]\npath = \"one\"\nregisters = [\"nothing\"]\n\n\
         [locations.\"a.b\"]\npath = \"two\"\nregisters = [\"nothing\"]\n\n\
         [locations.plain]\npath = \"three\"\nregisters = [\"nothing\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    let carries: Vec<String> = m
        .complaints()
        .iter()
        .filter(|f| matches!(kind(f), ManifestFinding::LocationUnknownRegister { .. }))
        .map(|f| texts(f).0)
        .collect();
    assert_eq!(
        carries,
        [
            "[locations.\"a b\"] carries `nothing`, which is no register",
            "[locations.\"a.b\"] carries `nothing`, which is no register",
            "[locations.plain] carries `nothing`, which is no register",
        ]
    );
}

/// The claim: an empty anchor name is stated in words at each declaration site, with why that
/// site gives none, and only a components row is told that it spells the project's root: the
/// project's name `""` is empty, and a location's key `""`, shown as `[locations.""]`, is an empty
/// key: a claim of the text the kind renders from its anchor. Mutations checked, each caught: in
/// the arm of `UnspellableAnchorName` of `ManifestFinding::texts`, the empty name's
/// `let why = if anchor.is_root() {` made `let why = if false {`, and its
/// `} else if anchor.is_component() {` made `} else if true {`; and in `Anchor::declared_at`,
/// `Declaration::Location => keyed_table("locations", &self.name),` made
/// `Declaration::Location => format!("[locations.{}]", self.name),`.
#[test]
fn an_empty_anchor_name_is_stated_in_words_where_it_is_declared() {
    let spelled = |name: &str, extra: &str| -> Vec<String> {
        Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"{name}\"\n\
                 components = []\n\n{extra}[walk]\nskip-dirs = []\nskip-files = []\n"
            ),
        )
        .expect("a declaration")
        .complaints()
        .iter()
        .filter(|f| matches!(kind(f), ManifestFinding::UnspellableAnchorName { .. }))
        .map(|f| texts(f).0)
        .collect()
    };
    assert_eq!(
        spelled("", ""),
        ["[project] name is empty, so it gives the anchor no name, which cannot be spelled in a \
          reference"]
    );
    assert_eq!(
        spelled(
            "a-project",
            "[locations.\"\"]\npath = \"notes\"\nregisters = [\"issue\"]\n\n"
        ),
        [
            "[locations.\"\"] is an empty key, so it gives the anchor no name, which cannot be \
          spelled in a reference"
        ]
    );
}

/// The claim: every refused `[project] components` row is shown as the manifest writes it, a
/// row normalising changed included, `./issue` and `goal/`, and a row refused before the row
/// that spells the root leaves that row shown as written, since each row carries its own text.
/// Mutation checked: in `Anchor::declared_at`,
/// `format!("[project] components row `{shown}`")` made
/// `format!("[project] components row `{}`", slashed(&self.path))`; caught. The row
/// refused first, `../x`, is a regression guard of the shape: a list of written rows kept beside
/// the directories, filled for the refused rows too, showed `../x` for `.`, a state
/// `ComponentRow` leaves no list to reach.
#[test]
fn every_refused_components_row_is_shown_as_written() {
    let whats = |components: &str| -> Vec<String> {
        Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
                 components = [{components}]\n\n[walk]\nskip-dirs = []\nskip-files = []\n"
            ),
        )
        .expect("a declaration")
        .complaints()
        .iter()
        .map(|f| texts(f).0)
        .collect()
    };
    assert_eq!(
        whats("\"./issue\", \"goal/\""),
        [
            "[project] components row `./issue` gives the anchor the name `issue`, which is the \
             name of a kind",
            "[project] components row `goal/` gives the anchor the name `goal`, which is the name \
             of a kind",
        ]
    );
    assert_eq!(
        whats("\"../x\", \".\""),
        [
            "`../x` in [project] components spells a `..` segment",
            "[project] components row `.` spells the project's root, so it gives the anchor no \
             name, which cannot be spelled in a reference",
        ]
    );
}

/// The claim: an anchor refused for a reserved word, a kind's name or a name another anchor
/// already wears is renamed where its name is declared, the project's name, a Component's
/// directory and its row, or a location's table, and a shared name names the rename of each
/// of the two anchors.
#[test]
fn a_refused_anchor_name_is_renamed_where_it_is_declared() {
    let actions = |name: &str, components: &str, extra: &str| -> Vec<(String, String)> {
        Manifest::parse(
            Path::new("/nowhere"),
            &format!(
                "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"{name}\"\n\
                 components = [{components}]\n\n{extra}\
                 [walk]\nskip-dirs = []\nskip-files = []\n"
            ),
        )
        .expect("a declaration")
        .complaints()
        .iter()
        .map(texts)
        .collect()
    };
    let reserved = "this word is reserved by the tool";
    let kind = "a reference's first segment is read as a kind before an anchor, so an anchor \
                of this name could not be told apart from the kind";
    let cases = [
        (
            actions("elsewhere", "", ""),
            format!("rename the project in [project] name; {reserved}"),
        ),
        (
            actions("a-project", "\"parts/elsewhere\"", ""),
            format!(
                "rename the directory `parts/elsewhere` and its row in [project] components; \
                 {reserved}"
            ),
        ),
        (
            actions(
                "a-project",
                "",
                "[locations.elsewhere]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
            ),
            format!("rename the table [locations.elsewhere]; {reserved}"),
        ),
        (
            actions("design", "", ""),
            format!("rename the project in [project] name; {kind}"),
        ),
        (
            actions("a-project", "\"parts/design\"", ""),
            format!(
                "rename the directory `parts/design` and its row in [project] components; \
                 {kind}"
            ),
        ),
        (
            actions(
                "a-project",
                "",
                "[locations.design]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
            ),
            format!("rename the table [locations.design]; {kind}"),
        ),
        (
            actions("widget", "\"parts/widget\"", ""),
            "rename the project in [project] name or the directory `parts/widget` and its \
             row in [project] components; a reference names its anchor by that one word, so \
             two of them cannot share it"
                .to_string(),
        ),
        (
            actions(
                "a-project",
                "\"parts/widget\"",
                "[locations.widget]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
            ),
            "rename the table [locations.widget] or the directory `parts/widget` and its row \
             in [project] components; a reference names its anchor by that one word, so two \
             of them cannot share it"
                .to_string(),
        ),
    ];
    for (found, action) in cases {
        assert_eq!(found.len(), 1, "{found:#?}");
        assert_eq!(found[0].1, action, "{}", found[0].0);
    }
}
