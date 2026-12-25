//! What a command's output says about the tests that ran.
//!
//! An exit code cannot tell a test that noticed the mutation from a full disk, or a passing test
//! from a filter that selected none. The output usually can, so its evidence goes beside the
//! verdict.

/// Bytes kept of a line that has not ended. Enough for a test's name, and a bound for a command
/// that writes no line at all.
const LINE_LIMIT: usize = 64 * 1024;
/// Characters shown of a line quoted in a verdict.
const QUOTE_LIMIT: usize = 200;
/// Failed tests, or changed files, named in a verdict.
const NAMES_SHOWN: usize = 3;
/// Names kept, a bound for output that only looks like a list of them.
const NAMES_LIMIT: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stream {
    Out,
    Err,
}

/// Read as it comes, line by line. Knows the summaries of Rust's test harness and of nextest.
#[derive(Debug, Default)]
pub(crate) struct Output {
    /// The unfinished line of each [`Stream`], at the index of its variant.
    partial: [Vec<u8>; 2],
    /// Test binaries that Cargo said it runs, doc tests included.
    announced: usize,
    /// Summaries read, one for each test binary, or one for the whole of a nextest run.
    summaries: usize,
    passed: usize,
    failed: usize,
    /// Tests that exist and that the command left out by their name.
    filtered: usize,
    /// Part of the output was never read.
    cut_short: bool,
    failed_names: Vec<String>,
    /// The names since a line `failures:`, which are the failed tests if a summary follows.
    listing: Option<Vec<String>>,
    nextest: bool,
    nextest_found_none: bool,
    first_error: Option<String>,
    last_line: Option<String>,
}

impl Output {
    pub(crate) fn take(&mut self, stream: Stream, bytes: &[u8]) {
        for piece in bytes.split_inclusive(|b| *b == b'\n') {
            let partial = &mut self.partial[stream as usize];
            partial.extend_from_slice(piece);
            if piece.ends_with(b"\n") {
                let line = std::mem::take(partial);
                self.line(&line);
            } else if partial.len() > LINE_LIMIT {
                partial.drain(..partial.len() - LINE_LIMIT);
            }
        }
    }

    /// Takes what is left of the last lines, where they have no line ending. `cut_short` says that
    /// more was to come.
    pub(crate) fn finish(&mut self, cut_short: bool) {
        self.cut_short = cut_short;
        for line in std::mem::take(&mut self.partial) {
            self.line(&line);
        }
    }

    fn line(&mut self, bytes: &[u8]) {
        let text = without_colours(&String::from_utf8_lossy(bytes));
        // A progress display overwrites its line.
        let text = text.trim_end();
        let text = text.rsplit('\r').next().unwrap_or(text);

        if text == "failures:" {
            self.listing = Some(Vec::new());
        } else if let Some(names) = &mut self.listing {
            match text.strip_prefix("    ") {
                Some(name) if names.len() < NAMES_LIMIT => names.push(name.to_string()),
                Some(_) => {}
                None if text.is_empty() || text.starts_with("test result: ") => {}
                None => self.listing = None,
            }
        }

        let text = text.trim_start();
        if text.is_empty() {
            return;
        }
        if text.starts_with("Doc-tests ")
            || (text.starts_with("Running ") && !text.starts_with("Running `"))
        {
            self.announced += 1;
        }
        if let Some((_, counts)) = text
            .strip_prefix("Summary [")
            .and_then(|rest| rest.split_once(" run: "))
        {
            // Nextest repeats the summary of each failed test before its own, which counts them all.
            self.nextest = true;
            self.summaries = 1;
            self.passed = count_before(counts, "passed");
            self.failed = count_before(counts, "failed") + count_before(counts, "timed");
            self.failed_names.clear();
        } else if self.nextest {
            self.failed_names.extend(nextest_failure(text));
        } else if let Some((_, counts)) = text.split_once("test result: ") {
            self.summaries += 1;
            self.passed += count_before(counts, "passed");
            self.failed += count_before(counts, "failed");
            self.filtered += count_before(counts, "filtered");
            self.failed_names
                .extend(self.listing.take().unwrap_or_default());
        }
        self.nextest_found_none |= text.starts_with("error: no tests to run");
        if self.first_error.is_none() && text.starts_with("error") {
            self.first_error = Some(text.to_string());
        }
        self.last_line = Some(text.to_string());
    }

