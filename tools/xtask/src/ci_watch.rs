//! `cargo x ci-watch`: waits for GitHub's check of the commit you pushed and exits with its
//! result. It never merges. The exit codes are in `path@xtask@README.md`.
//!
//! Other questions to GitHub look the same and gave wrong answers. Read
//! `design@knowledge-architect@ci-trigger-shape` before you ask another one.

use knowledge_architect_gates::process::{complain, say};
use serde::Deserialize;
use std::process::{Command, ExitCode};
use std::time::Duration;

const PAUSE: Duration = Duration::from_secs(30);
/// 45 minutes with [`PAUSE`]. The message at the end says so too.
const TRIES: u32 = 90;

#[derive(clap::Args)]
pub struct CiWatchArgs {
    /// Wait for the run on Windows, which holds no merge, instead of the check that does.
    #[arg(long)]
    windows: bool,
    /// The number of a merged pull request, whose branch you may have deleted. Without it, the
    /// pull request of the current branch, whose head must be HEAD.
    #[arg(requires = "windows")]
    pull_request: Option<u64>,
}

/// A job, as GitHub names it on a pull request. If a workflow renames it, `ci-watch` finds nothing
/// and ends without a result.
struct Job {
    workflow: &'static str,
    name: &'static str,
}

const CHECK: Job = Job {
    workflow: "ci",
    name: "check",
};
const WINDOWS: Job = Job {
    workflow: "platforms",
    name: "gates / gates (windows-latest)",
};

/// What `gh pr view --json` answers.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PullRequest {
    head_ref_oid: String,
    mergeable: String,
    status_check_rollup: Vec<Check>,
}

const FIELDS: &str = "headRefOid,mergeable,statusCheckRollup";

/// The defaults are for a status that something other than a workflow reports. It has other fields.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Check {
    workflow_name: String,
    name: String,
    status: String,
    conclusion: String,
    started_at: String,
    details_url: String,
}

#[derive(Debug, PartialEq)]
enum State {
    /// Ask again. The text says what GitHub had.
    Waiting(String),
    Passed(String),
    Failed(String),
    Conflict(String),
}

/// `head` is the commit that has to be judged, or `None` for whichever the pull request has.
/// `tries` counts the questions so far, with this one.
fn judge(answer: &PullRequest, job: &Job, head: Option<&str>, tries: u32) -> State {
    let at = &answer.head_ref_oid;
    let name = job.name;
    // Just after a push GitHub still answers for the commit before.
    if head.is_some_and(|head| head != at) {
        return State::Waiting(format!("the pull request is at {at}"));
    }
    let runs = || {
        let checks = answer.status_check_rollup.iter();
        checks.filter(|c| c.workflow_name == job.workflow && c.name == name)
    };
    // Before the latest is chosen, since a run that waits for a machine may have no start yet.
    if runs().any(|run| run.status != "COMPLETED") {
        return State::Waiting(format!("`{name}` has not ended on {at}"));
    }
    match runs().max_by_key(|run| &run.started_at) {
        Some(run) if run.conclusion == "SUCCESS" => {
            State::Passed(format!("`{name}` passed on {at}"))
        }
        // This includes a skipped run, which GitHub itself counts as a success.
        Some(run) => State::Failed(format!(
            "`{name}` ended with {} on {at}\n{}",
            run.conclusion, run.details_url
        )),
        // For a moment after a push, `mergeable` can still speak of the commit before.
        None if answer.mergeable == "CONFLICTING" && tries >= 3 => {
            State::Conflict(format!("{at} conflicts with main, so GitHub starts no run"))
        }
        None => State::Waiting(format!("no run of `{name}` on {at}")),
    }
}

/// Asks until there is a result. Returns the exit code and what to print.
fn watch(
    mut ask: impl FnMut() -> Result<PullRequest, String>,
    pause: impl Fn(),
    job: &Job,
    head: Option<&str>,
) -> (u8, String) {
    let mut last = String::new();
    for tries in 1..=TRIES {
        last = match ask() {
            // Mostly there is no pull request, or `gh` cannot work here.
            Err(why) if tries == 1 => return (4, why),
            // GitHub's server fails now and then, while the run goes on.
            Err(why) => why,
            Ok(answer) => match judge(&answer, job, head, tries) {
                State::Waiting(why) => why,
                State::Passed(text) => return (0, text),
                State::Failed(text) => return (1, text),
                State::Conflict(text) => return (3, text),
            },
        };
        if tries < TRIES {
            pause();
        }
    }
    let of = head.map(|head| format!(" for {head}")).unwrap_or_default();
    (4, format!("no result{of} after 45 minutes: {last}"))
}

