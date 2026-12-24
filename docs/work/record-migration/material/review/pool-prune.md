# Review of 064fd04a8 against origin/main

Received besides the assignment: the owner's global CLAUDE.md and AGENTS.md. No conversation of the author.
Trials: t.sh and t2.sh here, in a throwaway repository, since deleted. The real pool was never touched.

## Findings
1. Prune does not look for programs (gap, not a regression). A released slot 1 with a `sleep` in `1/sub`:
   `prune --slots-only --unused-for 0` printed "removed slot 1", exit 0; the process lived on in a deleted
   directory. `--dry-run` did not mention it. With a program creating files under `target/`, Git failed with
   "Directory not empty", forgot the slot, and left the files. Help, README and Contribute do not say so.
   Agents are now told they may run this without asking. A real age (days) makes it unlikely; `0` does not.
2. Nothing tests that release prints the warning or keeps exit 0 when it warns. Mutations in release.rs, both
   SURVIVED 671 tests (pool, cli, testing crates): the print loop made `warnings.iter().take(0)`; an exit 1 whenever
   warnings exist. Also survived: `path.canonicalize()` made `path.clone()` in processes.rs (93 pool tests).
   It protects only an unresolved pool path; through a symlinked checkout the real command did warn.
3. The search is only available after the point of no return. contribute.md: "Release the slots once nothing runs in
   them" and the help "Release only once every ... command ... has stopped" give no way to check first. A second
   release says "no lease was ended" and does not search again, so a lost stderr is lost for good. The recipe
   now exists only in this repository's grounding, which consumer projects do not receive.
   The review method does say what follows, so this is a risk, not a contradiction.
4. Existing defect, not from this commit: when a file cannot be deleted and `.git` survives, prune omits "Git no
   longer lists it. Delete what is left". Case: a mode-555 directory in the slot. `list` and the next prune no longer
   show the slot, its files stay. `forgotten` tests for `.git` in the directory. slots.md says "`prune` then says what is
   left to delete by hand", which is false here.

## Withstood
Held slots; unused pool (writes nothing); dry run then real run, same slots and takes; report kept by --slots-only,
also for a held take; symlinked scratch directory (link removed, target kept; dry run gives the target's size) and
symlink in a slot; 40 concurrent take/prune pairs, no lost checkout or scratch.
Warning: subdirectory, checkout reached by symlink, own shell omitted, pipe sibling `cat` named (documented), partial
release, second release silent, bwrap --unshare-pid and --unshare-user both announced. A program with only an open file
is missed, as documented.
Mutations caught: slots_only ignored; dry run removing slots; dry run removing takes; own shell named; only the slot
root matched; one namespace enough; slots_only and dry_run swapped in the CLI.
Closed issues: each consideration is answered in slots.md or the grounding. Nothing lost.

## Not examined
macOS, Windows, a real Codex sandbox, WSL. A prune killed midway was reasoned about, not run. The order
"search before the first lease ends" is right by reading and untested.
