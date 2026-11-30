use super::*;

/// A redaction of the root `/r/proj` and the home `/h/alice`, neither of which exists, so each is
/// matched as written alone, with the user `alice`, the host `box.example.net` and `config`.
fn redaction(config: Config) -> Redaction {
    Redaction::new(
        &[PathBuf::from("/r/proj")],
        Path::new("/h/alice"),
        Some("alice".to_string()),
        Some("box.example.net".to_string()),
        config,
    )
}

fn plain() -> Redaction {
    redaction(Config::default())
}

/// The counts of a redaction, in the order of the rows.
fn counted(r: &Redaction) -> [usize; 8] {
    r.counts
}

/// The claim: each row writes its placeholder and counts it under its own row, in the order of the
/// mapping. Mutations checked in `Redaction::text`, one row at a time: the call of `prefix` over
/// the plain roots removed, and over the plain homes; the call of `apply` with `other_homes`
/// removed, and with `addresses`; `self.user.clone()` made `None::<String>`; the loops over the
/// hosts and over the terms made to run over an empty list; each caught.
#[test]
fn each_row_writes_its_placeholder_and_counts_it() {
    let mut r = redaction(Config {
        terms: vec!["secret-word".to_string()],
        ..Config::default()
    });
    let text = "a /r/proj/src/a.rs b /h/alice/notes c /home/bob/x d /tmp/alice/y e box f \
                me@mail.example.org g Secret-Word";
    assert_eq!(
        r.text(text),
        "a <project>/src/a.rs b ~/notes c <home>/x d /tmp/<user>/y e <host> f <email> g <redacted>"
    );
    assert_eq!(counted(&r), [1, 0, 1, 1, 1, 1, 1, 1]);
    let (object, line) = r.counts_line();
    assert_eq!(
        line,
        "# redacted: project 1, outside the project 0, home 1, other homes 1, user 1, host 1, \
         email 1, terms 1"
    );
    assert_eq!(object["redacted"].as_object().map(|m| m.len()), Some(8));
    assert_eq!(object["redacted"]["other homes"], 1);
}

/// The claim: a root under the home directory is written `<project>`, not `~`, since the roots
/// apply first. Mutation checked: the loops of the plain homes moved before those of the roots in
/// `Redaction::text`; caught.
#[test]
fn a_root_under_the_home_is_the_project() {
    let mut r = Redaction::new(
        &[PathBuf::from("/h/alice/dev/proj")],
        Path::new("/h/alice"),
        None,
        None,
        Config::default(),
    );
    assert_eq!(
        r.text("/h/alice/dev/proj/x and /h/alice/dev/other"),
        "<project>/x and ~/dev/other"
    );
}

/// The claim: the encoded forms of the root and of the home are replaced, the `-` after the
/// encoded home kept, and the encoded root, applied first, wins over the encoded home it holds.
/// Mutations checked in `Redaction::text`: the loop over the encoded roots removed, and the loop
/// over the encoded homes removed; each caught.
#[test]
fn the_encoded_forms_are_replaced() {
    let mut r = Redaction::new(
        &[PathBuf::from("/h/alice/dev/proj")],
        Path::new("/h/alice"),
        None,
        None,
        Config::default(),
    );
    assert_eq!(
        r.text("projects/-h-alice-dev-proj/a.jsonl projects/-h-alice-dev-other/b.jsonl"),
        "projects/<project>/a.jsonl projects/~-dev-other/b.jsonl"
    );
    assert_eq!(counted(&r), [1, 0, 1, 0, 0, 0, 0, 0]);
}

/// The claim: a home or a root matches only where the path segment ends: `/h/alice` does not
/// rewrite `/h/alicex/`, nor `/r/proj` its sibling `/r/proj-old/`, in the plain form, and in the
/// encoded form the home does not rewrite `-h-alicex` nor the root `-r-projx`. Mutations checked in
/// `Redaction::prefix`: the plain arm made `true`, and the encoded arm made `true`; each caught.
#[test]
fn a_prefix_matches_only_where_its_segment_ends() {
    let mut r = plain();
    let text = "/h/alicex/a /r/proj-old/b /r/proj_x/c -h-alicex -r-projx";
    assert_eq!(r.text(text), text);
    assert_eq!(
        r.text("/h/alice: /r/proj, -h-alice -r-proj"),
        "~: <project>, ~ <project>"
    );
}

/// The claim: a root and a home reached by a symbolic link are matched in their canonical form, so
/// a text holding the directory the link reaches is redacted; the link is made by the crate's copy
/// of `link_dir`, in its reader's tests, per `design@knowledge-architect@symlink-helper-home`.
/// Mutation checked in `spellings`:
/// `path.canonicalize().ok()` made `None`; caught.
#[test]
fn a_link_s_target_is_matched_too() {
    let scratch = tempfile::TempDir::with_prefix("klarch-redact-").expect("a scratch directory");
    let real = scratch.path().join("real");
    std::fs::create_dir_all(real.join("proj")).expect("the directories");
    let link = scratch.path().join("link");
    crate::reader::tests::link_dir(&real, &link);
    let canonical = spelled(&real.canonicalize().expect("it exists"));
    let mut r = Redaction::new(&[link.join("proj")], &link, None, None, Config::default());
    let sep = std::path::MAIN_SEPARATOR;
    let text = format!("{canonical}{sep}proj{sep}a and {canonical}{sep}b");
    assert_eq!(r.text(&text), format!("<project>{sep}a and ~{sep}b"));
}

