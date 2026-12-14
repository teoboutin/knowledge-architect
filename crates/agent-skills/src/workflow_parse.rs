//! The tests that run `node` on the saved workflows the installer writes: the parse check of every
//! one, and the test of the record search's briefs.
//!
//! The harness runs a saved workflow's body as an async function, so a top-level `return` and
//! `await` are legal there and a parser refuses them on the bare file. The parse check wraps the
//! installed text, its `%%` lines already removed by the build, in `async function body() {…}`,
//! with `export` removed from the start of each line, and hands it to `node --check` on stdin. Its
//! domain of validity: a syntax error, which node reports for that wrapped text. It runs no part of
//! the script, and it checks nothing the harness checks of `meta` beyond its parse.
//!
//! The test of the record search's workflow runs `briefs`, which builds each searcher's prompt,
//! on fixed `args`. The function is taken from the installed text, `{{command}}` replaced by a
//! command of the test's, and run under `node`. The script's body, which checks the `args`, calls
//! the harness's `agent` and `parallel` and names each searcher that returned nothing, never runs.
//!
//! Why `node` and not a JavaScript parser compiled into the test: a parser crate would run on every
//! machine, but it adds a large dev-dependency to every build of the suite, and it parses only,
//! where testing what a workflow computes needs an engine that runs the script. The cost taken
//! instead: a machine without `node` skips both, and `cargo x gates --ci`, which CI runs, fails them
//! there, per `design@gates@ci-flag-for-ci-only-requirements`.

#![expect(
    clippy::print_stderr,
    reason = "a test skipped for want of `node` says so on stderr, where `cargo test` shows it; no \
              command's exit code is at stake in a test"
)]

use std::io::Write;
use std::process::{Command, Stdio};

/// The variable the gates library's `--ci` sets in every gate's environment, spelled here as the
/// library spells it, per `design@gates@ci-flag-for-ci-only-requirements`: this crate depends on
/// no other. A test of xtask, `the_parse_test_reads_the_library_s_ci_variable`, reads this line and
/// fails where the two spellings differ.
const CI_VAR: &str = "KNOWLEDGE_ARCHITECT_CI";

/// The program the check runs.
const NODE: &str = "node";

/// The text `node --check` reads for one installed workflow.
fn wrapped(text: &str) -> String {
    let body: Vec<&str> = text
        .lines()
        .map(|l| l.strip_prefix("export ").unwrap_or(l))
        .collect();
    format!("async function body() {{\n{}\n}}\n", body.join("\n"))
}

/// What `<program> <args>` does with `input` on its stdin: `Ok` with its stdout when it exits 0,
/// `Err` with its stderr when it does not, and `None` when `program` cannot be started.
fn node_run(program: &str, args: &[&str], input: &str) -> Option<Result<String, String>> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    child
        .stdin
        .take()
        .expect("a piped stdin")
        .write_all(input.as_bytes())
        .expect("node reads the script");
    let out = child.wait_with_output().expect("node ran");
    Some(if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    })
}

/// What `<program> --check` says of `text` once wrapped: `Ok` when it parses, `Err` with its
/// message when it does not, and `None` when `program` cannot be started.
fn node_check(program: &str, text: &str) -> Option<Result<(), String>> {
    node_run(program, &["--check", "-"], &wrapped(text)).map(|r| r.map(|_| ()))
}

/// Whether this run requires `node`: the variable `--ci` sets. Read in this one place, the side
/// effect of the decision `checked` takes as an argument.
fn required() -> bool {
    std::env::var_os(CI_VAR).is_some()
}

/// What a run that skips prints, on its own stderr, which `cargo test` shows under `--nocapture`.
const SKIPPED: &str = "skipped: no `node` can be started, so no saved workflow was run";

/// The outcome of a check that needed `node`: `Ok(Some(_))` when it ran, `Ok(None)` when no
/// `node` could be started and the run does not require it, and `Err` when the run requires it,
/// so a CI runner without `node` fails the gate instead of passing it with nothing parsed.
fn checked<T>(outcome: Option<T>, required: bool) -> Result<Option<T>, &'static str> {
    match outcome {
        Some(result) => Ok(Some(result)),
        None if required => Err(
            "no `node` can be started, and `KNOWLEDGE_ARCHITECT_CI` is set, as `cargo x gates --ci` \
             sets it: the saved workflows must be run",
        ),
        None => Ok(None),
    }
}

/// The installed saved workflows, by install path and text.
fn workflows() -> Vec<(&'static str, &'static str)> {
    crate::FILES
        .iter()
        .filter(|(path, _)| path.starts_with(".claude/workflows/") && path.ends_with(".js"))
        .copied()
        .collect()
}

