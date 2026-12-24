# Review of the first stage: how do our Git tools avoid losing someone's work?

Read at 414a64ba2 against origin/main, in pool slot 1. Git 2.53.0, with 2.40.0 and 2.43.0 for some trials.
My context held a few owner messages copied from the coordinator session and the project's AGENTS.md. It did not
hold the discussion that produced the work. I read the evidence reports after the new text.

"Demonstrated" means I ran it or read both sides. "Suspected" is marked.

## Verdict

The answer is sound and much easier to find than before. The retired holder arguments can go, and deleting both issues was
right. Correct these before the owner reads it: F1 to F5. F6 to F10 are smaller.

## Findings, most consequential first

### F1. The clean-up command that Contribute tells people to run may not work. Demonstrated.

Contribute says "run the command the rewrite printed to drop its backup". The rewrite prints
`klarch history backups --drop <ref> --apply` (crates/version-control/history/src/rewrite.rs, line 133). Projects are taught
`cargo klarch`. On this machine the bare `klarch` on PATH is 0.10.0 and answers "unrecognized subcommand 'history'". Without an
installed binary the shell finds nothing. A 0.12 binary would run the old rule, by the changelog, and refuse. Other messages for
the user, in the checker, say `cargo klarch`.
Consequence: the step fails at the one moment the design relies on, and backups pile up again.
The undo line is not affected, since it uses plain `git`.

### F2. The quotation that sets the limit has lost its condition. Demonstrated.

keeping-work.md quotes the owner: "git can delete data [...] itself, we have no reason to be more conservative when we are
the ones driving git". The original (codex L42361, 19 December) is: "Data being lost due to adversarial conditions is sometime
ok too. git can delete data **or unexpected behavior for a user under adversarial conditions** itself, we have no reason
to be more conservative when we are the ones driving git."
The ellipsis removes "under adversarial conditions". loss-history.md has the same ellipsis but keeps the sentence before it.
A reader could use the short form to justify a loss in ordinary use.
The conclusion has better support that the page does not give: the owner approved "Beyond that, be no stricter than Git
itself" as Q1493 on 23 December, "yes I think your proposal is a good improvement". Restore the condition and say that the
four limits were our proposal, which the owner approved.
The other quotations match their sources: "infinite adversarial cases", "fully throwable", "a scratchpad that gets deleted
on a timer", "not worth preserving on time scales".

### F3. The repository guide now gives two opposite instructions. Demonstrated.

.knowledge-architect/guide.md point 2 opens with "No operation that can lose content, committed or not" and sends the
reader to `design@knowledge-architect@no-operation-loses-content`. That subject counts "a history edit that drops a commit no other
reference holds" as loss. The same point ends a bullet with "Keep the original commits reachable under the no-loss rule
above". The edited bullet, a few lines later, says of the backup "Drop it once you have checked the result". After a reword the backup is normally the
only ref to those commits. An agent that follows the first refuses the second.
The plan defers the root subject to its own part. The guide is what sessions act on, and it changed here. One clause would settle it
meanwhile: the backup of a checked rewrite is outside that rule.

### F4. Two rows of the opening table do not support what the page concludes. Demonstrated against the evidence.

- **The second row's answer does not answer it.** The problem is agents typing `git checkout`, `git rm -f` and
  `git reset --hard`. The answer given is that our rewrite commands need a clean tree. The row itself says that none of the cases came
  from our commands, so that check would have prevented none of them. What addresses them is the guide's
  rule on operations with uncommitted changes, which the page never mentions. A reader concludes that the problem is handled by a tool.
  It belongs also under "Where work can still be lost".
- **"Destroyed their own unsaved edits ... five cases"** counts too much. For 13 and 30 November the evidence says "Only the
  agent's own discarded edit went". The owner said of the second that losing content "was actually the point of the command here".
  Three cases had to be redone.
- **"Everything above used to follow from one rule"** reverses the evidence. loss-history.md says that the
  backup, preview and clean tree came from real problems, and "almost everything **beyond** that" from the rule.
  As written, the page also calls the parts it keeps products of the bad rule.

### F5. "Where work can still be lost" is incomplete, and "the four" makes it look complete. Demonstrated.

