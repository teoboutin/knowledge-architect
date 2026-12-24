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

/// One of each, counted under its own name.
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
    let (object, [line, note]) = r.closing();
    assert_eq!(
        line,
        "# redacted: project 1, outside the project 0, home 1, other homes 1, user 1, email 1, \
         terms 1, host 1"
    );
    assert_eq!(object["redacted"].as_object().map(|m| m.len()), Some(8));
    assert_eq!(object["redacted"]["other homes"], 1);
    // What commonly stays has to be named, or the counts read as a promise.
    for stays in [
        "names of people",
        "user name",
        "tokens",
        "keys",
        "IP addresses",
    ] {
        assert!(note.contains(stays), "{stays}: {note}");
    }
    // `terms 0` can mean that nobody listed any, so the note says which it is.
    assert!(!note.contains("lists none"), "{note}");
    assert!(plain().closing().1[1].contains("lists none"));
}

/// A project usually sits under the home directory, and a worktree can sit inside the project. The
/// longest name wins.
#[test]
fn a_root_under_the_home_is_the_project() {
    let roots = ["/h/alice/dev/proj", "/h/alice/dev/proj/wt"].map(String::from);
    let mut r = Redaction::new(&roots, &one("/h/alice"), None, None, Config::default());
    assert_eq!(
        r.text("/h/alice/dev/proj/x /h/alice/dev/proj/wt/x /h/alice/dev/other"),
        "<project>/x <project>/x ~/dev/other"
    );
}

/// Claude Code names a directory after the path of the project, each `/` written `-`.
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

/// `/h/alicex` is another directory than `/h/alice`.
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

/// Another user's home was once kept after `=` and `:`, and a home of `/root` turned the option
/// `--root` into `-~`.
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
    assert_eq!(
        r.text(r#"ls /home/bob; in /home/bob. "/home/bob", "a/b" /home/ C:\Users\bob"#),
        r#"ls <home>; in <home>. "<home>", "a/b" /home/ <home>"#
    );
    let mut root = Redaction::new(&one("/app"), &one("/root"), None, None, Config::default());
    let kept = "cargo install --root /opt/x, a non-root user, sub-root. web-app";
    assert_eq!(root.text(kept), kept);
    assert_eq!(
        root.text("/root/x projects/-root-dev and -app"),
        "~/x projects/~-dev and <project>"
    );
}

/// A home or a checkout reached through a link is known by both paths.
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

/// Windows prefixes a canonical path with `\\?\`, which no transcript holds. A path with no
/// component, such as `/`, would match every separator.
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

/// A relative `XDG_CONFIG_HOME` is ignored, as `grounding@transcript@configuration-root` asks. Read
/// from the working directory, it would let a project supply the file.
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