/// The claim: every saved workflow the installer writes parses, as the harness runs it. Without
/// `node`, a run is skipped with a notice, and a run under `cargo x gates --ci` fails, by
/// `checked`.
#[test]
fn every_installed_saved_workflow_parses() {
    let all = workflows();
    assert!(!all.is_empty(), "no saved workflow is installed");
    for (path, text) in all {
        match checked(node_check(NODE, text), required()) {
            Err(failure) => panic!("{failure}"),
            Ok(None) => return eprintln!("{SKIPPED}"),
            Ok(Some(Ok(()))) => {}
            Ok(Some(Err(message))) => panic!("{path} does not parse:\n{message}"),
        }
    }
}

/// The claim: every saved workflow parses with any command written in its place as the install
/// writes it, by [`crate::render`]: a command holding every printable ASCII character, U+2028
/// and U+2029, which the manifest accepts but for the backtick, parses; and the same command put in
/// unescaped fails, so the check reaches the placeholders. Mutation checked: in `command_for`, the
/// arm `'\u{2028}' => out.push_str("\\u2028"),` removed; caught.
#[test]
fn every_saved_workflow_parses_with_any_command_the_install_writes() {
    let hostile: String = (' '..='~').chain(['\u{2028}', '\u{2029}']).collect();
    for (path, text) in workflows() {
        assert!(text.contains("{{command}}"), "{path} renders no command");
        let rendered = crate::render(path, text, &hostile);
        match checked(node_check(NODE, &rendered), required()) {
            Err(failure) => panic!("{failure}"),
            Ok(None) => return eprintln!("{SKIPPED}"),
            Ok(Some(result)) => assert_eq!(result, Ok(()), "{path}"),
        }
        let raw = text.replace("{{command}}", &hostile);
        assert!(
            node_check(NODE, &raw).expect("node ran").is_err(),
            "{path} with the command unescaped"
        );
    }
}

/// The claim: the escape touches a saved workflow alone, and there writes each of the four
/// characters as its escape, so the script holds the command as declared, which a parse alone does
/// not show: `\]` parses as `]`. Mutation checked: in `command_for`, the backslash's arm removed;
/// caught.
#[test]
fn the_command_is_escaped_in_a_saved_workflow_alone() {
    let command = "a'b\\c\u{2028}d";
    assert_eq!(
        crate::command_for(".claude/skills/x/SKILL.md", command),
        command
    );
    assert_eq!(
        crate::command_for(".claude/workflows/x.js", command),
        "a\\'b\\\\c\\u2028d"
    );
    assert_eq!(
        crate::command_for(".claude/workflows/x.js", "cargo klarch"),
        "cargo klarch"
    );
}

/// The claim: the check discriminates. Each installed workflow with one stray `)` planted on a
/// line fails it, and the same text with a top-level `return`, legal in the harness, passes.
/// Mutation checked: in `node_run`, which `node_check` calls, `Some(if out.status.success() {` made
/// `Some(if true {`; caught.
#[test]
fn the_parse_check_fails_on_a_planted_syntax_error() {
    for (path, text) in workflows() {
        let passing = match checked(node_check(NODE, &format!("{text}\nreturn 1\n")), required()) {
            Err(failure) => panic!("{failure}"),
            Ok(None) => return eprintln!("{SKIPPED}"),
            Ok(Some(result)) => result,
        };
        assert_eq!(passing, Ok(()), "{path}");
        let planted = text.replacen('\n', "\n)\n", 1);
        assert!(
            node_check(NODE, &planted).expect("node ran").is_err(),
            "{path}"
        );
    }
}

/// The claim: where the program cannot be started, a run that requires it fails and any other is
/// skipped, and a program that ran gives its result through. Mutation checked: in `checked`,
/// `None if required =>` made `None if false =>`; caught.
#[test]
fn a_missing_node_fails_where_required_and_skips_otherwise() {
    let absent = "knowledge-architect-no-such-program";
    assert!(checked(node_check(absent, "x"), true).is_err());
    assert_eq!(checked(node_check(absent, "x"), false), Ok(None));
    assert_eq!(checked(Some(1), true), Ok(Some(1)));
}

/// The claim: the wrapping removes `export` at the start of a line only, and puts the text inside
/// an async function. Mutation checked: `.map(|l| l.strip_prefix("export ").unwrap_or(l))` made
/// `.map(|l| l)`; caught.
#[test]
fn the_wrapping_drops_export_and_encloses_the_body() {
    assert_eq!(
        wrapped("export const meta = 1\nconst exported = 'export x'"),
        "async function body() {\nconst meta = 1\nconst exported = 'export x'\n}\n"
    );
}

