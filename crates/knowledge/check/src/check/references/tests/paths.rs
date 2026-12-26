use super::*;

#[test]
fn a_path_resolves_beside_its_anchor_and_a_dangling_one_is_reported() {
    let m = manifest();
    let (found, counts) = checked(&m, "See `path@a-part@notes/real/a.md`.\n", &tree());
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.references, 1);
    let (found, _) = checked(&m, "See `path@a-part@notes/gone.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("does not exist"), "{found:#?}");
}

#[test]
fn the_root_anchors_by_the_projects_name() {
    let m = manifest();
    let present = vec!["notes/root.md".to_string(), "notes".to_string()];
    let (found, _) = checked(&m, "See `path@a-project@notes/root.md`.\n", &present);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn an_unknown_path_anchor_is_reported_naming_the_anchors() {
    let m = manifest();
    let (found, _) = checked(&m, "See `path@nonesuch@notes/real/a.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("no anchor") && found[0].contains("a-project, a-part"),
        "{found:#?}"
    );
}

#[test]
fn a_path_may_hold_an_at_sign() {
    // Everything after the second `@` belongs to the path.
    let m = manifest();
    let present = vec!["notes/a@b.md".to_string(), "notes".to_string()];
    let (found, counts) = checked(&m, "See `path@a-project@notes/a@b.md`.\n", &present);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.references, 1);
}

#[test]
fn a_trailing_slash_claims_a_directory_and_its_absence_claims_a_file() {
    let m = manifest();
    let (found, _) = checked(&m, "See `path@a-part@notes/real/`.\n", &tree());
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    let (found, _) = checked(&m, "See `path@a-part@notes/real`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("claims a file and names a directory"),
        "{found:#?}"
    );
    let (found, _) = checked(&m, "See `path@a-part@notes/real/a.md/`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("claims a directory and names a file"),
        "{found:#?}"
    );
}

#[test]
fn an_upward_a_current_and_an_absolute_path_are_refused() {
    let m = manifest();
    for path in [
        "../notes/real/a.md",
        "./notes/real/a.md",
        "/notes/real/a.md",
    ] {
        let (found, _) = checked(&m, &format!("See `path@a-part@{path}`.\n"), &tree());
        assert_eq!(found.len(), 1, "{path}: {found:#?}");
        assert!(found[0].contains("is refused"), "{path}: {found:#?}");
    }
}

#[test]
fn a_root_reference_reaching_inside_a_component_is_reported() {
    // Moving a component should change one line of the manifest, so no document may spell its
    // location from the root.
    let m = manifest();
    let (found, _) = checked(
        &m,
        "See `path@a-project@parts/a-part/notes/real/a.md`.\n",
        &tree(),
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("reaches inside the anchor")
            && found[0].contains("write `path@a-part@notes/real/a.md`"),
        "{found:#?}"
    );
}

/// The directory of a component nested in another lies below two anchors. One form for it lets a
/// search for its citation find every use.
#[test]
fn a_nested_components_directory_is_named_from_the_closest_ancestor() {
    let text = "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\n\
                components = [\"parts/a-part\", \"parts/a-part/inner\"]\n\n\
                [walk]\nskip-dirs = []\nskip-files = []\n[agents]\nharness = []\n";
    let m = Manifest::parse(std::path::Path::new("/nowhere"), text).expect("a declaration");
    let mut present = tree();
    present.extend(["parts/a-part/inner/a.md", "parts/a-part/inner"].map(String::from));
    let (found, _) = checked(&m, "See `path@a-part@inner/`.\n", &present);
    assert_eq!(found, Vec::<String>::new());
    let (found, _) = checked(&m, "See `path@a-project@parts/a-part/inner/`.\n", &present);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("write `path@a-part@inner/`"),
        "{found:#?}"
    );
}

