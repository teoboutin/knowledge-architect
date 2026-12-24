# Record review: command line, targeted mutation, gates and xtask

Revision 20b86e54d, pool slot 28, Linux, debug build. Commits 6e21ad12e, ea5aebd2a, 3efef1024, 8b2090b4f, 540ef2f59, each against its parent.
I received copies of some of the owner's messages (Q1515 to Q1523) with the assignment. They did not change my starting point beyond Q1515 and Q1517.

Questions: is each statement true today, was knowledge lost, is the owner credited exactly, do citing places still hold, was an issue closed too early, can a newcomer use the pages?

## Findings, most serious first

### 1. Two places say the opposite of the software about where `mutate` starts (demonstrated)

3efef1024 made `klarch mutate` start at the root of the project. Two texts written for the older rule remain.

- `klarch mutate run --help`, from crates/mutate/src/lib.rs:79-82: "the top of the Git worktree for `klarch mutate`, the project's root for a project's own program".
  ea5aebd2a wrote it, and 3efef1024 did not change it. Agents read this one.
- crates/cli/docs/design/command-line.md:82, "### `mutate` and `init` never look for one [manifest]", and line 84, "`mutate` works on the Git work tree and
  takes everything else from its arguments". `mutation_root` in crates/cli/src/cli/project.rs searches for `knowledge-architect.toml`.
  docs/design/components.md:135 has a weaker form, "It takes everything it needs from the command line".

Tried in a repository with README.md at the top and proj/knowledge-architect.toml, proj/README.md. From proj/sub, `--file README.md` mutated proj/README.md.
Someone who follows the help names the wrong file. The tool prints a note when both exist.
`design@mutate@paths-start-at-the-project` and the README are right.

What is true: `mutate` needs no manifest, does not read it and skips the version check. It does look for the file.

### 2. Exit code 2 has a third case the design leaves out (demonstrated)

`design@cli@exit-code-ladder` names two cases of 2 after a write: "The command had finished and nobody read its output", or the first write failed.
`klarch new-component crates/w --description w | true` gives 2 with the component in the manifest and on disk and AGENTS.md out of date.
`check` then fails. The command had not finished. cli-today.md, defect 5, reports this. No design, README or issue holds it. The README says it for `init` alone.
It needs a sentence in the subject and an issue, or a repair.

### 3. An issue still argues from the refusal of a pipe (demonstrated)

crates/knowledge/methodology/docs/open-issues/a-command-chained-after-a-failing-check-recurs.md:75-78 records that a retrospective made no proposal "since `cargo x gates` already
refuses a pipe". 540ef2f59 removed that. The issue is about exactly the chain that is now accepted, so its reader would count on a protection that
is gone. It cites no identifier, so no check finds it. Its candidates do not mention the new last line either.
The handbook's setup.md:178, "A tool may still refuse a pipe", is general and does no harm.

### 4. The proposal on exit codes contradicts its own rule

`issue@cli@which-code-when-nothing-is-found` proposes: a command that searches gives 1 when it finds nothing, and one "that shows a whole collection or acts on nothing gives 0".
It then says that "Only `partition` breaks that rule clearly, so change it to 1".

- `partition` shows a whole collection, so the rule gives 0 and not 1.
- `issues` without a filter gives 1 in a project with no issue (tried).
- `history squash-scattered --fixups` with nothing to fold gives 1 (tried), and acts on nothing.

The owner has to agree to this change, so they would decide on a wrong count.

### 5. The README lists a command that does not exist

crates/cli/README.md:128 gives `tripwires` the code 1. The command was removed, and `klarch tripwires` gives 2, "unrecognized subcommand". ea5aebd2a added the row.

### 6. The owner's words, where something fell away

- **A condition dropped.** `design@gates@a-project-holds-its-gate-list`: 'In a project written by agents "it can become hard for me" to find how to launch every test suite.'
  The owner wrote "In particular in a project developed by agents, **if tests get all over the place**, it can become hard for me", and added
  "the same can happen in any large project, agents or not" (codex L27742).
- **An objection missing.** Same subject, on `commits`. The two quotations are exact. Between them the owner said: "In any case this gate has the defect that it does not show the same
  behavior once on main than on the brannch. This is quite weird for a gate." (L75076). That applies to consumers too, and no maintained page has it. It
  belongs here or in `issue@knowledge-architect@which-historical-checks-justify-their-cost`, which leaves the consumer default open.
- **A hedge dropped, minor.** "None of them is mandatory, as the owner has pointed out." They wrote "not mandatory at all actually iirc" (L28608). The statement is true of the code.

I compared these with the transcripts and found them exact: Q569, Q1517, the quotation on `Cli::parse`, Model/Logic/Input/Render, `history` outside a project, too many subcommands,
`--merge-ready`, cross Clippy, the cache option, "routinely perform", Q1332 to Q1334, the overuse of `mutate`. Words from before 24 November survive only as copies by agents, and I compared those
with the history reports alone.

### 7. The list issue says too much about the repaired verdict

