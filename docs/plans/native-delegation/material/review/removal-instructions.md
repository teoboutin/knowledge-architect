# Review of the changed agent instructions at b12a4c865 (against origin/main 3073f9161)

## Questions
1. Can a session act on the changed passages as it reaches them, in particular how to tell that an agent's work has stopped and what to do when it returns nothing?
2. Do the instructions still send anyone to a command, tool or record that is gone?
3. Do they fit the projects that receive the handbook, beyond this repository?

## Conclusion
Mostly yes. Two passages need correcting: the check before releasing a slot can give a false all-clear (1, 2),
and setup.md names an argument this branch removed (3). An older dead reference survives in release.md (4).

## Findings

### 1. The new text no longer says to check that the agent itself has ended (demonstrated; lost condition)
review.md, "Collect the report before releasing the checkout".
- origin/main: "Check that the agent and the commands it started have ended."
- Now: "a command can outlive the agent", then `find`, then "Once nothing needs the slot, end the take".
- A harness agent has no process of its own in the slot between commands. My own case shows it: while I was working
  with this slot, before I started any probe, the `find` run from my scratch directory listed nothing.
- Case: an agent is quiet and has no report. The session runs `find`, sees nothing, and releases. The agent's next
  command lands in a slot that the next take may have reset and leased to someone else.
- "Once nothing needs the slot" covers this only by inference, and "This misses a command that uses the slot from
  elsewhere" names a different gap.
- What would settle it: restore the agent as a separate thing to check (the harness reports it as finished) before
  looking for commands.

### 2. In a Codex sandbox the command always reports nothing (demonstrated)
Tried with `codex sandbox` 0.179.0 (no model involved), and with `bwrap --unshare-pid --proc /proc`.
- A `sleep` worked in a directory. The host listed it. The same `find` inside a Codex sandbox printed nothing, exit 0.
- The sandbox has its own PID namespace, so it cannot see another agent's processes. The text says "On Linux" with no
  such limit. The handbook addresses Codex sessions and mentions `workspace-write` in setup.md.
- Mitigation: a `setsid` child started inside a sandboxed call was dead when the call returned. So leftovers are less
  likely there. A command still running in another agent's call was live and invisible. Not tried: a real Codex
  session with agents, or a session with full access (which should see the host).

Smaller traps in the same command:
- Output is bare `/proc/<pid>/cwd` lines. Nothing says how to see what a process is (`ps -p <pid>`) or what to do with
  a survivor (ask its agent to stop it, wait, or stop it).
- On this machine it exits 1 whether or not it finds something, since other users' processes are unreadable. Claude Code shows that as
  a failed command. Empty output, not the status, is the answer.
- A trailing slash in `<checkout>` matches nothing, with no sign of a mistake. Pasting the path `take` prints works;
  `take` also resolved a symlinked project root to its real path.
- macOS and Windows readers have no route. Before, the sentence was general and applied to them too.

What worked: it finds a `setsid` child, one below the slot, and one whose directory was deleted. It misses a process
elsewhere that holds a slot file open, as the text says. Run inside the slot it lists itself, as the text says.

### 3. setup.md tells a custom binary to pass a "command prefix" that this branch removed (demonstrated)
setup.md, "Choose the project command and authority": "pass its linked library inventory, extensions and command
prefix to `cli::Embedding::dispatch`. Use the same prefix and package for any gates".
- The branch removed `Embedding::prefix` (crates/cli/src/cli/dispatch.rs), its use in the scaffold and its paragraph in
  crates/cli/README.md. The setup passage is unchanged. A reader who follows it has no field to set.
- The gates' `Checker` still has `prefix` (crates/create/src/scaffold/xtask-main.rs:47), so "the same prefix" now
  refers to nothing. This page is delivered to every consumer.

### 4. release.md still describes a request format that is gone (demonstrated, older than this branch)
Step 9: "Include .knowledge-architect/changelog.md in `standards` and name all its predicates and the exact range in
`basis.additional.changelog`."
- Nothing in the source at origin/main or HEAD reads such fields. An archived review report
  (docs/plans/engineering-knowledge/material/review/roles-history.md, section 2.5) already found this and attributes
  it to JSON removed in 5f883f650. This branch edits the same file for the same reason and leaves it.
- The need remains: a reader must get the changelog standard, its predicates and the range since the last tag.
- Minor, same file, step 5: "`AGENTS.md` and `cargo klarch --help`, `cargo klarch --help`" repeats itself. Also older.

### 5. Smaller points (risks and opportunities)
- **Git status misses commits.** "Before you commit again, look at `git status --short`" does not reveal a commit an
  agent made. The recorded incident included `git commit` in the principal checkout. `git log -1` would show it.
- **Whose change is it?** "Ask it about anything you did not write before removing it." In the principal checkout the
  change may belong to another session. The text does not say to leave it when the agent did not make it.
- **No report and no way to continue.** The advice stops at "continue the same agent". It does not say what to do when
  that fails. Relaunching with what was saved, and counting the question as unanswered, follows from elsewhere.
- **Memory limit.** `MemoryMax` leaves swap out. With `MemoryMax=200M` a 600 MB allocation survived here, using
  swap. The limit still protects the session. Inside the Codex sandbox `systemd-run --user` failed: "Failed to connect
  to user scope bus". The grounding says this was untried. It now has an answer.
- `klarch partition --help` still says "without launching workers". Harmless.

## What withstood the attempt
- `SHELLOPTS=pipefail` before a command: Bash prints "readonly variable" and runs it without the setting, as stated.
- `systemd-run --user --scope --expand-environment=no -p MemoryMax=8G -- …` runs and passes the exit status through.
- `worktree take`, `list`, `release`, `transcript show --to-line`, `--subagents`, `--conversation`: help agrees with the text.
- The limits on launches, the running session noticing definitions and going back to an agent agree with
  the recorded findings. I did not launch agents to test them.
- The project map matches knowledge-architect.toml. The guide's sentence about the harnesses component matches its
  README. The release workflow's crate list equals the 14 publishable packages. `cargo klarch check` passes.
- No live reference to MCP, journal, operation or the orchestration crates in AGENTS.md, the handbook, roles, guide,
  README.md or the scaffold. `introduction.txt` and `previous.txt` still name `guidance`, `orient` and MCP tools. They only recognise old
  blocks during an upgrade: `setup --apply` on an old-format project refused and pointed to `--handbook`.
- In a project made with `klarch init --docs-only`, review.md and setup.md arrive with the project's own command and base,
  with no comment lines and no citation of our records.

## Not covered
- A real Codex or Claude Code main session following the passages, macOS and Windows, and a full `init` with the Rust
  scaffold (my scratch directory has a Cargo.toml, so it refused).
- I read the design and grounding behind the passages after forming findings 1 and 2.
- The feature worktree had uncommitted edits, review.md among them, when I finished. I did not read them. Check
  findings 1 and 2 against them.

## Processes and files
All probes are stopped. Trial projects are in `p/` and `legacy/` in the scratch directory, each with its own Git
repository. The slot's files are unchanged apart from its build directory.
