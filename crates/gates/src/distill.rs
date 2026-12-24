//! What a failed gate shows: the parts of its output that need acting on. This code follows the
//! output formats of Cargo and libtest, which nothing else of the crate does.

/// What a failed gate shows on stdout, chosen from its full output. The log always holds every
/// byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Distiller {
    /// The output, whole: a report already meant to be read in full, such as a formatter's or the
    /// checker's.
    Whole,
    /// The output without cargo's build-progress lines, such as a linter's.
    WithoutProgress,
    /// A test run without the lines of the tests that passed. What libtest or Cargo says of a
    /// failure stays, under the name of its test binary, and so does every line this library does
    /// not recognise.
    Tests,
    /// An ancestry check that answers by its exit code alone: a silent failure is shown as the
    /// hint that HEAD does not contain `base`.
    Ancestry {
        /// The branch HEAD must contain, such as origin/main.
        base: String,
    },
}

/// Cargo's build-progress lines. These lines say what cargo is doing, not what is wrong,
/// and on a workspace build they are the bulk of a failing gate's output.
// Cargo writes each status verb right-aligned in a 12-column field, then a space, as
// `   Compiling` and ` Documenting`, so the match is on that field, never on the verb after the
// leading spaces are trimmed. A line another program wrote is kept unless its verb, too, ends at
// column 12: cargo prints a failed build script's output indented by two spaces, so a build
// script's `Generated ...` line starts at column 3 and stays in the extract.
fn is_progress(line: &str) -> bool {
    const VERBS: [&str; 13] = [
        "Compiling",
        "Checking",
        "Building",
        "Fresh",
        "Finished",
        "Downloading",
        "Downloaded",
        "Updating",
        "Locking",
        "Adding",
        "Blocking",
        "Documenting",
        "Generated",
    ];
    let (Some(field), Some(rest)) = (line.get(..12), line.get(12..)) else {
        return false;
    };
    rest.starts_with(' ') && VERBS.contains(&field.trim_start_matches(' '))
}

pub(crate) fn without_progress(text: &str) -> String {
    let mut kept = String::new();
    for line in text.lines().filter(|line| !is_progress(line)) {
        kept.push_str(line);
        kept.push('\n');
    }
    kept
}

/// The test gate's distiller. It drops what it knows to be about tests that passed and keeps
/// everything else. A binary can fail in ways that libtest does not report, such as a stack
/// overflow or a test with its own `main`, and only an unfamiliar line then says why. See
/// `design@gates@distill-over-full-logs`.
pub(crate) fn distill_test(text: &str) -> String {
    let mut kept = String::new();
    // What one test binary printed, or what Cargo printed before the first of them.
    let mut header: Option<&str> = None;
    let mut section: Vec<&str> = Vec::new();
    // Where the lines begin that belong to no finished report.
    let mut loose = 0;
    let mut report: Option<Report> = None;
    for line in text.lines() {
        // A failed test can have printed anything, the output of another test run included. So
        // nothing inside a report is interpreted or left out.
        if let Some(open) = &mut report {
            section.push(line);
            if open.ends_with(line) {
                // libtest does not capture what a test writes to the stream directly, and that can
                // be hundreds of lines. Without captured output, those lines hold the panics.
                const SHOWN: usize = 20;
                if open.first.is_some() && open.start - loose > SHOWN {
                    let left_out = "[earlier lines of this binary are in the log]";
                    section.splice(loose..open.start - SHOWN, [left_out]);
                }
                loose = section.len();
                report = None;
            }
            continue;
        }
        let names_a_binary = names_a_binary(line);
        // Cargo's closing list of the targets that failed belongs to no binary.
        if names_a_binary || (line.starts_with("error: ") && line.ends_with(" failed:")) {
            push_section(&mut kept, header, &section);
            section.clear();
            loose = 0;
            header = names_a_binary.then_some(line);
        }
        if line.starts_with("test result: ok.") {
            // These tests passed, so what they wrote directly is of no use.
            section.truncate(loose);
        } else if !names_a_binary && !is_progress(line) && !is_passing(line) {
            if line == "failures:" {
                report = Some(Report {
                    start: section.len(),
                    first: None,
                    listed: false,
                });
            }
            section.push(line);
        }
    }
    push_section(&mut kept, header, &section);
    kept
}