/// The output of a command, or what it wrote to stderr if it failed.
fn output(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("cannot run {program}: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{program}: {}", stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub fn run(args: &CiWatchArgs) -> ExitCode {
    let job = if args.windows { &WINDOWS } else { &CHECK };
    let number = args.pull_request.map(|number| number.to_string());
    // Read once, so that a commit you make meanwhile does not change the question.
    let head = match number {
        Some(_) => None,
        None => match output("git", &["rev-parse", "HEAD"]) {
            Ok(head) => Some(head),
            Err(why) => return end(4, &why),
        },
    };
    let ask = || {
        let mut args = vec!["pr", "view", "--json", FIELDS];
        args.extend(number.as_deref());
        let answer = output("gh", &args)?;
        serde_json::from_str(&answer).map_err(|error| format!("gh answered {answer:?}: {error}"))
    };
    let pause = || std::thread::sleep(PAUSE);
    let (code, text) = watch(ask, pause, job, head.as_deref());
    end(code, &text)
}

fn end(code: u8, text: &str) -> ExitCode {
    if code == 0 {
        say(&format!("{text}\n"));
    } else {
        complain(&format!("xtask: {text}"));
    }
    ExitCode::from(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A run in the form `gh` 2.107 gave on 25 December 2026. A run that has not ended has an
    /// empty conclusion.
    fn run_of(job: &Job, status: &str, conclusion: &str, started_at: &str) -> String {
        format!(
            r#"{{"__typename":"CheckRun","completedAt":"0001-01-01T00:00:00Z","conclusion":"{conclusion}","detailsUrl":"https://github.com/o/r/actions/runs/1/job/2","name":"{}","startedAt":"{started_at}","status":"{status}","workflowName":"{}"}}"#,
            job.name, job.workflow
        )
    }

    fn check(status: &str, conclusion: &str) -> String {
        run_of(&CHECK, status, conclusion, "2026-12-25T01:15:24Z")
    }

    fn answer(head: &str, mergeable: &str, runs: &[String]) -> PullRequest {
        let runs = runs.join(",");
        let json = format!(
            r#"{{"headRefOid":"{head}","mergeable":"{mergeable}","statusCheckRollup":[{runs}]}}"#
        );
        serde_json::from_str(&json).expect("the form of gh")
    }

    /// The exit code after these answers. Panics if `watch` asks once more.
    fn code(answers: Vec<Result<PullRequest, String>>, job: &Job, head: Option<&str>) -> u8 {
        let mut answers = answers.into_iter();
        let ask = || answers.next().expect("no question after a result");
        let (code, _) = watch(ask, || {}, job, head);
        assert_eq!(answers.count(), 0, "a result before the last answer");
        code
    }

    fn passed(head: &str) -> PullRequest {
        answer(head, "MERGEABLE", &[check("COMPLETED", "SUCCESS")])
    }

    #[test]
    fn it_waits_for_the_pushed_commit_through_a_run_and_a_server_error() {
        let answers = vec![
            Ok(passed("old")),
            Ok(answer("new", "UNKNOWN", &[])),
            Ok(answer("new", "MERGEABLE", &[])),
            Ok(answer("new", "MERGEABLE", &[check("QUEUED", "")])),
            Err("HTTP 502".to_owned()),
            Ok(answer("new", "MERGEABLE", &[check("IN_PROGRESS", "")])),
            Ok(passed("new")),
        ];
        assert_eq!(code(answers, &CHECK, Some("new")), 0);
    }

    #[test]
    fn only_a_success_passes() {
        for conclusion in ["FAILURE", "CANCELLED", "SKIPPED", "TIMED_OUT"] {
            let ended = answer("new", "MERGEABLE", &[check("COMPLETED", conclusion)]);
            let state = judge(&ended, &CHECK, Some("new"), 1);
            let State::Failed(text) = state else {
                panic!("{conclusion}: {state:?}");
            };
            assert!(text.contains(conclusion), "{text}");
            assert!(text.contains("/runs/1/job/2"), "{text}");
        }
    }

    // Opening a pull request again runs CI again on the same commit.
    #[test]
    fn the_latest_run_on_the_commit_counts() {
        let first = run_of(&CHECK, "COMPLETED", "SUCCESS", "2026-12-25T01:00:00Z");
        let second = run_of(&CHECK, "COMPLETED", "FAILURE", "2026-12-25T02:00:00Z");
        let queued = run_of(&CHECK, "QUEUED", "", "0001-01-01T00:00:00Z");

        let ended = answer("new", "MERGEABLE", &[second, first.clone()]);
        let state = judge(&ended, &CHECK, None, 1);
        assert!(matches!(state, State::Failed(_)), "{state:?}");

        let again = answer("new", "MERGEABLE", &[first, queued]);
        let state = judge(&again, &CHECK, None, 1);
        assert!(matches!(state, State::Waiting(_)), "{state:?}");
    }

    #[test]
    fn a_conflict_ends_the_wait_once_github_had_time_to_see_the_push() {
        let conflict = || Ok(answer("new", "CONFLICTING", &[]));
        let answers = vec![conflict(), conflict(), conflict()];
        assert_eq!(code(answers, &CHECK, Some("new")), 3);
    }

    #[test]
    fn without_a_pull_request_it_does_not_wait() {
        let none = Err("no pull requests found for branch \"b\"".to_owned());
        assert_eq!(code(vec![none], &CHECK, Some("new")), 4);
    }

    #[test]
    fn it_gives_up_and_says_what_github_had() {
        let unpushed = || Ok(passed("old"));
        let (code, text) = watch(unpushed, || {}, &CHECK, Some("new"));
        assert_eq!(code, 4);
        assert!(text.contains("new") && text.contains("old"), "{text}");
    }

    // Each has a result of its own, and only one of them holds a merge.
    #[test]
    fn linux_and_windows_are_not_taken_for_one_another() {
        let windows = run_of(&WINDOWS, "COMPLETED", "FAILURE", "2026-12-25T01:15:19Z");
        let both = || {
            let runs = [windows.clone(), check("COMPLETED", "SUCCESS")];
            vec![Ok(answer("new", "UNKNOWN", &runs))]
        };
        assert_eq!(code(both(), &CHECK, Some("new")), 0);
        assert_eq!(code(both(), &WINDOWS, None), 1);
    }
}