#[test]
fn a_components_own_directory_is_named_from_an_ancestor() {
    let m = manifest();
    let (found, _) = checked(&m, "See `path@a-project@parts/a-part/`.\n", &tree());
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn the_escape_anchor_is_exempt_unless_its_target_resolves_here() {
    let m = manifest();
    let (found, counts) = checked(
        &m,
        "See `path@elsewhere@foreign-project/src/thing.java`.\n",
        &tree(),
    );
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(
        counts.references, 1,
        "an escape is still a counted reference"
    );
    let (found, _) = checked(&m, "See `path@elsewhere@notes/real/a.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("resolves in this tree"), "{found:#?}");
    // The writer may mean another project's file with the same path, so the repair names the form
    // for that too.
    assert!(
        found[0].contains("as `path@elsewhere@<project>/<path>`"),
        "{found:#?}"
    );
}

/// A file named relative to the document that cites it is found as well, per
/// `design@model@escape-anchor-elsewhere`. The repair names the deepest anchor, per
/// `design@check@deepest-anchor-wins`, since a path from the root into a component would be
/// refused.
#[test]
fn an_escape_resolving_here_names_the_form_at_the_deepest_anchor() {
    let m = manifest();
    let (found, _) = checked_docs(
        &m,
        vec![(
            "parts/a-part/notes/doc.md",
            "See `path@elsewhere@real/a.md`.\n",
        )],
        &tree(),
    );
    assert_eq!(found.len(), 1, "relative to its document: {found:#?}");
    assert!(found[0].contains("resolves in this tree"), "{found:#?}");
    assert!(
        found[0].contains("`path@a-part@notes/real/a.md`"),
        "{found:#?}"
    );
    let (found, _) = checked(
        &m,
        "See `path@elsewhere@parts/a-part/notes/real/a.md`.\n",
        &tree(),
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("`path@a-part@notes/real/a.md`"),
        "{found:#?}"
    );
    assert!(
        !found[0].contains("a-project"),
        "the root named: {found:#?}"
    );
    // A directory gets its slash, and a component's own directory is named from the anchor above
    // it.
    let (found, _) = checked(
        &m,
        "See `path@elsewhere@parts/a-part/notes/real`.\n",
        &tree(),
    );
    assert!(found[0].contains("`path@a-part@notes/real/`"), "{found:#?}");
    let (found, _) = checked(&m, "See `path@elsewhere@parts/a-part/`.\n", &tree());
    assert!(
        found[0].contains("`path@a-project@parts/a-part/`"),
        "{found:#?}"
    );
}

#[test]
fn an_empty_id_names_the_placeholder_and_the_ancestor_spelling() {
    // An empty id can mean the form itself, described in prose, or the anchor's own directory. The
    // repair spells a checked form for each.
    let repair = |text: &str| {
        let (found, _) = checked(&manifest(), text, &[]);
        assert_eq!(found.len(), 1, "{text}: {found:#?}");
        found[0].clone()
    };
    let path = repair("the form `path@a-project@` alone\n");
    assert!(path.contains("the id segment is empty"), "{path}");
    assert!(path.contains("as `path@*@<path>`"), "{path}");
    assert!(path.contains("as `path@<parent-anchor>@<dir>/`"), "{path}");
    // Only a path can name a directory, so any other kind gets the form of an entry.
    let entry = repair("`design@a-part@`\n");
    assert!(entry.contains("as `<kind>@<anchor>@<id>`"), "{entry}");
    assert!(!entry.contains("parent-anchor"), "{entry}");
    // The other malformed citations keep the general repair.
    for span in [
        "`path@a-project`",
        "`@a-project@notes/p.md`",
        "`design@@x`",
        "`design@a-project@x@y`",
    ] {
        let other = repair(&format!("{span}\n"));
        assert!(other.contains("and for a path"), "{other}");
        assert!(!other.contains("placeholder"), "{other}");
    }
}

#[test]
fn the_generic_anchor_accepts_the_required_set_and_what_a_component_carries() {
    let m = manifest();
    // The name of a document that every component owes passes even if none has it.
    let required = "See `path@*@README.md`.\n";
    let (found, _) = checked(&m, required, &tree());
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    // A document that components no longer owe is judged like any other path.
    let (found, _) = checked(&m, "See `path@*@docs/rejected-alternatives.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("resolves in no component"), "{found:#?}");
    let (found, _) = checked(&m, "See `path@*@notes/real/a.md`.\n", &tree());
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    let (found, _) = checked(&m, "See `path@*@notes/nowhere.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("resolves in no component"), "{found:#?}");
}

#[test]
fn a_path_only_a_location_carries_resolves_in_no_component() {
    // The generic form speaks about components, so a copy that only a location holds does not
    // count, per `design@model@generic-anchor-names-every-component-copy`.
    let text = "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"issue\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n";
    let m = Manifest::parse(std::path::Path::new("/nowhere"), text).expect("a declaration");
    let mut present = tree();
    present.extend(["notes/held.md".to_string(), "notes".to_string()]);
    let (found, _) = checked(&m, "See `path@*@held.md`.\n", &present);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("resolves in no component"), "{found:#?}");
    // With a copy in a component it passes, so the location was the reason.
    present.push("parts/a-part/held.md".to_string());
    let (found, _) = checked(&m, "See `path@*@held.md`.\n", &present);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn a_generic_path_a_component_carries_under_the_other_kind_gets_the_kind_claim_repair() {
    // The path exists and only the slash is wrong. "Resolves in no component" would send the reader
    // to look for a missing file.
    let m = manifest();
    let (found, _) = checked(&m, "See `path@*@notes/real/a.md/`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("claims a directory and names a file"),
        "{found:#?}"
    );
    let (found, _) = checked(&m, "See `path@*@notes/real`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("claims a file and names a directory"),
        "{found:#?}"
    );
}

#[test]
fn a_lone_slash_is_refused_rather_than_resolving_to_the_anchors_own_directory() {
    // Without its slash the path would be empty, and mean the anchor's own directory.
    let m = manifest();
    for span in ["path@a-part@/", "path@*@/"] {
        let (found, _) = checked(&m, &format!("See `{span}`.\n"), &tree());
        assert_eq!(found.len(), 1, "{span}: {found:#?}");
        assert!(found[0].contains("is refused"), "{span}: {found:#?}");
    }
}

#[test]
fn the_generic_anchor_cannot_reach_inside_a_component_from_above() {
    let m = manifest();
    let (found, _) = checked(&m, "See `path@*@parts/a-part/notes/real/a.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("resolves in no component"), "{found:#?}");
}

#[test]
fn a_required_name_still_carries_the_kind_claim() {
    let m = manifest();
    let (found, _) = checked(&m, "See `path@*@README.md/`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("wrong kind"), "{found:#?}");
}

#[test]
fn an_ignored_copy_is_not_a_generic_hit() {
    // An ignored copy on one machine would hide that no component has the file.
    let m = manifest();
    let mut present = tree();
    present.push("scratch".to_string());
    present.push("scratch/x.md".to_string());
    let (found, _) = checked_ignoring(
        &m,
        "See `path@*@scratch/x.md`.\n",
        &present,
        &["scratch/x.md", "parts/a-part/scratch/x.md"],
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("resolves in no component"), "{found:#?}");
}

#[test]
fn an_ignored_target_is_exempt_from_existence_and_kind() {
    // Git can tell an absent directory from a file by its slash alone, so each path is asked about
    // as it is written.
    let m = manifest();
    let text = "See `path@a-project@generated/out.bin` and `path@a-project@generated/`.\n";
    let (found, _) = checked_ignoring(&m, text, &tree(), &["generated/out.bin", "generated/"]);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    let (found, _) = checked(&m, text, &tree());
    assert_eq!(found.len(), 2, "{found:#?}");
    // The answer about the file must not exempt the directory.
    let (found, _) = checked_ignoring(&m, text, &tree(), &["generated/out.bin"]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("generated/"), "{found:#?}");
}

#[test]
fn an_ignored_target_is_exempt_in_every_arm_the_collector_gathers() {
    // `ignore_queries` collects what Git is asked, and the resolver looks the answers up. A target
    // that the first leaves out would be reported as missing. So this test answers exactly what was
    // collected, for an anchored path, a generic one and a link.
    //
    // The generic path still has to be reported, since an ignored copy is no hit. Its finding would
    // disappear if nobody asked about it.
    let m = manifest();
    let text = "Anchored `path@a-project@gone/out.bin`, its directory \
                    `path@a-project@gone/`, under a component `path@a-part@gone/out.bin`, and \
                    generically `path@*@scratch/x.md`.\n";
    // Only a navigation file may hold links, so they need a second document.
    let link = "See [the output](gone/out.bin) and [its directory](gone/) \
                and [one above](../gone/out.bin).\n";
    let mut present = tree();
    present.push("scratch".to_string());
    present.push("scratch/x.md".to_string());
    let anchors = Anchors::of(&m, &[] as &[std::path::PathBuf]);
    let docs = vec![("notes/prose.md", text), ("notes/README.md", link)];
    let model = Model::from_documents(
        docs.iter()
            .map(|(p, t)| (PathBuf::from(*p), (*t).to_string()))
            .collect(),
    );
    let queries = crate::model::resolve::ignore_queries(&model, &anchors);
    let borrowed: Vec<&str> = queries.iter().map(String::as_str).collect();
    let (found, counts) = checked_ignoring_under(docs, &present, &borrowed, &anchors);
    assert_eq!(counts.references, 4);
    assert_eq!(counts.links, 3);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("resolves in no component"), "{found:#?}");
}

#[test]
fn an_unanchored_path_shape_is_a_finding_naming_the_grammar() {
    let m = manifest();
    let (found, _) = checked(&m, "See `notes/real/a.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("names no anchor") && found[0].contains("path@<anchor>@<path>"),
        "{found:#?}"
    );
}

#[test]
fn an_unanchored_path_shape_s_repair_offers_no_unchecked_form() {
    // The repair may only offer forms that are checked, per
    // `design@knowledge@plain-text-is-no-repair`. It is compared whole, since an unchecked form
    // could be offered in any words. It names the form for a file of another project too, because a
    // writer of such a path meets this finding first.
    let forms = "write `path@<anchor>@<path>`, a path of this project its ignore rules cover \
                     included, a directory with its trailing slash, which resolves whether or not \
                     it exists, `register@<anchor>@<register>` for a \
                     register's home, `path@elsewhere@<path>` for any other path this tree does \
                     not hold, with the project's name as its first segment for a file of another project, \
                     as `path@elsewhere@<project>/<path>`, or `path@*@<path>` for every \
                     component's own copy";
    let located = ". A reference names a file: drop the line number or the fragment, and \
                       name the function or the heading in prose";
    let m = manifest();
    for (span, suffix) in [
        ("notes/real/a.md", ""),
        ("notes/real/a.md:12", located),
        ("notes/real/a.md#a-head", located),
    ] {
        let (found, _) = checked(&m, &format!("See `{span}`.\n"), &tree());
        assert_eq!(found.len(), 1, "{span}: {found:#?}");
        let action = found[0].split_once("\n    → ").map(|(_, a)| a);
        assert_eq!(action, Some(format!("{forms}{suffix}").as_str()), "{span}");
    }
}