/// A citation of our record ends like an address. Recipients in a list and in compact JSON have two
/// `@` in one run of characters as well, and both have to go.
#[test]
fn a_citation_is_no_address_and_a_list_holds_several() {
    let mut r = plain();
    assert_eq!(
        r.text("`path@agent-skills@CLAUDE.md` `skill@knowledge-architect-design` x@y.org"),
        "`path@agent-skills@CLAUDE.md` `skill@knowledge-architect-design` <email>"
    );
    assert_eq!(
        r.text(r#"a@x.org,b@y.org <a@x.org>;<b@y.org> {"to":"a@x.org","cc":"b@y.org"}"#),
        r#"<email>,<email> <<email>>;<<email>> {"to":"<email>","cc":"<email>"}"#
    );
}

#[test]
fn an_address_outside_ascii_is_replaced_whole() {
    let mut r = plain();
    assert_eq!(
        r.text("renée@example.fr and user@münchen.de"),
        "<email> and <email>"
    );
}

/// In prose a user name can be a common word, and the owner's words stay as they are.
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

/// A shell prompt prints the first label of a longer name.
#[test]
fn the_hostname_is_a_whole_word() {
    let mut r = plain();
    assert_eq!(
        r.text("log_box.txt boxes Box box.example.net box ébox"),
        "log_<host>.txt boxes Box <host> <host> é<host>"
    );
    assert_eq!(counted(&r)[HOST], 4);
}

/// The hostname was once replaced first. It cut an address in two and left a person's name, and it
/// cut a term so that the rest was printed.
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

/// A term is a name and no pattern. It cannot damage a placeholder.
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

/// A client's directory is the natural thing to hide, and its path begins with the home. The home
/// was replaced first and the term never matched. A term with the checkout or an address in it had
/// the same trouble.
#[test]
fn a_term_can_hold_a_path_or_an_address() {
    for (term, text, expected) in [
        (
            "/h/alice/clients/zed",
            "in /h/alice/clients/zed/x",
            "in <redacted>/x",
        ),
        (
            "~/clients/zed",
            "in /h/alice/clients/zed or ~/clients/zed",
            "in <redacted> or <redacted>",
        ),
        (
            "/r/proj/zed",
            "in /r/proj/zed/x and /r/proj/y",
            "in <redacted>/x and <project>/y",
        ),
        ("/home/bob/zed", "in /home/bob/zed/x", "in <redacted>/x"),
        ("/srv/alice/zed", "in /srv/alice/zed/x", "in <redacted>/x"),
        ("Zed <zed@x.org>", "from Zed <zed@x.org>", "from <redacted>"),
    ] {
        let mut r = redaction(Config {
            terms: vec![term.to_string()],
            ..Config::default()
        });
        assert_eq!(r.text(text), expected, "{term}");
    }
    let mut windows = Redaction::new(
        &[],
        &one(r"C:\h\alice"),
        None,
        None,
        Config {
            terms: vec!["~/clients/zed".to_string()],
            ..Config::default()
        },
    );
    assert_eq!(windows.text(r"C:\h\alice\clients\zed\x"), r"<redacted>\x");
}

/// A call's input is printed as JSON. A path on the second line of a command follows a backslash and
/// an `n`, and a Windows path has each backslash twice. Quoted text that is not JSON is read as it
/// stands, and nothing is rewritten where nothing is replaced.
#[test]
fn a_path_behind_an_escape_is_replaced() {
    let mut r = redaction(Config {
        terms: vec![r"D:\acme".to_string()],
        ..Config::default()
    });
    assert_eq!(
        r.text(r#"Bash {"command":"ls\n/home/bob/z\n\t/r/proj/x\nbox\n/h/alice"}"#),
        r#"Bash {"command":"ls\n<home>/z\n\t<project>/x\n<host>\n~"}"#
    );
    assert_eq!(
        r.text(r#"Read {"file_path":"C:\\Users\\bob\\b", "in":"D:\\Acme\\x"}"#),
        r#"Read {"file_path":"<home>\\b", "in":"<redacted>\\x"}"#
    );
    // JSON inside JSON, as when a command sends some.
    assert_eq!(
        r.text(r#"{"command":"echo '{\"a\":\"b\\n/home/bob/z\"}'"}"#),
        r#"{"command":"echo '{\"a\":\"b\\n<home>/z\"}'"}"#
    );
    assert_eq!(counted(&r), [1, 0, 1, 3, 0, 0, 1, 1]);
    assert_eq!(r.text(r#"in "C:\Users\bob\x""#), r#"in "<home>\x""#);
    let kept = r#"{"a":"\u00e9\n\/x"} and "\d+\n""#;
    assert_eq!(r.text(kept), kept);
}

/// A slash command such as `/clear` is no path. A system path stays without the opt-in.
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

/// An employer's directory is often in a variable, a list or the address of a file. A web address
/// and a relative path stay.
#[test]
fn the_opt_in_finds_a_path_behind_a_separator() {
    let mut on = redaction(Config {
        paths_outside_project: true,
        ..Config::default()
    });
    for (text, expected) in [
        ("PATH=/opt/acme x", "PATH=<outside the project> x"),
        ("a:/opt/acme", "a:<outside the project>"),
        ("a,/opt/acme", "a,<outside the project>"),
        ("file:///opt/acme/x", "file://<outside the project>"),
        ("C:/work/acme/x", "C:<outside the project>"),
        (
            "PATH=/r/proj/a:/opt/acme",
            "PATH=<project>/a:<outside the project>",
        ),
        (
            "https://x.org/a/b and ../acme/x",
            "https://x.org/a/b and ../acme/x",
        ),
    ] {
        assert_eq!(on.text(text), expected);
    }
}

/// The home of one user was once found and the next one printed, since the name ran on to the next
/// separator.
#[test]
fn homes_side_by_side_are_all_replaced() {
    let mut r = plain();
    assert_eq!(
        r.text("/home/bob:/home/carol/bin /home/bob,/home/carol -v /home/bob:/data/x"),
        "<home>:<home>/bin <home>,<home> -v <home>:/data/x"
    );
}

/// A path can directly follow an option, a colour or an escape in a string that is no JSON.
#[test]
fn a_path_glued_to_something_else_is_replaced() {
    let mut r = plain();
    assert_eq!(
        r.text("cc -I/home/bob/x -L/h/alice/y \u{1b}[35m/home/bob/z 'a\\n/r/proj/b' file://localhost/home/bob"),
        "cc -I<home>/x -L~/y \u{1b}[35m<home>/z 'a\\n<project>/b' file://localhost<home>"
    );
}

/// A session started in a scratchpad gets a directory name that holds the encoded home in its
/// middle.
#[test]
fn an_encoded_path_inside_another_is_replaced() {
    let mut r = redaction(Config {
        terms: vec!["~/clients/zed".to_string()],
        ..Config::default()
    });
    assert_eq!(
        r.text("-tmp-claude-1000--h-alice-dev-x -tmp--r-proj projects/-h-alice-clients-zed/a"),
        "-tmp-claude-1000-~-dev-x -tmp-<project> projects/<redacted>/a"
    );
}

/// The shorter term was replaced first and left the rest of the longer one.
#[test]
fn terms_that_overlap_leave_nothing_behind() {
    let mut r = redaction(Config {
        terms: ["acme", "acme corp", "corp inc"].map(String::from).to_vec(),
        ..Config::default()
    });
    assert_eq!(
        r.text("acme corp, Acme Corp Inc, acme"),
        "<redacted>, <redacted>, <redacted>"
    );
}

/// A path often ends a sentence. `/h/alice.bak` is another directory.
#[test]
fn a_full_stop_ends_a_path() {
    let mut r = plain();
    assert_eq!(
        r.text(
            "In /h/alice. In /r/proj. (See /tmp/alice.) Or /h/alice... /h/alice.bak /r/proj.old/x"
        ),
        "In ~. In <project>. (See /tmp/<user>.) Or ~... /h/alice.bak /r/proj.old/x"
    );
}

/// A path into the transcript directory was once replaced in two pieces.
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

/// The escapes of JSON would hide a Windows path.
#[test]
fn a_json_value_is_redacted_before_it_is_serialised() {
    let mut r = plain();
    let value = r.value(json!({"text": "C:\\Users\\bob\\notes", "list": ["/h/alice"]}));
    assert_eq!(
        value.to_string(),
        r#"{"list":["~"],"text":"<home>\\notes"}"#
    );
}

/// A slip in the file has to stop the run. Printed with a warning, the term would be in the output
/// already. The message must not quote the key, which can be the term.
#[test]
fn the_file_takes_its_keys_and_refuses_what_it_cannot_read() {
    assert_eq!(
        parse_config("terms = [\"a \"]\npaths-outside-project = true\n"),
        Ok(Config {
            terms: vec!["a".to_string()],
            paths_outside_project: true,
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
        ("term = [\"acme\"]", "a key this version does not know"),
        ("Terms = [\"acme\"]", "a key this version does not know"),
        (
            "[redact]\nterms = [\"acme\"]",
            "a key this version does not know",
        ),
        ("acme = true", "a key this version does not know"),
    ] {
        let err = parse_config(text).expect_err(text);
        assert!(err.contains(says), "{text}: {err}");
        assert!(!err.contains("acme"), "{text}: {err}");
    }
}