/// The installed text of the record search's workflow.
fn record_search() -> &'static str {
    workflows()
        .into_iter()
        .find(|(path, _)| *path == ".claude/workflows/knowledge-architect-record-search.js")
        .expect("the record search's workflow is installed")
        .1
}

/// The source of the top-level function `name` of `text`: from its line `function <name>(` to the
/// next line that is a lone `}`, both included. It panics where the script holds no such function,
/// so a reshaped function fails the test instead of leaving it to judge nothing.
fn function_source(text: &str, name: &str) -> String {
    let opening = format!("function {name}(");
    let mut taken = text.lines().skip_while(|l| !l.starts_with(&opening));
    let mut source = Vec::new();
    for line in taken.by_ref() {
        source.push(line);
        if line == "}" {
            return source.join("\n");
        }
    }
    panic!("no top-level function `{name}`, closed by a lone `}}`, in the script")
}

/// What `node` prints on stdout for the top-level `functions` of the installed record search,
/// `{{command}}` replaced by `klarch`, followed by the statement `run`; `None` where no `node` can
/// be started and the run does not require it.
fn record_search_run(functions: &[&str], run: &str) -> Option<String> {
    let text = record_search().replace("{{command}}", "klarch");
    let mut script: String = functions
        .iter()
        .map(|name| format!("{}\n", function_source(&text, name)))
        .collect();
    script.push_str(run);
    match checked(node_run(NODE, &["-"], &script), required()) {
        Err(failure) => panic!("{failure}"),
        Ok(None) => None,
        Ok(Some(Err(message))) => panic!("{functions:?} did not run:\n{message}"),
        Ok(Some(Ok(stdout))) => Some(stdout),
    }
}

/// The claim: `briefs` gives each agent of `agents`, in order, one prompt naming its agent
/// directory under `search` and the work list beside it, and, only for an agent `findings` names,
/// the check's lines on its report, verbatim; an agent with no findings, and every agent where
/// `findings` is absent, gets no line about a failed check.
/// Mutation checked: in `briefs`, `found[name] ? 'Your report failed` made
/// `found[a.agents[0]] ? 'Your report failed`, which gives every agent the first agent's
/// findings; caught. And `const found = a.findings || {}` made `const found = {}`, which drops
/// every finding; caught. And `a.search + '/' + name` made `a.search`, which points every
/// searcher at the work list's directory; caught.
#[test]
fn the_record_search_s_briefs_carry_each_agent_s_findings() {
    // Bound by a `const`, which the checker does not read.
    const EXPECTED: [&str; 3] = [
        r#"[{"agent":"agent-1","prompt":"Your agent directory, which is your scratch directory: /s/search/agent-1\nThe work list: /s/search/work.txt\nReturn written true once your report.md is filled and its check passes; or written false, with the whole filled report as reportText, where the harness refused every write of it."},{"agent":"agent-3","prompt":"Your agent directory, which is your scratch directory: /s/search/agent-3\nThe work list: /s/search/work.txt\nYour report failed the check of every report, klarch worklist --verify, with these findings. Repair each, and run the check of your own report again before you return:\n/s/search/agent-3/report.md:4: no quotation\n/s/search/agent-3/report.md:9: no reason\nReturn written true once your report.md is filled and its check passes; or written false, with the whole filled report as reportText, where the harness refused every write of it."}]"#,
        r#"[{"agent":"agent-2","prompt":"Your agent directory, which is your scratch directory: /s/search/agent-2\nThe work list: /s/search/work.txt\nReturn written true once your report.md is filled and its check passes; or written false, with the whole filled report as reportText, where the harness refused every write of it."}]"#,
        "2",
    ];
    let run = r#"const cases = [
  { search: '/s/search', agents: ['agent-1', 'agent-3'],
    findings: { 'agent-3': '/s/search/agent-3/report.md:4: no quotation\n/s/search/agent-3/report.md:9: no reason' } },
  { search: '/s/search', agents: ['agent-2'] },
]
process.stdout.write(cases.map((c) => JSON.stringify(briefs(c))).join('\n') + '\n' +
  String(briefs(cases[0])[1].prompt.split('\n').filter((l) => l.includes('agent-3/report.md')).length))
"#;
    let Some(stdout) = record_search_run(&["briefs"], run) else {
        return eprintln!("{SKIPPED}");
    };
    assert_eq!(stdout.lines().collect::<Vec<_>>(), EXPECTED);
}