- **`prune`, and a take that retries, forget unrelated worktrees** whose directory is away.
  `issue@worktree-pool@pruning-worktree-records-forgets-a-worktree-that-is-away` records a trial where a commit was lost. It is missing from
  this list and from `design@worktree-pool@slot-pruning`. This is the one entry where our own command causes the loss.
- **The printed undo overwrites an ignored file**, per `issue@history@the-printed-undo-overwrites-an-ignored-file`. `old-head-kept` says so. The list does not.
- **"After a rewrite there is always one command that goes back"** is contradicted by the list's last item. A killed
  rewrite prints nothing, and its repair is a different command.

### F6. The new Contribute section: right purpose, three places where an agent has to guess

- **Scratch directories are named, but no action is given.** The bullet's title says to clear "slots, scratch directories and temporary
  branches", and its text covers a report and the slots. The only command that clears scratch is `worktree prune`, which acts on
  every released take in the clone and which the owner reserves. The closing caution argues against it, but the section
  does not name the command. Suspected risk: an agent runs `prune --unused-for 0` to clear its own scratch and deletes other sessions' reports.
  Say that scratch stays until the owner prunes.
- **"`history backups` lists the ones you missed"** is untrue in a shared clone. It lists everyone's: 156 in this one today. The branch in the ref's
  name is the only clue to whose it is, and the section does not say so. `--older-than 0d --apply` would take them all.
- **When?** The section comes last, after "retire the branch". By then the branch to compare may be deleted and
  the printed command far back in the session. The guide and the design mean right after the rewrite is checked. "Once you have confirmed the result" can
  be read as after the merge.
- **What to compare.** Comparing final trees misses a plan added and removed inside the branch. The same method says so
  higher up, but the new bullet does not point there, and the backup can be the last local copy. A link to "Prepare a history others can follow" would do.

"Look at what something holds before you delete it", leaving other sessions' work and asking the owner are clear and well placed.

### F7. Statements that the retired subjects left behind. Demonstrated.

| Place | What is stale |
| --- | --- |
| crates/testing/tests/history_reword.rs, line 4 | Cites `design@history@backups-drop-only-what-another-ref-holds`, which is gone. `check` cannot see it, since `knowledge-architect.toml` excludes crates/testing/tests. |
| crates/version-control/history/docs/design/general/every-command.md, line 54 | Argues that a failed `list_refs` "would show no other holder of a backup ref's commits". Nothing asks that now. |
| crates/version-control/git/src/refs.rs, line 21 | The same argument in the module comment. |
| crates/version-control/git/docs/design/general/what-the-library-offers.md, lines 60 and 68 | Describes `clean_untracked` as a current function with a contract for "other callers". It was removed. |
| crates/version-control/git/docs/open-issues/a-pathspec-variable-of-the-caller-reaches-every-invocation-but-the-clean.md | Lists `clean_untracked` twice, once in the table of invocations. |

### F8. The root and neighbours disagree with the new text. Demonstrated.

| New text | Elsewhere |
| --- | --- |
| A tree-changing rewrite: "Git would not overwrite an edited tracked file. It would refuse" | `design@knowledge-architect@history-edited-only-with-a-clean-tree`: such an edit "writes over working-tree content no commit holds". This is its first reason. |
| `slot-pruning`: the owner's reservation is "our reading", "may be stricter than needed" | `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`: "Only the owner can authorise pruning", with no such doubt |
| Grounding: `git worktree remove` deletes ignored files and hidden edits | `design@worktree-pool@feature-worktree-verb`: "plain git after those checks loses nothing". An issue records this one. |

The first two are not noted anywhere I found. Add them to the plan's note on the root, which mentions only `no-operation-loses-content`.

### F9. Grounding: the facts hold, but one page overstates how to repeat them. Demonstrated.

refs-and-collection.md says that git-facts.sh "runs most of them again". The script has no test of a symbolic ref, so nothing kept
reproduces the subject `writing-refs`. The retired design had scripts for it. The page also claims three versions for every
fact without a named one, while the old text measured the delete through a link, the create through a link and the chain of HEAD with 2.53.0 only.
I ran those with 2.40.0, 2.43.0 and 2.53.0 and **the claims are true on all three**, the differing create included (exit 0, 0, 128). I also confirmed on all three that
a linked worktree's HEAD alone keeps a commit through `gc --prune=now`. Adding a few lines to the script would close the gap.