`issue@mutate@a-list-of-mutations-runs-as-a-loop-of-the-session` ends with "An empty test selection no longer gives a verdict." That holds when the command is `cargo test` or nextest itself. With
`sh -c 'cargo test nosuch'` the line is `SURVIVED, but the output shows that no test ran`, exit 0. The same holds for `timeout 60 cargo test nosuch`, the form the README recommends (both tried).
`design@mutate@report-not-gate` states the limit correctly. Whoever designs the unattended list starts from the issue, and needs it there.

### 8. For the final commits

- `klarch commits 2f33e74eb..HEAD` reports CHANGELOG.md out of date at 8b2090b4f and 540ef2f59, besides the expected headings. 20b86e54d repairs it later. Fold it in when the commits are regrouped.
- The message of 540ef2f59 still says "A question for the owner". They answered in Q1515.

## Issues that closed

None of the closed ones hides an unsolved problem that matters, as far as I could establish.

| Issue | What I found |
| --- | --- |
| Filter without a test, failing environment | Solved for direct commands, tried. The limit is in the design. |
| Target directory, false verdicts, creating a file, precautions | Moved to the README or to another issue |
| Reused process number | In the liveness issue, with the way back |
| Two signs, symbolic link | In the README and the design as limits |
| Test as root | Changed in 3efef1024. I did not run as root. |
| `--full` without a test | A test exists, `full_streams_a_gate_s_output_beside_the_extract` |
| Edit behind a mark in a submodule | Stated as a limit of `clean` |
| Fake program busy | The cause is in a comment of the test. The history report found no failure since 25 November. |
| `--locked` twice, tip alone, typed forms, partial write | Answered in the design, or replaced by a new issue |
| No pipe refused outside Unix | Gone with the refusal |

The last one also held a second defect, a character cut in two on a Windows console. It was dropped without a word. The standard library of Rust 1.98 keeps an incomplete character for the next
write (library/std/src/sys/stdio/windows.rs), so that lead seems wrong anyway. Not tried on Windows.

Shortened issues kept what matters. One detail is gone from the merge predicate: the name `gh event listen`, and its event `com.github.pull_request.check_suite.status.changed.v1`. The text says only that "an event" exists.

## Knowledge from the reports that reached no page

- `transcript search` cannot search one session. Both reports saw people try it, on four occasions in one count. No issue has it.
- Causes dropped by `transcript list` and by `commits` without Git (cli-today, defect 6). No issue found. I did not try them again.
- thaum still runs its own copy of the gates, so the sharing that motivated the library has not happened there. The old subject said so. A methodology issue still mentions it in passing.
- `mutate` passes `RUSTC_BOOTSTRAP` on and `gates` removes it. The old subject explained the difference: both halves of the comparison see it. Nothing does now. Low value.

## What withstood the trials

- **Nested repository.** Eleven command lines refuse with 2 and name both places. `history` and `mutate` run.
- **Newer manifest with an unknown key.** The two versions come first.
- **Codes for "nothing found".** All the rows I tried are right, except `tripwires`.
- **Verdicts.** Caught, survived, ignored test, no baseline, hidden pipe, abort under Cargo, build failure with and without a probe, SIGKILL of the command, file put back meanwhile, repeated text.
- **Stopping.** SIGINT gives 130 and SIGTERM 143, with the file intact. After SIGKILL the next run is refused and `restore` gives back the exact content. During the baseline only `--discard` is needed.
- **Gates.** Last line, failed and not reached gates, removal of old logs, a report kept in target/gates/run.txt, exit code 2 outside a project, marks, `GIT_INDEX_FILE`, ignored sources.
- **Grounding.** The rustdoc table, the table on `git apply`, file times and test selection with `cargo test` all repeat. nextest is not installed here.
- **The count of 494 in 802 calls** looked suspicious, since the same report has 494 survivors. A count of my own with a wider pattern gives 572 of 907, the same share.
- **Citations.** No maintained file cites a removed identifier. Old ones remain only in material of plans, which is history. I read the argument at the places that cite `exit-code-ladder`, `the-commands-are-a-library-module`,
  `a-local-task-is-the-maintenance-tool-s`, `merge-checks-behind-one-flag`, `restore-by-comparison`, `hard-kill-leaves-the-command`, `ci-flag-for-ci-only-requirements` and `checking-contribution-history` in the design and issues.
  They hold. Citations in code comments I only listed.
- 39, 13, 32, 50 and the other tests of gates, mutate and xtask pass.

## For a newcomer

The titles are questions a reader would ask, and each page opens with a case. Two small obstacles:

- "Q570", "Q572" and "Q569" in command-line.md mean nothing without the plan, and the page does not say where they come from.
- The answer to "where do paths start?" is split between two pages that disagree (finding 1).

## Not examined

Windows, macOS, a real GitHub run, nextest, running as root, a sparse checkout, a submodule, power loss. CI counts and transcript counts other than the one above were compared with the reports only. I read the code of dispatch, gates and mutate to check the text. I did not review it for defects.

One command of mine was refused by the harness, since it combined `rm -rf` on a scratch path with a shell script. I did the trial in a new directory without deleting anything.
Trial projects remain in this scratch directory. No process of mine is running.