    /// Whether every test binary reported, and none of them ran a test. A harness of the project's
    /// own that prints no summary leaves the question open. So does a failed command, since a
    /// binary that dies in a test prints none either, unless nextest gave this as the reason.
    ///
    /// Under `--quiet` Cargo announces no binary, and one with its own harness stays unseen. Then
    /// only tests left out by their name show that the command looked for one and missed it.
    pub(crate) fn shows_no_test_ran(&self, succeeded: bool) -> bool {
        let all_seen = if self.nextest {
            true
        } else if self.announced == 0 {
            self.filtered > 0
        } else {
            self.summaries >= self.announced
        };
        self.nextest_found_none
            || (succeeded && !self.cut_short && all_seen && self.counts_no_test())
    }

    /// Whether there are summaries, and they add up to no test at all.
    fn counts_no_test(&self) -> bool {
        self.summaries > 0 && self.passed + self.failed == 0
    }

    pub(crate) fn saw_a_failed_test(&self) -> bool {
        self.failed > 0
    }

    /// The evidence of a command that succeeded.
    pub(crate) fn of_success(&self) -> String {
        self.with_its_limit(self.seen_of_success())
    }

    fn seen_of_success(&self) -> String {
        if self.failed > 0 {
            // As after `cargo test | tail` in a shell, which reports the exit code of `tail`.
            format!(
                "but the output says that {}. A pipe can hide the exit code of a failed command",
                self.failures()
            )
        } else if self.nextest_found_none || self.counts_no_test() {
            "but the output counts no test that ran".to_string()
        } else if self.passed > 0 {
            format!("{} ran and passed", tests(self.passed))
        } else {
            format!("the command succeeded{}", self.quoted(false))
        }
    }

    /// The evidence of a command that failed with `status`.
    pub(crate) fn of_failure(&self, status: &str) -> String {
        self.with_its_limit(self.seen_of_failure(status))
    }

    fn seen_of_failure(&self, status: &str) -> String {
        if self.failed > 0 {
            return self.failures();
        }
        format!(
            "the command ended with {status} and no failed test was recognised{}",
            self.quoted(true)
        )
    }

    /// `evidence`, and that it can be incomplete where the end of the output is missing.
    fn with_its_limit(&self, evidence: String) -> String {
        if self.cut_short {
            format!(
                "{evidence}. The output was cut short because it was read too slowly, so a failed \
                 test may be missing here"
            )
        } else {
            evidence
        }
    }

    fn failures(&self) -> String {
        let ran = format!(
            "{} of {} failed",
            self.failed,
            tests(self.passed + self.failed)
        );
        if self.failed_names.is_empty() {
            return ran;
        }
        format!("{ran}: {}", first_of(&self.failed_names))
    }

    /// The lines most likely to say what happened. The first error usually names the cause, and
    /// the last line what came of it.
    fn quoted(&self, errors: bool) -> String {
        let first = self.first_error.as_ref().filter(|_| errors);
        match (first, &self.last_line) {
            (Some(first), Some(last)) if first != last => {
                format!(
                    ". First error: {}. Last line: {}",
                    shorten(first),
                    shorten(last)
                )
            }
            (_, Some(last)) => format!(". Last line: {}", shorten(last)),
            (_, None) => ". It printed nothing".to_string(),
        }
    }
}

/// The test named by a line such as `FAIL [   0.005s] (1/2) package module::test`, which nextest
/// prints after its summary for each test that did not pass. The first word can also be a signal.
fn nextest_failure(line: &str) -> Option<String> {
    let (state, rest) = line.split_once(" [")?;
    let failed = state.contains("FAIL") || state.contains("TIMEOUT") || state.starts_with("SIG");
    failed.then(|| rest.split_whitespace().last().map(String::from))?
}

/// The first of `names`, and how many more there are.
pub(crate) fn first_of(names: &[String]) -> String {
    let shown = names.len().min(NAMES_SHOWN);
    let more = match names.len() - shown {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    format!("{}{more}", names[..shown].join(", "))
}

fn tests(n: usize) -> String {
    format!("{n} test{}", if n == 1 { "" } else { "s" })
}

/// The number in front of `word`, in a list such as `ok. 2 passed; 0 failed`.
fn count_before(counts: &str, word: &str) -> usize {
    let mut before = "";
    for token in counts.split([' ', ';', ',']) {
        if token == word {
            return before.parse().unwrap_or(0);
        }
        before = token;
    }
    0
}

/// `line` with its middle left out where it is long, since the end can hold the reason.
fn shorten(line: &str) -> String {
    let count = line.chars().count();
    if count <= QUOTE_LIMIT {
        return line.to_string();
    }
    let half = QUOTE_LIMIT / 2;
    let start: String = line.chars().take(half).collect();
    let end: String = line.chars().skip(count - half).collect();
    format!("{start} [...] {end}")
}

/// `text` without the escape sequences that colour it, which a project can turn on for Cargo even
/// when nobody reads a terminal.
fn without_colours(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.next_if_eq(&'[').is_some() {
            while chars.next().is_some_and(|c| !('@'..='~').contains(&c)) {}
        } else {
            plain.push(c);
        }
    }
    plain
}