### F10. Smaller points

- **Two rulings joined in one.** `release-relinquishes-the-slot` says that the owner settled the matter "once, for all slots, comparing it to 'a scratchpad
  that gets deleted on a timer'". The comparison dates from 5 December and concerned the clean of a slot, while slots holding edits were still skipped. The
  contract for every slot is of 18 December. There the owner gave a better reason: the idea that "deletion is an irreversible
  action that must go to the owner" was a wrong premise. Quote that one.
- **A limit was dropped.** The old text said that a transcript cannot guarantee a result that depended on outside inputs or on a
  nondeterministic command. The new one keeps only that an edit "can often be rebuilt". One sentence would keep a holder from relying on it.
- **`--unused-for` has no default, and the page no longer says why.** The old reason, that a run with no age would delete reports nobody
  chose to delete, rests on no incident but is a plain consequence. Someone adding a default would not meet it.
- **"backups are not worth preserving"** answered a question about a backup that only a slot held. The sentence is general enough
  to use, but the page could say so.

## The five questions

### 1. What was lost?

Little that matters. Besides F9 and F10, I looked for the reasons behind each of the ten removed subjects. The accounts of symbolic
chains, prunable worktrees, mutual backups and grafts served only the holder test, which is gone. The reason to avoid
`reset --hard`, the single command line, `--no-deref`, the race on older Git and the collection measurements all have a home. Old binaries and the
move of existing slots need no account now.

### 2. What is unsupported?

F2, F4, F5 and F10. These counts and dates hold:

- 156 backups for 43 branches, counted again in this clone. I did not check that 42 are gone.
- 14 free slots skipped and two built, in the commit message of 49f617e67.
- Nine subjects replace 18, and 294 less 18 gives the 276 that `check` reports.
- About 1,400 lines removed: 1,586 deleted and 170 added in 18f07a4f1.

Both grounding scripts ran and agree with the pages. A trial `reword` and `move-commits --onto` printed the backup, a one-line undo and the
clean-up command as described.

### 3. From titles to answers

| Task | Route | Result |
| --- | --- | --- |
| May I make `prune` automatic? | "How are old slots and reports cleared?" | Found at once. It gives the cost, the irreversible part and who decides. It does not warn that each run also forgets worktrees that are away (F5), which matters more if it runs often. The root answers more strictly (F8). |
| May I delete old backups? | "How does someone get back to the branch they had?", then "A backup is meant to be short-lived" | Found, from the internal heading more than from the title. Right answer. The guide's no-loss rule then says the opposite (F3). |
| May `move-commits` run with uncommitted edits? | "Why does a rewrite that changes files need a clean tree?" | Found, with the true reason. The root gives the old one (F8). |

The question titles work well for a reader with a problem. Among the older statement titles, still about 65 in these components, they stand out.
Repetition is slight: what a release gives up appears in the parent, in `release-relinquishes-the-slot`, in the root and in `take-resets-slot`. The
first two agree and link. The others belong to later parts.

### 4. Conclusions elsewhere, and the two issues

The two pages that used the retired subjects as examples were rewritten as past cases and still make their point. The other leftovers are F7 and F8.

- `backup-refs-of-a-branch-merged-by-rebase-accumulate`: right to delete. It asked for a rule or a procedure, and there are now both. The 156
  existing refs remain, and nothing in the repository says that their removal waits for the owner. Add a line to the plan.
- `a-create-over-a-symbolic-ref-...`: right to delete. The race is accepted in the design with a reason, and the measurements are in the grounding.
  It also held the only statement I found outside the plans that the owner requires Git 2.43.0, Ubuntu 24.04's, to work. Give that a home.

### 5. The Contribute section

See F1 and F6. I found no reading under which it tells someone to delete another session's work. The risks come from what it leaves unsaid.

## Not covered

I did not review the Rust changes or the tests beyond what the text claims, or run the test suites. I checked five quotations in the original sessions
and took the rest from loss-history.md. I did not verify the three uses of the undo, or the October case of overwritten scratch files. The kill during a rewrite and
the loss through `worktree prune` are taken from the evidence and the issues.
