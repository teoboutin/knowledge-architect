# Review of the last repairs (096d98977, fdecbae26, eadc8e946) at acf90fa70

Questions: does the mutated file always come back; does the printed reversal undo only the mutation; are verdicts wrong or
silent; do transcripts lose, double or misattribute messages; are unreadable goals treated sensibly; can a command that writes
or judges slip through with a foreign build. The owner's own messages were copied into my context. I had not seen the
conversation that produced the work.

Nothing found should hold the merge.

## Findings

1. **`init` declares the wrong base in a clone whose default branch is `develop`** (reproduced; regression of eadc8e946;
   crates/cli/src/create/command.rs, `integration_branch`). Origin has `main` and `develop`, its HEAD is `develop`. A plain clone
   has only `develop` locally. The manifest now gets `base = "origin/main"`. By reading, the previous code gave `develop`.
   The gates and history commands then compare with main. `init` prints the choice and how to change it.
   `refs/remotes/origin/HEAD` names the remote's default branch and is not consulted. Not tried as a repair.
2. **`id` still fails with a foreign build of this repository** (reproduced in a clone; exit 2, "138 finding(s) ... `cargo klarch
   check` reports them"). The same command in the build's own checkout answers. crates/knowledge/check/docs/design/prose.md says
   `id` runs. Probable cause: the compiled-in paths no longer mark the checker's sources, so their string literals count as
   references. It fails loudly and gives no wrong answer. `show`, `issues` and `anchors` gave output identical to the own build.
3. **A background process's late output is dropped with no word** (reproduced). `sh -c '(sleep 2; echo "test result: FAILED...") &
   echo "test result: ok. 1 passed..."'` gives "SURVIVED, 1 test ran and passed". In crates/mutate/src/command.rs `follow`, leaving
   after LINGER passes `cut_short = false`. Constructed; the one second limit is documented in the design, the verdict is silent.
4. **With two files of one Codex thread, agents attach to the first path only** (reproduced with synthetic files). `archived_sessions`
   sorts first, so the active, longer copy is `#2` and lists 0 subagents. Nothing is lost: they are under the other handle, and a
   note names the second file. The owner's real store (227 Codex files) has no duplicate id.
5. `--patch` that removes a line starting with `-- ` (SQL, Lua) is refused as naming another file (reproduced). Refused before any
   write. `--replace` works. I did not check whether this predates the branch.

## What withstood the challenge

- Mutate: normal end, --build, a command or a probe that cannot start, a closed reader, a stalled reader with SIGTERM and SIGINT, each with
  and without --build (restored in 0.6 s), a stalled reader with no signal (restored at 10 s, and the verdict says the output was cut
  short), a reader resuming after 3 s (complete verdict). 150 runs signalled at random moments: file and record clean each time.
  After a signal with a stalled reader the process itself waits for the reader, with the file already restored.
- Reversal: 40 of 42 trials ran `git apply -R -p1` and left exactly the user's edit: top and nested project, pkg/pkg, a/, b/b/,
  spaces, accents, dates in names, CRLF, no final newline, three patch header forms. The other two are finding 5.
- Transcript: an independent count of owner messages in the real Codex store equals the tool's (644). No reversed ordinals,
  images or repeated items occur there, so those paths rest on the tests and synthetic files.
- Goals: `generate` refuses with exit 2 and writes nothing for a missing id, a duplicate, level two, level four and bad UTF-8. First adoption with
  level two goals writes that the titles are missing and why, and tells to run `generate`. I did not get to a passing `generate` after the repair, because my trial project
  had another finding.
- Foreign build: check, generate, commits, model, setup and history move-commits refuse. history reword --apply and worktree take/release
  write and are allowed, as the design table says. squash-scattered, migration and new-component by reading only.
- Runner script: relative and absolute deps, spaces, doctest directories.
- Test suites of mutate, transcript, testing and xtask pass. I did not run the whole gates, Windows or macOS.