/// Whether `command` starts Rust tests itself, with `cargo test` or `cargo nextest`. A script or
/// another tool may do more than run tests, so nothing is assumed about one.
pub(crate) fn runs_rust_tests(command: &[String]) -> bool {
    let mut args = command.iter().map(String::as_str).peekable();
    loop {
        let program = args.next().map(std::path::Path::new);
        match program.and_then(|p| p.file_stem()).and_then(|p| p.to_str()) {
            Some("cargo") => break,
            Some("env") => {
                while let Some(word) = args.next_if(|a| a.starts_with('-') || a.contains('=')) {
                    if matches!(word, "-u" | "--unset" | "-C" | "--chdir") {
                        args.next();
                    }
                }
            }
            Some("timeout") => {
                while let Some(option) = args.next_if(|a| a.starts_with('-')) {
                    if matches!(option, "-k" | "--kill-after" | "-s" | "--signal") {
                        args.next();
                    }
                }
                // The limit itself.
                args.next();
            }
            _ => return false,
        }
    }
    while let Some(arg) = args.next() {
        match arg {
            // The global options of Cargo whose value is the next word. Where one is missing here, its
            // value is read as the subcommand.
            "--config" | "--color" | "-C" | "-Z" => {
                args.next();
            }
            _ if arg.starts_with(['-', '+']) => {}
            _ => return matches!(arg, "test" | "t" | "nextest"),
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The output of real runs, with cargo 1.98.0. Standard output then standard error.
    const FAILED: (&str, &str) = (
        "\nrunning 3 tests\ntest tests::gen ... ok\ntest tests::adds ... FAILED\n\nfailures:\n\n\
         ---- tests::adds stdout ----\n\nthread 'tests::adds' (3) panicked at a/src/lib.rs:25:9:\n\
         assertion `left == right` failed\n  left: 0\n right: 4\n\n\nfailures:\n    tests::adds\n\n\
         test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n",
        "     Running unittests src/lib.rs (target/debug/deps/a-f6)\nerror: test failed, to rerun pass `-p a --lib`\n",
    );
    const PASSED: &str = "\nrunning 4 tests\n....\ntest result: ok. 4 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";
    const NONE: &str = "\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s\n\n";

    fn read(out: &str, err: &str) -> Output {
        let mut output = Output::default();
        // In small pieces, as a pipe can deliver them.
        for (stream, text) in [(Stream::Err, err), (Stream::Out, out)] {
            for piece in text.as_bytes().chunks(7) {
                output.take(stream, piece);
            }
        }
        output.finish(false);
        output
    }

    #[test]
    fn a_failure_names_the_tests_that_failed() {
        let one = read(FAILED.0, FAILED.1);
        assert_eq!(
            one.of_failure("exit status: 101"),
            "1 of 3 tests failed: tests::adds"
        );

        let coloured = FAILED.0.replace("FAILED", "\u{1b}[31mFAILED\u{1b}[0m");
        let coloured = coloured.replace("test result:", "\u{1b}[1mtest result:\u{1b}[0m");
        assert_eq!(
            read(&coloured, FAILED.1).of_failure(""),
            "1 of 3 tests failed: tests::adds"
        );

        let list = "failures:\n    a\n    b\n    c\n    d\n    e\n\ntest result: FAILED. 0 passed; 5 failed;\n";
        assert_eq!(
            read(list, "").of_failure(""),
            "5 of 5 tests failed: a, b, c and 2 more"
        );
    }

    #[test]
    fn a_failure_without_a_failed_test_shows_its_first_error_and_last_line() {
        let full = read(
            "",
            "   Compiling a v0.1.0\nerror: could not write output: No space left on device (os error 28)\n\n\
             error: could not compile `a` (lib test) due to 1 previous error\n",
        );
        let shown = full.of_failure("exit status: 101");
        for part in [
            "exit status: 101",
            "no failed test",
            "No space left",
            "could not compile",
        ] {
            assert!(shown.contains(part), "{part}: {shown}");
        }
        let long = format!("start {} signal: 9", "x".repeat(500));
        let shown = read(&long, "").of_failure("");
        assert!(
            shown.contains("start") && shown.ends_with("signal: 9"),
            "{shown}"
        );
        assert!(shown.len() < 400, "{shown}");
    }

    #[test]
    fn no_test_ran_only_where_every_binary_says_so() {
        assert!(read(NONE, "").shows_no_test_ran(true));
        assert!(read(&NONE.repeat(3), "").shows_no_test_ran(true));
        assert!(!read(&format!("{NONE}{PASSED}{NONE}"), "").shows_no_test_ran(true));
        assert!(!read("", "").shows_no_test_ran(true));
        assert!(!read("all good\n", "").shows_no_test_ran(true));
        // The second binary has a harness of its own and prints no summary.
        let two = "     Running unittests src/lib.rs (a)\n     Running tests/own.rs (b)\n";
        assert!(!read(NONE, two).shows_no_test_ran(true));
        // The same under `-q`, which hides those lines. No test was left out by its name.
        let empty = NONE.replace("3 filtered", "0 filtered");
        assert!(!read(&empty, "").shows_no_test_ran(true));
        assert!(read(&empty, "").of_success().contains("no test that ran"));
        assert!(read(&empty, "     Running tests/a.rs (a)\n").shows_no_test_ran(true));
        // The rest was never read.
        let mut cut = read(NONE, "");
        cut.finish(true);
        assert!(!cut.shows_no_test_ran(true));
        // A failure can be in the part that is missing, so neither verdict hides that.
        for evidence in [cut.of_success(), cut.of_failure("exit status: 1")] {
            assert!(evidence.contains("cut short"), "{evidence}");
        }
        // Under `-v` Cargo also prints the command lines it runs.
        let verbose = "     Running `rustc --test`\n     Running `target/debug/deps/a`\n";
        assert!(read(NONE, verbose).shows_no_test_ran(true));
    }

    // The output of cargo-nextest 0.9.154.
    #[test]
    fn nextest_is_read_too() {
        let failed = "        FAIL [   0.021s] (1/2) a tests::data\n  stdout ───\n\n    running 1 test\n    test tests::data ... FAILED\n\n    failures:\n\n    failures:\n        tests::data\n\n    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s\n\n────────────\n     Summary [   0.017s] 3 tests run: 1 passed, 2 failed, 0 skipped\n        FAIL [   0.021s] (1/3) a tests::data\n        FAIL [   0.015s] (3/3) a tests::adds\nerror: test run failed\n";
        assert_eq!(
            read("", failed).of_failure(""),
            "2 of 3 tests failed: tests::data, tests::adds"
        );
        let none = "    Starting 0 tests across 1 binary (3 tests skipped)\n     Summary [   0.000s] 0 tests run: 0 passed, 3 skipped\n";
        assert!(read("", none).shows_no_test_ran(true));
        let refused =
            format!("{none}error: no tests to run\n(hint: use `--no-tests` to customize)\n");
        assert!(read("", &refused).shows_no_test_ran(false));
    }

    #[test]
    fn a_success_says_how_many_tests_ran() {
        assert_eq!(read(PASSED, "").of_success(), "4 tests ran and passed");
        assert!(read(NONE, "").of_success().contains("no test that ran"));
        assert_eq!(
            read("", "").of_success(),
            "the command succeeded. It printed nothing"
        );
        let hidden = read(FAILED.0, FAILED.1).of_success();
        assert!(
            hidden.contains("1 of 3 tests failed: tests::adds"),
            "{hidden}"
        );
    }

    #[test]
    fn the_commands_that_run_rust_tests() {
        let is = |line: &str| {
            let words: Vec<String> = line.split(' ').map(String::from).collect();
            runs_rust_tests(&words)
        };
        for line in [
            "cargo test -p a",
            "/usr/bin/cargo +nightly --locked t",
            "cargo --config net.offline=true test",
            "cargo nextest run",
            "timeout 60 cargo test",
            "timeout -k 5 --foreground 1m env -i A=1 cargo test",
            "timeout --signal KILL --kill-after 5 60 cargo test",
            "timeout --signal=KILL 60 cargo test",
            "env -u A --chdir sub B=1 cargo test",
        ] {
            assert!(is(line), "{line}");
        }
        for line in [
            "cargo run test",
            "cargo x test",
            "sh -c cargo",
            "test cargo",
            "timeout 60 sh cargo test",
            "cargo",
        ] {
            assert!(!is(line), "{line}");
        }
    }
}