/// libtest's account of the tests that failed in one binary. It has the output of each, then their
/// names, then the result.
struct Report<'a> {
    /// The line of the section where it starts.
    start: usize,
    /// The test whose output comes first. No output of another run can come before it.
    first: Option<&'a str>,
    /// Whether that test has been listed by name, which tells this report's own end from the end of
    /// one that a test printed.
    listed: bool,
}

impl<'a> Report<'a> {
    /// Reads the next line, and answers whether the report ends with it.
    fn ends_with(&mut self, line: &'a str) -> bool {
        let output_of = line
            .strip_prefix("---- ")
            .and_then(|rest| rest.strip_suffix(" stdout ----"));
        if self.first.is_none() {
            self.first = output_of;
        } else if line.strip_prefix("    ") == self.first {
            self.listed = true;
        }
        line.starts_with("test result: ") && (self.first.is_none() || self.listed)
    }
}

/// Whether Cargo names the next test binary, as `     Running tests/a.rs (target/debug/deps/a-1)` or
/// `   Doc-tests name`. Cargo aligns the verb, and a test that prints such a word rarely does.
fn names_a_binary(line: &str) -> bool {
    line.starts_with("   Doc-tests ") || (line.starts_with("     Running ") && line.ends_with(')'))
}

/// Adds the lines of one test binary under its name, unless they are all blank.
fn push_section(kept: &mut String, header: Option<&str>, section: &[&str]) {
    if section.iter().all(|line| line.trim().is_empty()) {
        return;
    }
    if !kept.is_empty() {
        kept.push('\n');
    }
    let mut blank = true;
    for line in header.iter().chain(section) {
        // Blank lines stood around the lines that are gone.
        if !(blank && line.trim().is_empty()) {
            kept.push_str(line);
            kept.push('\n');
        }
        blank = line.trim().is_empty();
    }
}

/// A line of libtest or rustdoc about tests that did not fail. The slow tests are reported apart.
fn is_passing(line: &str) -> bool {
    let test = line.starts_with("test ")
        && (line.ends_with(" ... ok")
            || line.contains(" ... ignored")
            || line.ends_with(SLOW_MARKER));
    test || line.starts_with("test result: ok.")
        || (line.starts_with("running ") && (line.ends_with(" test") || line.ends_with(" tests")))
        || line.starts_with("all doctests ran in ")
}

/// The text without colours and other terminal codes. `CARGO_TERM_COLOR=always`, common in
/// workflows, puts them inside the words by which the lines are recognised.
pub(crate) fn plain(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('\u{1b}') {
        kept.push_str(&rest[..at]);
        let code = &rest[at + 1..];
        let end = if let Some(body) = code.strip_prefix('[') {
            body.find(|c: char| ('@'..='~').contains(&c)).map(|i| i + 2)
        } else if code.starts_with(']') {
            // A link, which ends with BEL or with ESC and a backslash.
            code.find(['\u{7}', '\u{1b}']).map(|i| {
                i + if code[i..].starts_with("\u{1b}\\") {
                    2
                } else {
                    1
                }
            })
        } else {
            None
        };
        // An unfinished code loses its escape character alone.
        rest = &code[end.unwrap_or(0)..];
    }
    kept.push_str(rest);
    kept
}

/// Stable libtest prints this for a test that crosses 60 seconds while others run
/// concurrently — a single-threaded run (`RUST_TEST_THREADS=1`) emits no such warning.
/// The gates surface those lines because a slow test is noticed when the suite drags, and
/// the warning is otherwise buried among hundreds of passing lines.
const SLOW_MARKER: &str = " has been running for over 60 seconds";

pub(crate) fn slow_tests(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.strip_suffix(SLOW_MARKER)?.strip_prefix("test "))
        .collect()
}

