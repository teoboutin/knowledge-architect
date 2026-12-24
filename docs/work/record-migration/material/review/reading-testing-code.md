# Fourth code review: transcripts, goal titles, testing, cargo-reader

Revision 586ffa0fd, slot 21. The owner's messages to the coordinator were copied into my context as background. They gave no conclusion on this code.
I did not have the conversation that produced the work. The slot held a klarch built from an earlier commit, so I rebuilt before relying on any result.

## Questions

1. Transcripts: can an answer leave something out, or name the wrong author, without saying so? Are the rows, dates and messages of `list` right now that agent files are only counted? Real sessions, damaged and unreadable files, an agent's own session, a running session, both harnesses, memory.
2. Goal titles in AGENTS.md: odd titles, no goals, split register, unparseable file, through `generate`, `generate --staged`, `check`, `init`, `setup --handbook`.
3. Testing: did a removed test or mock protect something? Do new assertions fail on the mistake they describe? Does the documented example work?
4. cargo-reader: does the matcher agree with Cargo?

## Findings

### 1. A Codex loss that hides the owner's words no longer says so (demonstrated on a synthetic store, medium)

4915f816d moved several Codex gaps from "report this, it could hide a message" to a plain note. Two of them drop messages.

- Two files with one thread id: `crates/transcript/src/command/history.rs:179` drops both sessions. `search` for words the owner typed in them prints "no line matches". `show codex:<id>` prints "no session is named". The only sign is `# Codex, duplicate thread id: 1, first at <id>`, which does not say that both sessions were left out.
- A repeated or reversed ordinal: `reader/codex.rs:94` returns before reading the line. Two owner messages were missing from `show`. The only sign is `# Codex, repeated or reversed ordinal: 2`.

The design table in the-transcripts.md puts "a hole in the file" in this class, with the reason that a running session looks like one. A running session produces neither case. Unreadable files get "could not be read, so nothing below comes from it". These cases need words as clear.
The tests codex::duplicate_thread and codex::missing_and_repeated hold the dropping itself, so that part is deliberate. No session on this machine has either case.

### 2. An empty `search --role owner` does not say that other words of the owner were skipped (demonstrated, medium)

The label `owner` leaves out `owner-queued` (typed while the agent worked), `owner-answer`, `owner-command`, `owner-shell` and `owner-interrupt`. On this machine 116 lines are `owner-queued` against 1810 `owner`.
Synthetic case: the owner queued "never publish on friday". `search 'publish on friday' --role owner` exits 1 and hints at --subagents, --all-projects and letter case. It does not mention roles. Without --role the line is found.
`command.rs:690-701` suppresses the tools hint when a role is given and adds nothing for roles, --tool, --branch or --since. The design says that `list` and `search` "name what they left out, with the option that adds it". --branch is known to miss sessions, and an empty answer under it does not say so either.

### 3. `setup --handbook --apply` can write a wrong goal list and exit 0 (demonstrated, medium to low)

`goal_titles` says "Every writer refuses such a tree first, so no committed list lacks one silently". `generate` and `generate --staged` do refuse. `create/setup/adopt.rs:propose` does not.

| docs/goals.md | AGENTS.md after setup, exit 0, no message |
| --- | --- |
| one good goal and one without a slug | lists only the good one |
| not UTF-8 | "The project has recorded no goals yet." |
| two goals with one id | lists both under the same citation |

`init` over a goals file with a goal lacking its slug also leaves "has recorded no goals yet", but it prints the finding and exits 1. The next `check` names the goals file in every case, so the error does not last once somebody runs it. The comment is false as written.

### 4. The matcher disagrees with Cargo on a pattern that opens with a repeated `**/` (demonstrated, low)

4,000 random lists plus 46 chosen ones, against `cargo package --list` of Cargo 1.98.0. The commit says one kind of difference is left, and the grounding says "The one difference we know is the unclosed `[a-*`". There are two more.

- `**/**/CHANGELOG.md`, `/**/**/CHANGELOG.md`, `**/**`, `/**/**`, `/**/**/`: Cargo matches, we do not, in `include` and in `exclude`. Under `include = ["**/**/CHANGELOG.md"]` the check would say that a packaged changelog is not packaged. In `tokens` (include.rs), the second `**/` pops the RecursivePrefix and pushes RecursiveMiddle, which needs a leading `/`. `docs/**/**` agrees.
- The list `? `, `/sub*docs{,a}`, `!*{*,x}` gave Cargo 00000 and us 00010. Reduced to `*{*,x}` alone, both agree, so I did not isolate the cause. A likely one is that expanding the group makes `**`, which Cargo parses as two separate stars.

