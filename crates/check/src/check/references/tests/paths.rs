use super::*;

// --- the path kind ---------------------------------------------------------------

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
    // The id is everything after the second `@`, so a path with one resolves.
    let m = manifest();
    let present = vec!["notes/a@b.md".to_string(), "notes".to_string()];
    let (found, counts) = checked(&m, "See `path@a-project@notes/a@b.md`.\n", &present);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    assert_eq!(counts.references, 1);
}

#[test]
fn a_trailing_slash_claims_a_directory_and_its_absence_claims_a_file() {
    // Both directions of the kind claim, plus the two matching shapes staying silent.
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
    // What makes a component move cost one manifest line: the reference must anchor at
    // the component, so no document names the component's location.
    let m = manifest();
    let (found, _) = checked(
        &m,
        "See `path@a-project@parts/a-part/notes/real/a.md`.\n",
        &tree(),
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("reaches inside the anchor") && found[0].contains("a-part"),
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
    // The writer may have meant another project's file of the same spelling; the repair
    // names the checked form for it.
    assert!(
        found[0].contains("as `path@elsewhere@<project>/<path>`"),
        "{found:#?}"
    );
}

/// The claim, per `design@model@escape-anchor-elsewhere`: the escape's target is read from every place
/// the unanchored lint reads a path from, the document's own directory included, so a file
/// named relative to its document is no silence under the escape; and the finding names the
/// form at the deepest anchor that holds the target, per
/// `design@check@deepest-anchor-wins`, never the root a path written from it reaches
/// first.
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
    // A directory is named with its trailing slash, and an anchor's own directory from the
    // anchor above it.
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
    // Two needs end in an empty id under a path kind: naming a form in prose, and naming
    // an anchor's own directory. Each has a checked form, and the repair spells both.
    let repair = |text: &str| {
        let (found, _) = checked(&manifest(), text, &[]);
        assert_eq!(found.len(), 1, "{text}: {found:#?}");
        found[0].clone()
    };
    let path = repair("the form `path@a-project@` alone\n");
    assert!(path.contains("the id segment is empty"), "{path}");
    assert!(path.contains("as `path@*@<path>`"), "{path}");
    assert!(path.contains("as `path@<parent-anchor>@<dir>/`"), "{path}");
    // A kind that takes no path has no directory to name: its repair names the entry form.
    let entry = repair("`design@a-part@`\n");
    assert!(entry.contains("as `<kind>@<anchor>@<id>`"), "{entry}");
    assert!(!entry.contains("parent-anchor"), "{entry}");
    // Every other malformed reason keeps the generic repair, and none takes the empty id's.
    for span in [
        "`path@a-project`",
        "`@notes/p.md`",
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
    // A required document name passes with no component carrying it in the listing. A
    // register's home is not among them: the `register` kind names it.
    let required = "See `path@*@README.md`, \
                     `path@*@docs/open-issues/README.md`, `path@*@docs/open-issues/index.md`.\n";
    let (found, _) = checked(&m, required, &tree());
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    // The document the `rejected` register replaced is no required document: a reference to
    // it is judged like any path, and no component of this tree carries it.
    let (found, _) = checked(&m, "See `path@*@docs/rejected-alternatives.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("resolves in no component"), "{found:#?}");
    // A path one component carries passes; one nobody carries is reported.
    let (found, _) = checked(&m, "See `path@*@notes/real/a.md`.\n", &tree());
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    let (found, _) = checked(&m, "See `path@*@notes/nowhere.md`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("resolves in no component"), "{found:#?}");
}

#[test]
fn a_path_only_a_location_carries_resolves_in_no_component() {
    // The generic form claims every component's own copy, per
    // `design@model@generic-anchor-names-every-component-copy`, so a copy a declared location alone holds does not
    // satisfy it. Mutation checked: with the filter back to `constructed.is_none()`, the
    // location's copy satisfies the reference and nothing is reported.
    let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"issue\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n";
    let m = Manifest::parse(std::path::Path::new("/nowhere"), text).expect("a declaration");
    let mut present = tree();
    present.extend(["notes/held.md".to_string(), "notes".to_string()]);
    let (found, _) = checked(&m, "See `path@*@held.md`.\n", &present);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("resolves in no component"), "{found:#?}");
    // The same path in a component passes, so the refusal is about the location alone.
    present.push("parts/a-part/held.md".to_string());
    let (found, _) = checked(&m, "See `path@*@held.md`.\n", &present);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
}

#[test]
fn a_generic_path_a_component_carries_under_the_other_kind_gets_the_kind_claim_repair() {
    // The path exists; only the slash claim is wrong. "Repair the path" would send the
    // reader to a file that is there. Mutation checked: with the kind test folded back
    // into the presence test, both report "resolves in no component".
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
    // Trimmed, `/` is nothing, and nothing joined to the anchor's path is the anchor's
    // own directory, which has no spelling under its own name.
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
    let (found, _) = checked(&m, "See `path@*@docs/open-issues/index.md/`.\n", &tree());
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("wrong kind"), "{found:#?}");
}

#[test]
fn an_ignored_copy_is_not_a_generic_hit() {
    // The generic form asks every anchor, so an ignored copy under one of them would
    // otherwise satisfy the reference and hide that no component really carries it.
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
    // The directory claim is asked with its trailing slash and the file claim without,
    // because that is the spelling git decides a `dir/` pattern on.
    let m = manifest();
    let text = "See `path@a-project@generated/out.bin` and `path@a-project@generated/`.\n";
    let (found, _) = checked_ignoring(&m, text, &tree(), &["generated/out.bin", "generated/"]);
    assert_eq!(found, Vec::<String>::new(), "{found:#?}");
    let (found, _) = checked(&m, text, &tree());
    assert_eq!(found.len(), 2, "{found:#?}");
    // The file spelling does not answer the directory claim, and neither answers the
    // other: a batch keyed on the bare path would exempt both from one answer.
    let (found, _) = checked_ignoring(&m, text, &tree(), &["generated/out.bin"]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("generated/"), "{found:#?}");
}

#[test]
fn an_ignored_target_is_exempt_in_every_arm_the_collector_gathers() {
    // The collector and the check are two lists of the same targets, and a spelling the
    // collector misses is a target the check reads as not ignored. This binds them: the
    // batch is exactly what the collector gathered, and it must silence the three
    // anchored arms while the generic arm still refuses an ignored copy as a hit.
    //
    // It discriminates in both directions. Drop the anchored or the link arm from the
    // collector and those targets become "does not exist"; drop the generic arm and its
    // finding disappears, because the ignored copy then counts as a hit.
    let m = manifest();
    let text = "Anchored `path@a-project@gone/out.bin`, its directory \
                    `path@a-project@gone/`, under a component `path@a-part@gone/out.bin`, and \
                    generically `path@*@scratch/x.md`.\n";
    // A relative markdown link is the third arm that reaches the same assertion. It is
    // legal in a navigation home alone, so the document that carries it is one.
    let link = "See [the output](gone/out.bin) and [its directory](gone/).\n";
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
    assert_eq!(counts.links, 2);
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
    // The claim, per `design@knowledge-architect@plain-text-is-no-repair`: the repair names
    // checked forms only, so no reading of it clears the finding by unbackticking the path.
    // The whole repair line is pinned, so an unchecked form offered in any words fails,
    // on the plain span and on both located ones, as `design@knowledge-architect@cause-text-by-fragment-unless-absence`
    // says of a claim that a text holds nothing of a kind. It names the form of a file of another
    // project, per `design@model@foreign-file-names-its-project`: a writer of a foreign path
    // meets this finding first.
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
