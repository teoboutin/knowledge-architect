use super::*;

/// The spellings of one path.
fn one(path: &str) -> Vec<String> {
    vec![path.to_string()]
}

/// A redaction of the root `/r/proj` and the home `/h/alice`, with the user `alice`, the host
/// `box.example.net` and `config`.
fn redaction(config: Config) -> Redaction {
    Redaction::new(
        &one("/r/proj"),
        &one("/h/alice"),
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
        "# redacted: project 1, outside the project 0, home 1, other homes 1, user 1, email 1, \
         terms 1, host 1"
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
        &one("/h/alice/dev/proj"),
        &one("/h/alice"),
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
        &one("/h/alice/dev/proj"),
        &one("/h/alice"),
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

/// The claim: a home, a root and another user's home each match only where the character before
/// them continues no path segment: after `=`, `:`, `/` or a space, as in `PATH=`, `file:///` or a
/// list of paths, they are replaced; inside a longer path or a longer name, as
/// `/mnt/backup/h/alice` or `--root` for the encoded home `-root`, they are not. Mutations checked:
/// in `Redaction::prefix`, `prev.is_none_or(|c| !continues_segment(c))` made
/// `true || prev.is_none()`; in
/// `other_homes`, the same bound made `prev.is_none_or(opens_a_path)`; each caught.
#[test]
fn a_prefix_matches_only_where_a_path_opens() {
    let mut r = plain();
    assert_eq!(
        r.text(
            "PATH=/h/alice/bin:/home/bob/bin:/home/carol/bin --dir=/r/proj/x file:///home/dave/y"
        ),
        "PATH=~/bin:<home>/bin:<home>/bin --dir=<project>/x file://<home>/y"
    );
    // The user row still takes `alice` as a path segment, where the home row did not match.
    assert_eq!(
        r.text("/mnt/backup/h/alice/x /mnt/home/fred/u/ /old/r/proj/x"),
        "/mnt/backup/h/<user>/x /mnt/home/fred/u/ /old/r/proj/x"
    );
    let mut root = Redaction::new(&one("/app"), &one("/root"), None, None, Config::default());
    let kept = "cargo install --root /opt/x, a non-root user, sub-root. web-app";
    assert_eq!(root.text(kept), kept);
    assert_eq!(
        root.text("/root/x projects/-root-dev and -app"),
        "~/x projects/~-dev and <project>"
    );
}

/// The claim: a root and a home are matched as written and as their canonical form, so a text
/// holding the directory a link reaches is redacted. Mutation checked in `spellings`:
/// `.chain(canonical)` removed; caught.
#[test]
fn a_canonical_form_is_matched_too() {
    let roots = spellings(Path::new("/link/proj"), Some(Path::new("/real/proj")));
    let homes = spellings(Path::new("/link"), Some(Path::new("/real")));
    assert_eq!(roots, ["/link/proj", "/real/proj"]);
    let mut r = Redaction::new(&roots, &homes, None, None, Config::default());
    assert_eq!(
        r.text("/link/proj/a /real/proj/a /link/b /real/b"),
        "<project>/a <project>/a ~/b ~/b"
    );
}

/// The claim: a path is spelled as the transcript writes it, with no verbatim prefix `\\?\` and no
/// trailing separator, each spelling once, and a path with no component, such as `/` or `C:\`, is
/// left out, since it would match every separator. Mutations checked in `spelled`: the
/// `strip_prefix` of the verbatim prefix removed, and the `trim_end_matches` removed; in
/// `spellings`, `has_component &&` removed; each caught.
#[test]
fn a_path_is_spelled_as_the_transcript_writes_it() {
    assert_eq!(
        spellings(Path::new(r"\\?\C:\Users\alice"), None),
        [r"C:\Users\alice"]
    );
    assert_eq!(spellings(Path::new("/h/alice/"), None), ["/h/alice"]);
    assert_eq!(
        spellings(Path::new("/h/alice"), Some(Path::new("/h/alice"))),
        ["/h/alice"]
    );
    assert!(spellings(Path::new("/"), Some(Path::new(r"C:\"))).is_empty());
}

/// A machine with nothing set, on Windows or not.
fn machine(windows: bool) -> Machine {
    Machine {
        windows,
        home: None,
        userprofile: None,
        user: None,
        username: None,
        xdg_config_home: None,
        appdata: None,
    }
}

fn os(s: &str) -> Option<OsString> {
    Some(OsString::from(s))
}

/// The claim: the home directory is `HOME`, or on Windows `USERPROFILE` where `HOME` is unset or
/// empty, and is refused, naming the variables, where none is set and not empty. Mutations checked
/// in `home_dir`: `set(machine.home.clone())` made `machine.home.clone()`, and the Windows arm's
/// `machine.windows` made `false`; each caught.
#[test]
fn the_home_is_home_or_on_windows_userprofile() {
    let mut m = machine(false);
    m.home = os("/h/alice");
    assert_eq!(home_dir(&m), Ok(PathBuf::from("/h/alice")));
    m.home = os("");
    m.userprofile = os("/u/alice");
    assert!(home_dir(&m).expect_err("unset").contains("HOME is not set"));
    m.windows = true;
    assert_eq!(home_dir(&m), Ok(PathBuf::from("/u/alice")));
    m.userprofile = os("");
    assert!(home_dir(&m)
        .expect_err("unset")
        .contains("neither HOME nor USERPROFILE"));
}

/// The claim: `redact.toml` is under `$XDG_CONFIG_HOME/knowledge-architect`, or under
/// `.config/knowledge-architect` of the home where `XDG_CONFIG_HOME` is unset, empty or relative,
/// as the XDG Base Directory specification asks of a relative path; on Windows
/// under `%APPDATA%\knowledge-architect`, refused naming `APPDATA` where it is unset or empty.
/// Mutations checked in `config_path`: `home.join(".config")` made `home.join(".cfg")`, and
/// `set(machine.xdg_config_home.clone())` made `machine.xdg_config_home.clone()`, and
/// `.filter(|base| base.is_absolute())` removed; each caught.
#[test]
fn the_file_sits_under_the_xdg_base_or_appdata() {
    let home = Path::new("/h/alice");
    let tail = Path::new("knowledge-architect").join("redact.toml");
    let mut m = machine(false);
    assert_eq!(config_path(&m, home), Ok(home.join(".config").join(&tail)));
    m.xdg_config_home = os("");
    assert_eq!(config_path(&m, home), Ok(home.join(".config").join(&tail)));
    m.xdg_config_home = os("relative/dir");
    assert_eq!(config_path(&m, home), Ok(home.join(".config").join(&tail)));
    let absolute = if cfg!(windows) { r"C:\x" } else { "/x" };
    m.xdg_config_home = os(absolute);
    assert_eq!(config_path(&m, home), Ok(Path::new(absolute).join(&tail)));
    m.windows = true;
    assert!(config_path(&m, home)
        .expect_err("unset")
        .contains("APPDATA is not set"));
    m.appdata = os("/a");
    assert_eq!(config_path(&m, home), Ok(Path::new("/a").join(&tail)));
}

/// The claim: the user name is `USER`, or on Windows `USERNAME`, each where set and not empty, or
/// else the last component of the home directory. Mutations checked in `user_name`: the last
/// `.or_else` over the home's file name removed, and `machine.windows` made `true`; each caught.
#[test]
fn the_user_is_user_or_username_or_the_home_s_last_component() {
    let home = Path::new("/h/alice");
    let mut m = machine(false);
    assert_eq!(user_name(&m, home).as_deref(), Some("alice"));
    m.username = os("win");
    assert_eq!(user_name(&m, home).as_deref(), Some("alice"));
    m.windows = true;
    assert_eq!(user_name(&m, home).as_deref(), Some("win"));
    m.user = os("");
    assert_eq!(user_name(&m, home).as_deref(), Some("win"));
    m.user = os("bob");
    assert_eq!(user_name(&m, home).as_deref(), Some("bob"));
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

/// The claim: an address whose local part or domain holds a letter outside ASCII is replaced
/// whole. Mutation checked in `addresses`: the pattern's `\p{L}\p{N}` made `A-Za-z0-9` and its
/// `\p{L}{2,}` made `[A-Za-z]{2,}`, the ASCII pattern; caught.
#[test]
fn an_address_outside_ascii_is_replaced_whole() {
    let mut r = plain();
    assert_eq!(
        r.text("renée@example.fr and user@münchen.de"),
        "<email> and <email>"
    );
}

/// The claim: the user name in prose is kept, and as a whole path segment replaced, a final
/// segment included: at the end of the text, or before a character that cannot continue a
/// segment. Mutations checked in `Redaction::text`: the user's bound before,
/// `matches!(prev, Some('/' | '\\'))`, made `true`, and the bound after made
/// `next.is_some_and(|c| matches!(c, '/' | '\\'))`; each caught.
#[test]
fn the_user_name_is_replaced_as_a_path_segment_alone() {
    let mut r = plain();
    assert_eq!(
        r.text("alice wrote /tmp/alice/x, C:\\tmp\\alice\\y and /tmp/alicex/z"),
        "alice wrote /tmp/<user>/x, C:\\tmp\\<user>\\y and /tmp/alicex/z"
    );
    assert_eq!(
        r.text("in '/tmp/alice' and /var/alice: /tmp/alice.txt alice/x /tmp/alice"),
        "in '/tmp/<user>' and /var/<user>: /tmp/alice.txt alice/x /tmp/<user>"
    );
}

/// The claim: the hostname is a whole word bounded by any character that is no ASCII letter or
/// digit, `_` and `.` included and a letter outside ASCII too, case-sensitive, inside a longer word
/// not; its full name and its first label are each replaced. Mutations checked: in
/// `Redaction::text`, the host's bound made `true`, and `!c.is_ascii_alphanumeric()` made
/// `!c.is_alphanumeric()`; in `Redaction::new`, the first label not pushed; each caught.
#[test]
fn the_hostname_is_a_whole_word() {
    let mut r = plain();
    assert_eq!(
        r.text("log_box.txt boxes Box box.example.net box ébox"),
        "log_<host>.txt boxes Box <host> <host> é<host>"
    );
    assert_eq!(counted(&r)[HOST], 4);
}

/// The claim: an address is replaced before a term and the hostname, and a term before the
/// hostname, so an address whose domain holds the hostname is written `<email>` whole, a term that
/// holds the hostname as a word matches, and a term inside an address leaves it `<email>`.
/// Mutations checked in `Redaction::text`: the loop over the hosts moved before the call of
/// `apply` with `addresses`, and moved between that call and the loop over the terms; each caught.
#[test]
fn an_address_then_a_term_then_the_hostname() {
    let mut r = redaction(Config {
        terms: vec!["box-backup".to_string(), "jane".to_string()],
        ..Config::default()
    });
    assert_eq!(
        r.text("jane.doe@box.example.net, the box-backup, jane, box"),
        "<email>, the <redacted>, <redacted>, <host>"
    );
    assert_eq!(counted(&r), [0, 0, 0, 0, 0, 1, 2, 1]);
}

/// The claim: a term matches literally, a character of a regular expression in it included, and
/// case-insensitively by Unicode, a term outside ASCII included, and no
/// term rewrites a placeholder an earlier row wrote. Mutation checked in `Redaction::new`:
/// `.case_insensitive(true)` made `false`, and
/// `regex::escape(t)` made `t`; each caught.
#[test]
fn a_term_folds_case_and_leaves_the_placeholders() {
    let mut r = redaction(Config {
        terms: vec![
            "éCOLE".to_string(),
            "project".to_string(),
            "host".to_string(),
            "C++".to_string(),
            "a.b".to_string(),
        ],
        ..Config::default()
    });
    assert_eq!(
        r.text("École école /r/proj box"),
        "<redacted> <redacted> <project> <host>"
    );
    assert_eq!(
        r.text("C++ and axb and A.B"),
        "<redacted> and axb and <redacted>"
    );
}

/// The claim: without the opt-in a system path is kept; with it, a path of two components or more
/// outside the project is written `<outside the project>`, a home path and another user's home
/// included and counted under that row alone, while `/clear`, a lone `/` and a path under the
/// project are kept; a drive counts as no component, so `C:\a` is kept, and a path opens after a
/// quote, a backtick or an opening bracket. Mutations checked in `outside_paths`: `components >= 2`
/// made `>= 1`, `prev.is_none_or(opens_a_path)` made `true`, and the drive's `&path[2..]` made
/// `path`; in `opens_a_path`, its set made the backtick alone; each caught.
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
    assert_eq!(
        on.text(r#"C:\a ("/o/a/x") '/o/b' (/o/c) [/o/d] {/o/e} </o/f>"#),
        r#"C:\a ("<outside the project>") '<outside the project>' (<outside the project>) [<outside the project>] {<outside the project>} <<outside the project>>"#
    );
}

/// The claim: under the opt-in, a path that holds the encoded root, such as a transcript's path
/// under `projects/`, is written `<outside the project>` whole, while an encoded root in no path,
/// and a path under the plain root, are still written `<project>`. Mutation checked in
/// `Redaction::text`: the opt-in's call of `apply` moved after the loop over the encoded roots;
/// caught.
#[test]
fn the_opt_in_takes_a_path_that_holds_the_encoded_root() {
    let mut on = redaction(Config {
        paths_outside_project: true,
        ..Config::default()
    });
    assert_eq!(
        on.text("~/.claude/projects/-r-proj/a.jsonl and /h/alice/.claude/projects/-r-proj/b and dir -r-proj, /r/proj/src"),
        "<outside the project> and <outside the project> and dir <project>, <project>/src"
    );
    assert_eq!(counted(&on), [2, 2, 0, 0, 0, 0, 0, 0]);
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

/// The claim: each key the file skips is a header line naming it, as the JSON object `--json`
/// prints, a header of its own kind, and as the text otherwise. The integrated tests run the text
/// alone. Mutation checked in `Redaction::notes`: `"header": "redact-unknown-key"` made
/// `"header": "unknown-key"`; caught.
#[test]
fn an_unknown_key_is_a_header_line() {
    let r = redaction(Config {
        unknown_keys: vec!["later".to_string()],
        ..Config::default()
    });
    let notes = r.notes();
    assert_eq!(notes.len(), 1);
    let text = "redact.toml: the key \"later\" is ignored by this version of the binary";
    assert_eq!(
        notes[0].0,
        json!({"header": "redact-unknown-key", "key": "later", "text": text})
    );
    assert_eq!(notes[0].1, format!("# {text}"));
}
