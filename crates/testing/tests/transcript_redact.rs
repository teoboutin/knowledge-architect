//! `klarch transcript show --redact`, run as a caller runs it, over transcripts each test writes,
//! per `design@transcript@show-redacts-private-data`.
//!
//! Each test runs in a copy of a mock project under `path@testing@tests/projects/`, as the tests of
//! `path@testing@tests/transcript.rs` do, with the transcripts written outside it.

mod links;
mod support;
mod transcript_fixtures;

use links::link_dir;
use std::path::{Path, PathBuf};
use std::process::Command;
use support::{klarch, run_with_env, Sandbox};
use transcript_fixtures::{harness_root, printed_lines, transcript, transcript_dir};

// ---- `show --redact` -------------------------------------------------------------------------
//
// Every run of `--redact` sets `XDG_CONFIG_HOME` and `APPDATA` to directories of its own, under
// its sandbox, a `klarch-` guard, and `HOME` too, but in the runs that test an unset or an empty
// one, so no test reads the machine's `redact.toml` or home; and `USER` and `USERNAME` to a name
// of its own. The runs of the golden comparison, without `--redact`, read neither.

/// The user name every run of `--redact` gives.
const REDACT_USER: &str = "klarchuser";

/// The session every fixture of `--redact` writes.
const REDACT_ID: &str = "d0d0d0d0-0000-0000-0000-000000000080";