/// What a silent ancestry failure tells the reader to run: `git fetch <remote> <branch>` when
/// the base reads as a remote's branch, such as origin/main.
pub(crate) fn ancestry_hint(base: &str) -> String {
    match base.split_once('/') {
        Some((remote, branch)) => format!(
            "HEAD does not contain {base}: run `git fetch {remote} {branch}` and rebase the \
             branch on it\n"
        ),
        None => format!("HEAD does not contain {base}: rebase the branch on it\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clippy_extract_drops_progress_and_keeps_diagnostics() {
        let text = concat!(
            "   Compiling clap v4.6.6\n",
            "    Checking xtask v0.0.0 (/repo/tools/xtask)\n",
            "error: unused variable: `phase`\n",
            "  --> crates/thaum-engine/src/turn.rs:88:9\n",
            "warning: this could be a `let` binding\n",
            "    Finished `dev` profile [unoptimized] target(s) in 1.17s\n",
        );
        let kept = without_progress(text);
        assert!(!kept.contains("Compiling"));
        assert!(!kept.contains("Checking"));
        assert!(!kept.contains("Finished"));
        assert!(kept.contains("error: unused variable: `phase`"));
        assert!(kept.contains("--> crates/thaum-engine/src/turn.rs:88:9"));
        assert!(kept.contains("warning: this could be a `let` binding"));
    }

    #[test]
    fn doc_extract_drops_documenting_and_generated_lines() {
        let text = concat!(
            " Documenting knowledge-architect-git v0.1.0 (/repo/crates/git)\n",
            "error: unresolved link to `Nowhere`\n",
            "  --> crates/git/src/lib.rs:3:22\n",
            "   Generated /repo/target/doc/knowledge_architect_git/index.html\n",
        );
        let kept = without_progress(text);
        assert!(!kept.contains("Documenting"), "{kept}");
        assert!(!kept.contains("Generated"), "{kept}");
        assert!(kept.contains("error: unresolved link to `Nowhere`"));
        assert!(kept.contains("--> crates/git/src/lib.rs:3:22"));
    }

    /// Cargo indents what a failed build script printed by two spaces and its own verbs to column
    /// 12. An earlier version matched the verb alone and hid such a line.
    #[test]
    fn a_build_script_line_starting_with_a_verb_stays_in_the_extract() {
        let text = concat!(
            "   Compiling bs v0.1.0 (/repo)\n",
            "error: failed to run custom build command for `bs v0.1.0 (/repo)`\n",
            "  --- stdout\n",
            "  Generated tables are missing key `alpha` in spec.toml\n",
        );
        let kept = without_progress(text);
        assert!(
            kept.contains("  Generated tables are missing key `alpha` in spec.toml"),
            "{kept}"
        );
        assert!(kept.contains("--- stdout"), "{kept}");
        assert!(!kept.contains("Compiling"), "{kept}");
    }

    const FAILING_SUITE: &str =
        "     Running unittests src/lib.rs (target/debug/deps/thaum_engine-abc123)

running 3 tests
test turn::tests::cr_500_1_phases_in_order ... ok
test turn::tests::first_strike_damage ... FAILED
test turn::tests::untap_is_simultaneous ... ok

failures:

---- turn::tests::first_strike_damage stdout ----
thread 'turn::tests::first_strike_damage' panicked at 'assertion failed'

failures:
    turn::tests::first_strike_damage

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

error: test failed, to rerun pass `-p thaum-engine --lib`
";

    /// The panic, the names, the result, the binary and Cargo's hint are what a repair starts from.
    #[test]
    fn test_extract_keeps_failures_blocks_and_their_binary() {
        let kept = distill_test(FAILING_SUITE);
        assert!(kept.contains("Running unittests src/lib.rs"));
        assert!(kept.contains("panicked at 'assertion failed'"));
        assert!(kept.contains("    turn::tests::first_strike_damage"));
        assert!(kept.contains("test result: FAILED."));
        assert!(kept.contains("error: test failed, to rerun pass `-p thaum-engine --lib`"));
        assert!(!kept.contains("... ok"));
    }

    #[test]
    fn test_extract_names_only_the_failing_binary() {
        let text = format!(
            "     Running unittests src/main.rs (target/debug/deps/mutate-def456)\n\n\
             running 1 test\ntest all_good ... ok\n\n\
             test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
             {FAILING_SUITE}"
        );
        let kept = distill_test(&text);
        assert!(!kept.contains("mutate-def456"));
        assert!(kept.contains("thaum_engine-abc123"));
    }

    // The output of `cargo test --no-fail-fast`, taken with cargo 1.98.0 over two test binaries,
    // `a` aborted by a signal and `b` with a failing test, cut to them, with a third binary `c`
    // written in `b`'s shape, and the target list and the paths edited to match.
    const NO_FAIL_FAST_SUITE: &str = "     Running tests/a.rs (target/debug/deps/a-2e7c767c0d7db909)

running 1 test
error: test failed, to rerun pass `--test a`

Caused by:
  process didn't exit successfully: `target/debug/deps/a-2e7c767c0d7db909` (signal: 6, SIGABRT: process abort signal)
     Running tests/b.rs (target/debug/deps/b-89b8a120e02a3954)

running 1 test
test fails ... FAILED

failures:

---- fails stdout ----
assertion `left == right` failed: b fails

failures:
    fails

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test b`
     Running tests/c.rs (target/debug/deps/c-0f1e2d3c4b5a6978)

running 2 tests
test passes ... ok
test also_fails ... FAILED

failures:

---- also_fails stdout ----
assertion `left == right` failed: c fails

failures:
    also_fails

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test c`
   Doc-tests pkg

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 3 targets failed:
    `--test a`
    `--test b`
    `--test c`
";

    /// A run that goes on past a failing binary reports each of them, one that died included.
    #[test]
    fn test_extract_keeps_every_failing_binary_of_a_no_fail_fast_run() {
        let kept = distill_test(NO_FAIL_FAST_SUITE);
        assert!(kept.contains("Caused by:"), "{kept}");
        assert!(kept.contains("SIGABRT: process abort signal"), "{kept}");
        assert!(kept.contains("Running tests/b.rs"), "{kept}");
        assert!(kept.contains("b fails"), "{kept}");
        assert!(kept.contains("Running tests/c.rs"), "{kept}");
        assert!(kept.contains("c fails"), "{kept}");
        assert!(
            kept.contains(
                "error: 3 targets failed:\n    `--test a`\n    `--test b`\n    `--test c`\n"
            ),
            "{kept}"
        );
        assert!(!kept.contains("... ok"), "{kept}");
        assert!(!kept.contains("running 0 tests"), "{kept}");
        assert!(!kept.contains("Doc-tests pkg"), "{kept}");
    }

    #[test]
    fn test_extract_passes_a_compile_failure_through() {
        let text = "   Compiling thaum-engine v0.0.0\n\
                    error[E0308]: mismatched types\n\
                      --> crates/thaum-engine/src/turn.rs:12:5\n\
                    error: could not compile `thaum-engine` (lib) due to 1 previous error\n";
        let kept = distill_test(text);
        assert!(kept.contains("error[E0308]: mismatched types"));
        assert!(kept.contains("--> crates/thaum-engine/src/turn.rs:12:5"));
        assert!(kept.contains("could not compile"));
        assert!(!kept.contains("Compiling"));
    }

    #[test]
    fn slow_tests_are_read_off_libtest_warnings() {
        let text = "\
running 3 tests
test soak::three_sides has been running for over 60 seconds
test soak::three_sides ... ok
test view::round_trip has been running for over 60 seconds
error: a line quoting \"test x has been running for over 60 seconds\" mid-sentence
";
        assert_eq!(slow_tests(text), ["soak::three_sides", "view::round_trip"]);
    }

    /// Each binary fails in a way that libtest does not report, beside one with an ordinary
    /// failure. Every cause was once dropped because the output held a `failures:` block.
    #[test]
    fn test_extract_keeps_causes_that_libtest_does_not_report() {
        let text = "     Running tests/deep.rs (target/debug/deps/deep-1)

running 1 test

thread 'overflows' has overflowed its stack
error: test failed, to rerun pass `--test deep`
     Running tests/golden.rs (target/debug/deps/golden-2)
FAILED golden comparison: tables/3.csv differs
error: test failed, to rerun pass `--test golden`
     Running tests/fine.rs (target/debug/deps/fine-3)

running 2 tests
test one ... ok
test two ... ignored, needs a printer

test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/nested.rs (target/debug/deps/nested-4)

running 1 test
test runs_cargo ... FAILED

failures:

---- runs_cargo stdout ----
test result: FAILED. 0 passed; 1 failed
thread 'runs_cargo' panicked at tests/nested.rs:3:5:
the inner run failed

failures:
    runs_cargo

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";
        let kept = distill_test(text);
        for line in [
            "Running tests/deep.rs",
            "has overflowed its stack",
            "Running tests/golden.rs",
            "tables/3.csv differs",
            "the inner run failed",
        ] {
            assert!(kept.contains(line), "`{line}` is missing from:\n{kept}");
        }
        for line in ["fine.rs", "test one", "test two"] {
            assert!(!kept.contains(line), "`{line}` is shown in:\n{kept}");
        }
    }

    /// A test that writes to stdout directly escapes libtest's capture. In our own suite that is over
    /// a thousand lines, and one failure would have shown them all.
    #[test]
    fn test_extract_leaves_out_what_passing_tests_wrote() {
        let noise: String = (0..50).map(|i| format!("noise {i}\n")).collect();
        let text = format!(
            "     Running tests/passes.rs (target/debug/deps/passes-1)\n\nrunning 1 test\n\
             {noise}test quiet ... ok\n\ntest result: ok. 1 passed; 0 failed\n\n\
             {}",
            FAILING_SUITE.replace(
                "\nfailures:\n\n----",
                &format!("{noise}\nfailures:\n\n----")
            )
        );
        let kept = distill_test(&text);
        assert!(!kept.contains("passes.rs"), "{kept}");
        assert_eq!(kept.matches("noise ").count(), 19, "{kept}");
        assert!(kept.contains("[earlier lines"), "{kept}");
        assert!(kept.contains("first_strike_damage"), "{kept}");
    }

    /// What a failed test printed can look like a new binary, or be a whole test run. The report was
    /// once cut there, and lost the panics of the tests before it.
    #[test]
    fn test_extract_keeps_every_panic_whatever_the_tests_printed() {
        let inner = "     Running tests/inner.rs (target/debug/deps/inner-1)\n\n\
                     running 1 test\ntest i ... FAILED\n\nfailures:\n\n---- i stdout ----\n\
                     inner message\n\nfailures:\n    i\n\n\
                     test result: FAILED. 0 passed; 1 failed\n\n\
                     error: test failed, to rerun pass `--test inner`\n\
                     error: 1 target failed:\n    `--test inner`\n";
        for printed in ["Running migration 3\n", "     Running step (3)\n", inner] {
            let mut text = "     Running tests/a.rs (target/debug/deps/a-1)\n\nrunning 13 tests\n\
                            \nfailures:\n\n"
                .to_owned();
            for i in 0..13 {
                text.push_str(&format!("---- t{i} stdout ----\n"));
                text.push_str(if i == 7 { printed } else { "" });
                text.push_str(&format!("\nthread 't{i}' panicked:\npanic {i}.\nnote\n\n"));
            }
            text.push_str("\nfailures:\n");
            (0..13).for_each(|i| text.push_str(&format!("    t{i}\n")));
            text.push_str("\ntest result: FAILED. 0 passed; 13 failed\n\n");
            text.push_str("     Running tests/b.rs (target/debug/deps/b-1)\n\nrunning 1 test\n");
            text.push_str("test fine ... ok\n\ntest result: ok. 1 passed; 0 failed\n");
            let kept = distill_test(&text);
            for i in 0..13 {
                assert!(kept.contains(&format!("panic {i}.")), "{i} in:\n{kept}");
            }
            assert!(kept.contains(printed), "{kept}");
            assert!(
                !kept.contains("tests/b.rs"),
                "the report has ended:\n{kept}"
            );
        }
    }

    /// Under `RUST_TEST_NOCAPTURE` the panics come before the report, which has no output to show.
    #[test]
    fn test_extract_keeps_panics_that_were_not_captured() {
        let lines: String = (0..30).map(|i| format!("panic {i}.\n")).collect();
        let text =
            format!("{lines}\nfailures:\n\nfailures:\n    t\n\ntest result: FAILED. 0 passed\n");
        assert!(distill_test(&text).contains("panic 0."));
    }

    #[test]
    fn a_coloured_run_reads_as_a_plain_one() {
        let coloured = "\u{1b}[1m\u{1b}[92m     Running\u{1b}[0m tests/a.rs\n\
                        \u{1b}]8;;file:///x\u{1b}\\link\u{1b}]8;;\u{7} caf\u{e9}\u{1b}[";
        assert_eq!(plain(coloured), "     Running tests/a.rs\nlink caf\u{e9}[");
    }
}