Every other difference was the documented unclosed range. The bracket that matches `/` is right.

### 5. Smaller points

- **Quoted transcripts look like entries (risk).** `show` in text prints each message as it is. An agent message holding a line `[L99 owner 2026-12-01 10:00]` reads as a new entry by the owner. One real agent message here has such a line. `--json` is not affected. It matters most for `--conversation` saved to Git.
- **A Codex message of the owner with an image loses its text (risk).** `content()` returns nothing when one piece has no text. The header reports "unsupported message content" with its line, so it is not silent. The Codex program knows a `local_image` kind. None of the 696 stored user messages here has one.
- **An answer whose key is not the question** prints `answer: ` with nothing behind it (`render_answers`). None of the 24 real answers has this.
- **A last line without a timestamp** puts the session at the bottom of `list`, drops it from --since and includes it in every --before. No real session has this.
- **Deleted sessions.** The harness deleted the files behind 262 prompts of this project, mostly from before 10 November. The README says so. The hints of an empty answer do not.
- `show <unknown>` does not mention --all-projects.
- A goal title that contains `{{command}}` is replaced by the command name in AGENTS.md. A title such as "1. Numbered" becomes a nested list.

## What held

**Transcripts**
- The harnesses' own prompt histories served as an oracle. All 644 Codex prompts and every typed Claude prompt whose session still exists were found under an owner label. Only slash commands such as /exit and /rc were missing, and the harness does not store those in the session.
- `list` against an independent count of agents, first and last dates, owner lines and compactions: 671 of 671 files with one session agree. In the two files with several sessions the sums agree. The running session was left out of this comparison.
- `list` takes 4.3 s and 415 MB here, 5.1 s for all projects. The slot's older build, of unknown commit, took 20 s and 1.0 GB. `show --subagents --tools --full` on the largest session (389 MB of agents) peaks at 755 MB, on the largest Codex file (328 MB) at 249 MB. The worst case, `search --all-projects --subagents --tools .`, peaks at 1.9 GB.
- My own session, running: opened as `<session>/<agent>`. The task is `dispatch`, the owner's copied messages are `injected copied-message`, none is `owner`.
- Unreadable project directory, session, agent and Codex file, a damaged line, a lone surrogate and a half-written last line are all named, and the other sessions are still listed.
- `--redact` over three long sessions, 340 MB of text and the same in JSON: no home path, user name in a path or host name left. What remained were made-up examples and glob patterns such as `*home-<user>-dev`, which have no leading separator.

**Goal titles**
- No goals, groups, split register, unlisted document, link and image titles, Unicode, `<!--` and closing hashes give a sound list. `check` reports a stale AGENTS.md. `generate --staged` uses the staged goals. An unparseable file is refused with nothing written.

**Testing**
- Findings of `klarch check` over the mocks `unsound` and `planted` are the same before and after the removals, except for the number of files. For `unsound` this shows phase 2 only, since the run stops there. The one declared issue group that went is also in `dirhome`, where --group is tested.
- Mutations, each noticed by the intended test: --offline removed from `changelog`; `commits` not printing findings; flags not passed to Cargo; a bracket that does not match `/`; an unanchored path keeping its repair in an `all` file (a removed test claimed this one); agents not counted; a file with several sessions counted wrongly; duplicate threads kept; ordinals ignored; group titles of a split register.
- The documented example, copied from the crate documentation into a crate outside the repository with the four files and one wrong file, compiled and passed.
- The suites of testing, cargo-reader and transcript pass.

## Not covered

Windows and macOS. A Codex session while it runs. The scaffold test with a withdrawn version. I did not rerun each of the 14 removed tests against a mutation of its own; I read each against the table that compares the whole run, and tried one.

Scripts are in this directory: hist.py (prompt history), syn.sh and syn.py (synthetic stores), goals.sh, mut.sh, fz/ (Cargo comparison), ext/ (extension author). I deleted the outputs that held private text.