/// A text as it sits inside a JSON string.
fn json_text(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

/// A path spelled as the transcript writes it, with no verbatim prefix.
fn spelled(path: &Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
}

/// The harness's encoded form of a path: each character that is no ASCII letter or digit as `-`.
fn encoded(path: &str) -> String {
    path.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// The machine's hostname, read by the function the binary reads it with.
fn machine_hostname() -> String {
    gethostname::gethostname().to_string_lossy().into_owned()
}

/// A copy of the mock `core` with a transcript directory, a home and a configuration directory of
/// its own, outside the copy.
struct Redacting {
    sandbox: Sandbox,
    config: PathBuf,
    home: PathBuf,
    xdg: PathBuf,
    appdata: PathBuf,
}

impl Redacting {
    fn new(tag: &str) -> Redacting {
        let sandbox = Sandbox::new(&format!("transcript-{tag}"), "core");
        let config = sandbox.outside("config");
        let home = sandbox.outside("home");
        let xdg = sandbox.outside("xdg");
        let appdata = sandbox.outside("appdata");
        for dir in [&config, &home, &xdg, &appdata] {
            std::fs::create_dir_all(dir).expect("a directory");
        }
        Redacting {
            sandbox,
            config,
            home,
            xdg,
            appdata,
        }
    }

    /// The home, as `HOME` names it.
    fn home(&self) -> String {
        spelled(&self.home)
    }

    /// Write `text` at `rel` under the transcript directory, `{{root}}` and `{{home}}` replaced by
    /// the copy's root and the home, each in the text of a JSON string.
    fn write(&self, rel: &str, text: &str) {
        let path = self.config.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        let text = text
            .replace("{{root}}", &harness_root(&self.sandbox))
            .replace("{{home}}", &json_text(&self.home()));
        std::fs::write(path, text).expect("a file");
    }

    /// The session `REDACT_ID` under `projects/<dir>/`, one owner's line per text, the texts in
    /// JSON's escapes already, `{{root}}` and `{{home}}` replaced.
    fn session(&self, dir: &str, texts: &[&str]) {
        let mut lines = String::new();
        let mut parent = "null".to_string();
        for (n, text) in (1..).zip(texts) {
            lines += &format!(
                r#"{{"type":"user","uuid":"r{n}","parentUuid":{parent},"sessionId":"{REDACT_ID}","timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316","origin":{{"kind":"human"}},"message":{{"role":"user","content":"{text}"}}}}"#
            );
            lines.push('\n');
            parent = format!("\"r{n}\"");
        }
        self.write(&format!("projects/{dir}/{REDACT_ID}.jsonl"), &lines);
    }

    /// `redact.toml`, where `XDG_CONFIG_HOME` and `APPDATA` each name it.
    fn redact_toml(&self, text: &str) {
        for base in [&self.xdg, &self.appdata] {
            let dir = base.join("knowledge-architect");
            std::fs::create_dir_all(&dir).expect("a directory");
            std::fs::write(dir.join("redact.toml"), text).expect("the file");
        }
    }

    /// One `transcript show d0d0d0d0` with `args`, from `dir`.
    fn show_in(&self, dir: &Path, args: &[&str]) -> (String, String, i32) {
        let mut all = vec!["d0d0d0d0"];
        all.extend_from_slice(args);
        self.show_handle_in(dir, &all)
    }

    /// One `transcript show` with `args`, the handle first, from `dir`.
    fn show_handle_in(&self, dir: &Path, args: &[&str]) -> (String, String, i32) {
        let mut all = vec!["transcript", "show"];
        all.extend_from_slice(args);
        run_with_env(
            dir,
            &all,
            &[
                ("CLAUDE_CONFIG_DIR", &self.config),
                ("HOME", &self.home),
                ("USERPROFILE", &self.home),
                ("XDG_CONFIG_HOME", &self.xdg),
                ("APPDATA", &self.appdata),
                ("USER", Path::new(REDACT_USER)),
                ("USERNAME", Path::new(REDACT_USER)),
            ],
        )
    }

    fn show(&self, args: &[&str]) -> (String, String, i32) {
        self.show_in(&self.sandbox.dir, args)
    }
}

/// The counts line of `--redact` with these counts, in the order of the rows.
fn counts_line(counts: [usize; 8]) -> String {
    let rows = [
        "project",
        "outside the project",
        "home",
        "other homes",
        "user",
        "email",
        "terms",
        "host",
    ];
    let named: Vec<String> = rows
        .iter()
        .zip(counts)
        .map(|(row, n)| format!("{row} {n}"))
        .collect();
    format!("# redacted: {}", named.join(", "))
}

/// The claim: each row of the mapping, over a line holding its input, prints its placeholder and
/// counts it, and the counts line is the last line; the hostname is the one the binary reads, a
/// system path is kept without the opt-in, the user name in prose is kept, and the checker's
/// references are no addresses. Mutations checked in `path@transcript@src/redact.rs`, with
/// `--build "cargo build -p knowledge-architect --bin klarch"`: in `Redaction::text`, the call of
/// `prefix` over the plain roots removed, and over the plain homes, and the hosts' loop made to run
/// over none; in `Redaction::from_env`, the user read from `USER` made `None`; and in `show` of
/// `path@transcript@src/command.rs`, the last `counts(r, args.json);` removed; each caught.
#[test]
fn transcript_redact_prints_each_row_s_placeholder_and_counts_it() {
    let host = machine_hostname();
    let r = Redacting::new("redact-rows");
    let host_line = format!("host {host} here");
    r.session(
        "-p",
        &[
            "root {{root}}/src/a.rs",
            "home {{home}}/notes.txt",
            "other /home/someone/x",
            "tmp /tmp/klarchuser/y and klarchuser in prose",
            &host_line,
            "mail a.person@example.org",
            "secret Klarch-Term",
            "system /usr/bin/grep",
            "refs `path@agent-skills@CLAUDE.md` and `skill@knowledge-architect-design`",
        ],
    );
    r.redact_toml("terms = [\"klarch-term\"]\n");
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for expected in [
        "root <project>/src/a.rs",
        "home ~/notes.txt",
        "other <home>/x",
        "tmp /tmp/<user>/y and klarchuser in prose",
        "host <host> here",
        "mail <email>",
        "secret <redacted>",
        "system /usr/bin/grep",
        "refs `path@agent-skills@CLAUDE.md` and `skill@knowledge-architect-design`",
    ] {
        assert!(
            stdout.lines().any(|l| l == expected),
            "{expected}:\n{stdout}"
        );
    }
    assert!(!stdout.contains(&host), "{host}:\n{stdout}");
    assert_eq!(
        stdout.lines().last(),
        Some(counts_line([1, 0, 1, 1, 1, 1, 1, 1]).as_str()),
        "{stdout}"
    );
}

/// The claim: under the opt-in, a system path, a path under the home directory and another user's
/// home each print `<outside the project>`, counted under that row alone, while `/clear` and a lone
/// `/` print unchanged and a path under the project prints `<project>`. The rule's logic carries
/// its mutations in the unit test `the_opt_in_writes_every_path_outside_the_project` of
/// `path@transcript@src/redact.rs`; this test is a regression guard of the file's key reaching it.
#[test]
fn transcript_redact_the_opt_in_writes_the_paths_outside_the_project() {
    let r = Redacting::new("redact-outside");
    r.session(
        "-p",
        &[
            "a /usr/bin/grep",
            "b {{home}}/x/y",
            "c /home/someone/x",
            "d /clear",
            "e a lone / here",
            "f {{root}}/src/a.rs",
        ],
    );
    r.redact_toml("paths-outside-project = true\n");
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for expected in [
        "a <outside the project>",
        "b <outside the project>",
        "c <outside the project>",
        "d /clear",
        "e a lone / here",
        "f <project>/src/a.rs",
    ] {
        assert!(
            stdout.lines().any(|l| l == expected),
            "{expected}:\n{stdout}"
        );
    }
    assert_eq!(
        stdout.lines().last(),
        Some(counts_line([1, 3, 0, 0, 0, 0, 0, 0]).as_str()),
        "{stdout}"
    );
}

/// The claim: a home reached by a symbolic link, made by `link_dir`, is matched as written and as
/// the directory it reaches, and in its encoded form, the `-` after it kept; the root is matched in
/// its encoded form. Mutation checked in `Redaction::from_env` of
/// `path@transcript@src/redact.rs`: the home's `home.canonicalize().ok().as_deref()` made `None`;
/// caught. The binary is handed the project's root as the working directory's physical path, so a
/// root's canonical form is tested in the unit test `a_canonical_form_is_matched_too`.
#[test]
fn transcript_redact_a_home_through_a_link_and_the_encoded_forms() {
    let r = Redacting::new("redact-link");
    let real = r.sandbox.outside("realhome");
    std::fs::create_dir_all(&real).expect("a directory");
    std::fs::remove_dir(&r.home).expect("the home's place is empty");
    link_dir(&real, &r.home);
    let reached = spelled(&real.canonicalize().expect("it exists"));
    let root = spelled(&r.sandbox.dir.canonicalize().expect("it exists"));
    let reached_line = format!("reached {}/a", json_text(&reached));
    let encoded_home = format!("enc projects/{}-dev-other/x", encoded(&reached));
    let encoded_root = format!("encroot projects/{}/x", encoded(&root));
    r.session(
        "-p",
        &[
            "written {{home}}/b",
            &reached_line,
            &encoded_home,
            &encoded_root,
        ],
    );
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for expected in [
        "written ~/b",
        "reached ~/a",
        "enc projects/~-dev-other/x",
        "encroot projects/<project>/x",
    ] {
        assert!(
            stdout.lines().any(|l| l == expected),
            "{expected}:\n{stdout}"
        );
    }
}

/// The claim: from a linked worktree, the main checkout's root prints `<project>`, with and
/// without `--all-projects`. Mutation checked in `show` of `path@transcript@src/command.rs`:
/// `roots.extend(knowledge_architect_git::main_worktree_path(root));` removed; caught.
#[test]
fn transcript_redact_the_main_checkout_s_root_is_the_project() {
    let r = Redacting::new("redact-worktree");
    r.sandbox.git(&["commit", "-q", "-m", "the mock"]);
    r.sandbox
        .git(&["worktree", "add", "-q", "--detach", "linked"]);
    r.session("-p", &["main {{root}}/src"]);
    let worktree = r.sandbox.path("linked");
    for args in [&["--redact"][..], &["--redact", "--all-projects"][..]] {
        let (stdout, stderr, code) = r.show_in(&worktree, args);
        assert_eq!(code, 0, "{args:?}: {stdout}{stderr}");
        assert!(
            stdout.lines().any(|l| l == "main <project>/src"),
            "{args:?}: {stdout}"
        );
    }
}

/// The claim: `--from TEXT` and `--to TEXT` find a line by words the redaction replaces. A
/// regression guard: `start` and `end` read the entries, which the redaction never changes, so no
/// one-site mutation makes them read the redacted text.
#[test]
fn transcript_redact_from_and_to_match_the_raw_text() {
    let r = Redacting::new("redact-from-to");
    r.session(
        "-p",
        &[
            "before",
            "start at {{home}}/begin",
            "middle",
            "end at {{home}}/stop",
            "after",
        ],
    );
    let home = r.home();
    let from = format!("{home}/begin");
    let to = format!("{home}/stop");
    let (stdout, stderr, code) = r.show(&["--redact", "--from", &from, "--to", &to]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(printed_lines(&stdout), ["[L2", "[L3", "[L4"], "{stdout}");
    assert!(
        stdout.contains("start at ~/begin") && stdout.contains("end at ~/stop"),
        "{stdout}"
    );
}

/// The claim: a missing `redact.toml` reads as no terms and no opt-in, a regression guard; a key
/// the binary does not know prints a header line naming it, before the request to report what the
/// header does not recognise, and the run goes on. Mutation checked in `header` of
/// `path@transcript@src/command.rs`: `- usize::from(inventory.has_gap())` removed, the line then
/// after the request; caught.
#[test]
fn transcript_redact_a_missing_file_and_an_unknown_key() {
    let r = Redacting::new("redact-missing");
    r.session("-p", &["secret Klarch-Term at /usr/bin/grep"]);
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains("secret Klarch-Term at /usr/bin/grep"),
        "{stdout}"
    );
    assert_eq!(
        stdout.lines().last(),
        Some(counts_line([0; 8]).as_str()),
        "{stdout}"
    );

    let r = Redacting::new("redact-unknown-key");
    r.session("-p", &["words"]);
    let session = r.config.join(format!("projects/-p/{REDACT_ID}.jsonl"));
    let mut text = std::fs::read_to_string(&session).expect("the session");
    text += r#"{"type":"mystery"}"#;
    text.push('\n');
    std::fs::write(&session, text).expect("the session");
    r.redact_toml("later-key = 1\nterms = [\"words\"]\n");
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let header: Vec<&str> = stdout.lines().take_while(|l| l.starts_with("# ")).collect();
    let n = header.len();
    assert!(n >= 3, "{stdout}");
    assert_eq!(
        header[n - 3],
        "# redact.toml: the key \"later-key\" is ignored by this version of the binary",
        "{stdout}"
    );
    assert!(
        header[n - 2].contains("is a gap of this command"),
        "{stdout}"
    );
    assert!(header[n - 1].starts_with("# session "), "{stdout}");
    assert!(stdout.contains("\n<redacted>\n"), "{stdout}");
}

/// The claim: a `redact.toml` that is no TOML, a key of the wrong type, an empty term and a term of
/// whitespace alone each exit 2 naming the problem, with nothing on stdout; so do `HOME` unset and
/// empty, naming it. The refusals' logic carries its mutations in the unit test
/// `the_file_takes_its_keys_and_refuses_what_it_cannot_read`; this test is a regression guard of
/// the refusal coming before any output, the redaction being built first in `show`.
#[test]
fn transcript_redact_refuses_what_it_cannot_read_before_any_output() {
    let r = Redacting::new("redact-refused");
    r.session("-p", &["words"]);
    for (text, says) in [
        ("terms = [", "no valid TOML"),
        ("terms = 1", "`terms` is a list of strings"),
        ("terms = [\"\"]", "empty or whitespace alone"),
        ("terms = [\"  \"]", "empty or whitespace alone"),
    ] {
        r.redact_toml(text);
        let (stdout, stderr, code) = r.show(&["--redact"]);
        assert_eq!(code, 2, "{text}: {stdout}{stderr}");
        assert!(stdout.is_empty(), "{text}: {stdout}");
        assert!(stderr.contains(says), "{text}: {stderr}");
    }
    std::fs::remove_dir_all(r.xdg.join("knowledge-architect")).expect("the file's directory");
    std::fs::remove_dir_all(r.appdata.join("knowledge-architect")).expect("the file's directory");
    let run = |home: Option<&Path>| {
        let mut command = Command::new(klarch());
        command
            .args(["transcript", "show", "d0d0d0d0", "--redact"])
            .current_dir(&r.sandbox.dir)
            .env("CLAUDE_CONFIG_DIR", &r.config)
            .env("XDG_CONFIG_HOME", &r.xdg)
            .env("APPDATA", &r.appdata)
            .env("USER", REDACT_USER)
            .env("USERNAME", REDACT_USER)
            .env_remove("USERPROFILE");
        match home {
            Some(home) => command.env("HOME", home),
            None => command.env_remove("HOME"),
        };
        let out = command.output().expect("the binary runs");
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            out.status.code().unwrap_or(-1),
        )
    };
    for home in [None, Some(Path::new(""))] {
        let (stdout, stderr, code) = run(home);
        assert_eq!(code, 2, "{home:?}: {stdout}{stderr}");
        assert!(stdout.is_empty(), "{home:?}: {stdout}");
        assert!(
            stderr.contains("HOME")
                && stderr.contains(" set, so the home directory cannot be redacted"),
            "{home:?}: {stderr}"
        );
    }
}

/// The golden outputs of `show` over the case `labels`, taken with the binary before `--redact`
/// existed, with the paths of the transcript directory spelled with the system's separator.
fn golden(name: &str, json: bool) -> String {
    let text = std::fs::read_to_string(transcript_dir().join("tests/golden").join(name))
        .expect("a golden output");
    let separator = if json {
        std::path::MAIN_SEPARATOR_STR.replace('\\', "\\\\")
    } else {
        std::path::MAIN_SEPARATOR_STR.to_string()
    };
    [
        "-proj/eeeeeeee-0000-0000-0000-000000000005/subagents/workflows/wf_1/agent-f00dcafe0002.jsonl",
        "-proj/eeeeeeee-0000-0000-0000-000000000005/subagents/agent-f00dcafe0001.jsonl",
        "-proj/eeeeeeee-0000-0000-0000-000000000005.jsonl",
    ]
    .iter()
    .fold(text, |text, path| {
        text.replace(path, &path.replace('/', &separator))
    })
}

/// The claim: plain and JSON output with children and tools, and full text,
/// match the captured fixtures including tool evidence on JSON rows. The run with the subagents and the tools reaches every print site a plain run
/// reaches, so no plain run is compared. Mutation checked in `emit` of
/// `path@transcript@src/command.rs`: the arm `None =>` printing a space after the line; caught.
#[test]
fn transcript_without_redact_show_prints_what_it_printed() {
    for (n, (args, name, json)) in [
        (
            &["--subagents", "--tools"][..],
            "show-labels-subagents-tools.txt",
            false,
        ),
        (
            &["--subagents", "--tools", "--json"][..],
            "show-labels-subagents-tools-json.txt",
            true,
        ),
        (&["--full"][..], "show-labels-full.txt", false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut all = vec!["show", "eeeeeeee"];
        all.extend_from_slice(args);
        let (stdout, stderr, _) = transcript("labels", &format!("golden-{n}"), &all);
        assert_eq!(stdout, golden(name, json), "{args:?}: {stderr}");
    }
}

/// The claim: the whole output of `show --redact --subagents`, over a fixture whose header, lines,
/// subagent's name and session's file name all hold the home directory, holds it nowhere, in text
/// and in `--json`, plain and encoded, the first lines of a text above 40 lines, which `show` cuts,
/// included; in `--json`, another user's Windows home, `C:\Users\someone\notes`, whose
/// backslashes the serialisation escapes, is replaced; the counts line is the last line in text,
/// and the last object, one key per row, in `--json`. Mutations checked in
/// `path@transcript@src/command.rs`: in `header`, `emit(r, &text)` made `outln!("{text}")`; in
/// `print_entry`, `emit(r, &e.text)` made `outln!("{}", e.text)`, and `emit(r, line)` of a cut
/// text's first lines made `outln!("{line}")`; in `show`, the subagent's title `emit(r, &title)`
/// made `outln!("{title}")`, and the session's title the same; in `emit_value`, the redaction
/// removed; each caught.
#[test]
fn transcript_redact_holds_the_home_nowhere_in_the_whole_output() {
    let r = Redacting::new("redact-whole");
    let dir = format!("{}-proj", encoded(&r.home()));
    let id = REDACT_ID;
    let chain = |uuid: &str, parent: &str, rest: &str| {
        format!(
            r#"{{"uuid":"{uuid}","parentUuid":{parent},"sessionId":"{id}","timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316",{rest}}}"#
        ) + "\n"
    };
    let session = [
        chain(
            "w1",
            "null",
            r#""type":"user","origin":{"kind":"human"},"message":{"role":"user","content":"see {{home}}/a and C:\\Users\\someone\\notes"}"#,
        ),
        chain(
            "w2",
            r#""w1""#,
            r#""type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"wrote {{home}}/b"},{"type":"tool_use","id":"u1","name":"Agent","input":{}}]}"#,
        ),
        chain(
            "w3",
            r#""w2""#,
            r#""type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u1","content":"head\n... (truncated 10 chars, full result in {{home}}/t.output)"}]},"toolUseResult":{}"#,
        ),
        chain(
            "w4",
            r#""w3""#,
            r#""type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"u2","name":"Bash","input":{}}]}"#,
        ),
        chain(
            "w5",
            r#""w4""#,
            &format!(
                r#""type":"user","message":{{"role":"user","content":[{{"type":"tool_result","tool_use_id":"u2","content":"listed {{{{home}}}}/long{}"}}]}},"toolUseResult":{{}}"#,
                "\\nline".repeat(45)
            ),
        ),
    ]
    .concat();
    r.write(&format!("projects/{dir}/{id}.jsonl"), &session);
    r.write(
        &format!("projects/{dir}/{id}/subagents/agent-0000000c.jsonl"),
        &(format!(
            r#"{{"type":"user","uuid":"s1","parentUuid":null,"sessionId":"{id}","isSidechain":true,"timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316","message":{{"role":"user","content":"the brief at {{{{home}}}}/c"}}}}"#
        ) + "\n"),
    );
    r.write(
        &format!("projects/{dir}/{id}/subagents/agent-0000000c.meta.json"),
        r#"{"agentType": "general-purpose", "description": "reads {{home}}/d", "toolUseId": "u1"}"#,
    );
    let home = r.home();
    let canonical = spelled(&r.home.canonicalize().expect("it exists"));
    let forbidden = [
        home.clone(),
        canonical.clone(),
        encoded(&home),
        encoded(&canonical),
        json_text(&home),
        json_text(&canonical),
        "someone".to_string(),
    ];
    let (raw, _, _) = r.show(&["--subagents", "--tools"]);
    assert!(
        raw.contains(&home) && raw.contains(&encoded(&home)),
        "the fixture holds the home:\n{raw}"
    );
    assert!(raw.contains("# cut by the harness"), "{raw}");
    assert!(raw.contains("# subagent "), "{raw}");
    assert!(raw.contains("lines omitted"), "{raw}");
    let (stdout, stderr, code) = r.show(&["--redact", "--subagents", "--tools"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for f in &forbidden {
        assert!(!stdout.contains(f.as_str()), "{f}:\n{stdout}");
    }
    assert!(
        stdout.contains("the whole in ~/t.output")
            && stdout.contains("reads ~/d")
            && stdout.contains("listed ~/long"),
        "{stdout}"
    );
    assert!(
        stdout
            .lines()
            .last()
            .is_some_and(|l| l.starts_with("# redacted: project 0, outside the project 0, home ")),
        "{stdout}"
    );
    let (stdout, stderr, code) = r.show(&["--redact", "--subagents", "--tools", "--json"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for f in &forbidden {
        assert!(!stdout.contains(f.as_str()), "{f}:\n{stdout}");
    }
    assert!(stdout.contains(r#"<home>\\notes"#), "{stdout}");
    let last = stdout.lines().last().expect("a line");
    assert!(last.starts_with(r#"{"redacted":{"#), "{stdout}");
    assert_eq!(last.matches(':').count(), 9, "one key per row: {last}");
}

/// The claim: the `no-line` and `no-session` messages are redacted, in text and in `--json`, and
/// the counts line is the last line after each, the message just before it. Mutations checked in
/// `path@transcript@src/command.rs`: `counts(r, json);` removed from `no_line`, and
/// `counts(r, args.json);` removed after the `no-session` message in `show`; in `no_line`,
/// `emit(r, message)` made `outln!("{message}")`, and `emit_value(r, json!(...))` made
/// `outln!("{}", json!(...))`; in `show`, the same two for the `no-session` message; each caught.
/// The text looked for holds a backslash, which a message quoting it with `{:?}` writes `\\`
/// before the redaction reads it, so that on Windows the home's row would not match: the test
/// fails with `{text:?}` restored in the `--from` message, and with `{arg:?}` in the
/// `no-session` one.
#[test]
fn transcript_redact_refusal_messages_are_redacted_and_counted() {
    let r = Redacting::new("redact-no-line");
    r.session("-p", &["words"]);
    let home = r.home();
    let missing = format!("{home}/no\\where");
    for (args, says) in [
        (
            vec!["d0d0d0d0", "--from", missing.as_str()],
            "no line the owner typed in d0d0d0d0 contains \"~/no\\where\"",
        ),
        (
            vec![missing.as_str()],
            "no session is named \"~/no\\where\"",
        ),
    ] {
        let (stdout, stderr, code) =
            r.show_handle_in(&r.sandbox.dir, &[&args[..], &["--redact"]].concat());
        assert_eq!(code, 1, "{args:?}: {stdout}{stderr}");
        assert!(!stdout.contains(&home), "{args:?}: {stdout}");
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(
            lines.last(),
            Some(&counts_line([0, 0, 1, 0, 0, 0, 0, 0]).as_str()),
            "{args:?}: {stdout}"
        );
        assert_eq!(lines[lines.len() - 2], says, "{args:?}: {stdout}");
        let (stdout, stderr, code) = r.show_handle_in(
            &r.sandbox.dir,
            &[&args[..], &["--redact", "--json"]].concat(),
        );
        assert_eq!(code, 1, "{args:?}: {stdout}{stderr}");
        assert!(!stdout.contains(&json_text(&home)), "{args:?}: {stdout}");
        let lines: Vec<&str> = stdout.lines().collect();
        assert!(
            lines[lines.len() - 2].contains(&json_text(says)),
            "{args:?}: {stdout}"
        );
        assert!(
            lines[lines.len() - 1].starts_with(r#"{"redacted":{"#),
            "{args:?}: {stdout}"
        );
    }
}

/// Configuration failures cannot disclose the malformed private term or
/// the path to the unreadable file before redaction is ready.
/// Mutations restore the TOML diagnostic and the configuration path.
#[test]
fn transcript_redact_setup_keeps_terms_and_paths_private() {
    let mut r = Redacting::new("redact-setup");
    r.session("-p", &["words"]);
    r.xdg.push("private-location");
    r.appdata.push("private-location");
    r.redact_toml("terms = [\"private-term\" INVALID]");
    let check = |problem: &str| {
        let (stdout, stderr, code) = r.show(&["--redact"]);
        assert_eq!(code, 2, "{stdout}{stderr}");
        assert!(stdout.is_empty(), "{stdout}");
        assert!(stderr.contains(problem), "{stderr}");
        assert!(!stderr.contains("private-term"), "{stderr}");
        assert!(!stderr.contains("private-location"), "{stderr}");
    };
    check("no valid TOML");
    for base in [&r.xdg, &r.appdata] {
        let path = base.join("knowledge-architect/redact.toml");
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
    }
    check("cannot read redact.toml");
    // A dangling configuration link names a file the owner meant to
    // use. Dropping the metadata check would proceed with no terms.
    #[cfg(unix)]
    {
        let path = r.xdg.join("knowledge-architect/redact.toml");
        std::fs::remove_dir(&path).unwrap();
        std::os::unix::fs::symlink("missing", path).unwrap();
        check("cannot read redact.toml");
    }
}

/// An error opening the transcript directory must honor configured
/// private terms. The control confirms the diagnostic contains the term
/// when requested without redaction.
/// Mutation probe bypasses the command error redaction.
#[test]
fn transcript_redact_protects_transcript_directory_errors() {
    let mut r = Redacting::new("redact-directory");
    r.config.push("private-transcript-location");
    r.redact_toml("terms = [\"private-transcript-location\"]");
    let (_, stderr, code) = r.show(&[]);
    assert_eq!(code, 2, "{stderr}");
    assert!(stderr.contains("private-transcript-location"), "{stderr}");
    let (stdout, stderr, code) = r.show(&["--redact"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stdout.is_empty(), "{stdout}");
    assert!(!stderr.is_empty(), "missing error");
    assert!(!stderr.contains("private-transcript-location"), "{stderr}");
}

/// Only the selected session's persisted result is named. Its preview
/// needs --tools, its notice does not. Redaction covers both and the tool id.
/// Mutation probes ignore the session in the path and suppress the notice.
#[test]
fn persisted_preview() {
    let r = Redacting::new("redact-preview");
    let id = REDACT_ID;
    let mut records = String::new();
    for (n, session) in [id, "elsewhere"].iter().enumerate() {
        let text=format!("<persisted-output>\\nOutput too large (35.2KB). Full output saved to: {{{{home}}}}/{session}/tool-results/log.txt\\n\\nPreview (first 2KB):\\nretained preview\\n</persisted-output>");
        records += &format!(
            r#"{{"type":"user","uuid":"p{n}","sessionId":"{id}","parentUuid":null,"cwd":"{{{{root}}}}","message":{{"content":[{{"type":"tool_result","tool_use_id":"{{{{home}}}}/token","content":"{text}"}}]}}}}"#
        );
        records.push('\n');
    }
    r.write(&format!("projects/-p/{id}.jsonl"), &records);
    let (hidden, _, _) = r.show(&[]);
    assert_eq!(
        hidden.matches("# cut by the harness").count(),
        1,
        "{hidden}"
    );
    assert!(hidden.contains("35.2KB") && hidden.contains("tool-results/log.txt"));
    assert!(!hidden.contains("retained preview") && !hidden.contains("possible cut"));
    let (other, _, _) = r.show_handle_in(&r.sandbox.dir, &["d0d0d0d0#2", "--tools"]);
    assert!(
        other.contains("# possible cut") && !other.contains("# cut by the harness"),
        "{other}"
    );
    let (shown, _, code) = r.show(&["--tools", "--redact", "--json"]);
    assert_eq!(code, 0, "{shown}");
    assert!(
        shown.contains("retained preview")
            && shown.contains(&format!("~/{id}/tool-results/log.txt")),
        "{shown}"
    );
    assert!(
        shown.contains("~/token") && !shown.contains(&json_text(&r.home())),
        "{shown}"
    );
}

/// Matching and redaction cover separate linked roots, command
/// outcomes and damaged input. Mutation probe limits redaction roots
/// to the current checkout. Dropping verified temporary-directory aliases
/// exposes the alternate path even when Git recorded the canonical one.
#[test]
fn codex_linked_redaction() {
    let r = Redacting::new("codex-linked");
    r.sandbox.git(&["commit", "-q", "-m", "fixture"]);
    let physical = r.sandbox.outside("physical");
    std::fs::create_dir(&physical).unwrap();
    let linked = physical.join("separate-linked-checkout");
    r.sandbox
        .git(&["worktree", "add", "--detach", linked.to_str().unwrap()]);
    // Git records the resolved path, but the client can record the path
    // under the original TMPDIR (as on macOS under /var/folders).
    let alias = r.sandbox.outside("temporary-alias");
    link_dir(&physical, &alias);
    let alternate = alias.join("separate-linked-checkout");
    let history=r#"{"type":"session_meta","payload":{"id":"codex-example","source":"cli","cwd":"@linked@"}}
{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","id":"one","content":[{"type":"text","text":"start private-marker"}]}}}
{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"CommandExecution","id":"cmd","cwd":"@linked@","command":["list","{{home}}/data","@alternate@"],"exit_code":1,"aggregated_output":"private-marker"}}}
{"private-marker":"@linked@""#.replace("@linked@",&json_text(&spelled(&linked))).replace("@alternate@", &json_text(&spelled(&alternate)));
    r.write("sessions/rollout-sample.jsonl", &history);
    r.redact_toml("terms = ['private-marker']");
    for json in [true, false] {
        let mut args = vec![
            "transcript",
            "show",
            "codex:codex-example",
            "--from",
            "start private-marker",
            "--redact",
            "--tools",
        ];
        if json {
            args.push("--json");
        }
        let (out, err, code) = run_with_env(
            &r.sandbox.dir,
            &args,
            &[
                ("TMPDIR", &alias),
                ("CODEX_HOME", &r.config),
                ("CLAUDE_CONFIG_DIR", &r.config),
                ("HOME", &r.home),
                ("USERPROFILE", &r.home),
                ("XDG_CONFIG_HOME", &r.xdg),
                ("APPDATA", &r.appdata),
            ],
        );
        assert_eq!(code, 0, "{out}{err}");
        for forbidden in ["private-marker", "separate-linked-checkout"] {
            assert!(
                !out.contains(forbidden) && !err.contains(forbidden),
                "{out}{err}"
            );
        }
        assert!(
            out.contains("<project>") && out.contains("~/data") && out.contains("exit_code 1"),
            "{out}"
        );
        if json {
            assert!(out.contains(r#""is_error":true"#));
        }
    }
}