/// The claim: a reference of the checker, with a second `@`, and one with one `@` and no `.` after
/// it, are no addresses, and an address beside them is replaced. Mutation checked in `addresses`:
/// `< 2` made `< 3`; caught.
#[test]
fn a_token_with_a_second_at_is_no_address() {
    let mut r = plain();
    assert_eq!(
        r.text("`path@agent-skills@CLAUDE.md` `skill@knowledge-architect-design` x@y.org"),
        "`path@agent-skills@CLAUDE.md` `skill@knowledge-architect-design` <email>"
    );
}

/// The claim: the user name in prose is kept, and as a whole path segment replaced. Mutation
/// checked in `Redaction::text`: the user's bound `matches!(c, Some('/' | '\\'))` made `true`;
/// caught.
#[test]
fn the_user_name_is_replaced_as_a_path_segment_alone() {
    let mut r = plain();
    assert_eq!(
        r.text("alice wrote /tmp/alice/x, C:\\tmp\\alice\\y and /tmp/alicex/z"),
        "alice wrote /tmp/<user>/x, C:\\tmp\\<user>\\y and /tmp/alicex/z"
    );
}

/// The claim: the hostname is a whole word bounded by any character that is no ASCII letter or
/// digit, `_` and `.` included, case-sensitive, inside a longer word not; its full name and its
/// first label are each replaced. Mutations checked in `Redaction::text`: the host's bound made
/// `true`, and in `Redaction::new` the first label not pushed; each caught.
#[test]
fn the_hostname_is_a_whole_word() {
    let mut r = plain();
    assert_eq!(
        r.text("log_box.txt boxes Box box.example.net box"),
        "log_<host>.txt boxes Box <host> <host>"
    );
    assert_eq!(counted(&r)[HOST], 3);
}

/// The claim: a term matches case-insensitively by Unicode, a term outside ASCII included, and no
/// term rewrites a placeholder an earlier row wrote. Mutation checked in `Redaction::new`:
/// `.case_insensitive(true)` made `false`; caught.
#[test]
fn a_term_folds_case_and_leaves_the_placeholders() {
    let mut r = redaction(Config {
        terms: vec![
            "éCOLE".to_string(),
            "project".to_string(),
            "host".to_string(),
        ],
        ..Config::default()
    });
    assert_eq!(
        r.text("École école /r/proj box"),
        "<redacted> <redacted> <project> <host>"
    );
}

/// The claim: without the opt-in a system path is kept; with it, a path of two components or more
/// outside the project is written `<outside the project>`, a home path and another user's home
/// included and counted under that row alone, while `/clear`, a lone `/` and a path under the
/// project are kept. Mutations checked in `outside_paths`: `components >= 2` made `>= 1`, and
/// `prev.is_none_or(opens_a_path)` made `true`; each caught.
#[test]
fn the_opt_in_writes_every_path_outside_the_project() {
    let text = "run /usr/bin/grep on /h/alice/x and `/home/bob/y`, ~/z, C:\\a\\b; /clear / \
                /r/proj/src and a/b/c";
    let mut off = plain();
    assert!(off.text(text).contains("/usr/bin/grep"));
    let mut on = redaction(Config {
        paths_outside_project: true,
        ..Config::default()
    });
    assert_eq!(
        on.text(text),
        "run <outside the project> on <outside the project> and `<outside the project>`, \
         <outside the project> <outside the project> /clear / <project>/src and a/b/c"
    );
    assert_eq!(counted(&on), [1, 5, 0, 0, 0, 0, 0, 0]);
}

/// The claim: in a JSON value, each string is redacted before it is serialised, so a Windows path,
/// whose backslashes the serialisation escapes, is replaced. Mutation checked in
/// `Redaction::value`: the `Value::String` arm returning the string unchanged; caught.
#[test]
fn a_json_value_is_redacted_before_it_is_serialised() {
    let mut r = plain();
    let value = r.value(json!({"text": "C:\\Users\\bob\\notes", "list": ["/h/alice"]}));
    assert_eq!(
        value.to_string(),
        r#"{"list":["~"],"text":"<home>\\notes"}"#
    );
}

/// The claim: `redact.toml` takes both keys, skips and names a key it does not know, and refuses
/// a text that is no TOML, a key of the wrong type, and an empty term or one of whitespace alone,
/// naming the problem. Mutation checked in `parse_config`: `term.trim().is_empty()` made
/// `term.is_empty()`; caught.
#[test]
fn the_file_takes_its_keys_and_refuses_what_it_cannot_read() {
    assert_eq!(
        parse_config("terms = [\"a\"]\npaths-outside-project = true\nlater = 1\n"),
        Ok(Config {
            terms: vec!["a".to_string()],
            paths_outside_project: true,
            unknown_keys: vec!["later".to_string()],
        })
    );
    assert_eq!(parse_config(""), Ok(Config::default()));
    for (text, says) in [
        ("terms = [", "no valid TOML"),
        ("terms = \"a\"", "`terms` is a list of strings"),
        ("terms = [1]", "`terms` is a list of strings"),
        (
            "paths-outside-project = 1",
            "`paths-outside-project` is true or false",
        ),
        ("terms = [\"\"]", "empty or whitespace alone"),
        ("terms = [\" \t\"]", "empty or whitespace alone"),
    ] {
        let err = parse_config(text).expect_err(text);
        assert!(err.contains(says), "{text}: {err}");
    }
}

/// The claim: each key the file skips is a header line naming it.
#[test]
fn an_unknown_key_is_a_header_line() {
    let r = redaction(Config {
        unknown_keys: vec!["later".to_string()],
        ..Config::default()
    });
    let notes = r.notes();
    assert_eq!(notes.len(), 1);
    assert_eq!(
        notes[0].1,
        "# redact.toml: the key \"later\" is ignored by this version of the binary"
    );
}
