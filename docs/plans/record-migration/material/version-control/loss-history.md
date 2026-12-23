# How the Git tools came to protect work from loss, and which problems were real

Read at 9daad69c3 on 23 December 2026 (pool slot 3). Questions: how the three crates `git`,
`history` and `worktree-pool` came to protect someone's work, and which problems stood behind
the protections. Second request, received during the work: do not count a test as evidence by itself.

Grades used below.

- **Happened**: an incident with a place to read it.
- **Asked**: the owner's words, read with the question.
- **Measured**: behaviour reproduced on purpose. It shows that Git does it, not that anyone met it.
- **Feared**: argued or attacked by an agent, no incident found.

Transcript references are `session Lnnn`, for `cargo klarch transcript show SESSION --from-line nnn`.
`codex` stands for `codex:01a27ad6-b575-76d1-a4c6-9d7154ca0a42`. `hist-1` is
docs/plans/history-commands/material/previous/transcripts/1.txt, whose own L numbers are used.
"Retro" files are in the owner's ~/Documents/retrospectives, archives/ or pending/.

## The account in short

Five problems were real.

1. Agents lost commits, or got lost, when they edited a branch's history. Recovery through the reflog was painful.
2. Agents destroyed their own uncommitted edits with `checkout`, `rm -f` and `reset --hard`.
3. Agents that shared a directory overwrote one another, or wrote into the main checkout from a scratch directory.
4. Reviews repeated by hand cost cold builds, and running many at once took the machine down.
5. A checkout kept "in case it holds something" stopped being usable, and a person had to clear it.

The first two led to the history commands' preview, backup ref and clean-tree check. The third led to one
scratch directory per agent. The fourth led to the pool. The fifth is the opposite problem, and it led the owner to
give up protection inside slots on 18 December.

Almost everything beyond that came from an unlimited rule, "no operation can lose content, committed
or not", which reviewers then applied to constructed cases. The owner has since rejected that
reading of the rule twice, in general terms (12 and 19 December, section 3).

## 1. History rewriting

### 1.1 Commits lost in a history edit

- **What could be lost, and how.** An agent rewrites a branch with an interactive tool it cannot drive, drops or
  misplaces a commit, and only the reflog still has it.
- **Status: happened, reported by the owner.** hist-1 L396, answering whether an instruction that avoids history edits conflicts with a
  new goal: "avoiding history edits was done because agents kept failing them, often losing commits in the
  process, then having to recover from reflog which is also quite a pain to use. If we ship worked methods
  and tools to do it, it will no longer be an issue."
  hist-1 L7, his opening: agents "have a hard time manipulating git history" since the methods are "based on
  interactive tools for humans". I found no dated incident of a lost commit. The nearest recorded ones, all from the
  removed issue `no-published-command-rewrites-a-branch-s-history` (`git show b29ea18bd^:docs/open-issues/no-published-command-rewrites-a-branch-s-history.md`):
  a thaum session's first cherry-pick replay amended the wrong commit; one run lost five heading lines of a
  message to Git's comment cleanup; the harness refuses `git rebase -i`; a scripted editor stopped twice on a
  generated file.
- **Tried and changed.** First a prohibition: do not edit history, or only with a clean tree. Then sessions wrote
  `filter-branch` and `commit-tree` loops by hand. Then the port of triocfd's `history` commands (5 to 7 December).
- **Still true under another solution.** Agents need a non-interactive way that shows what it will do, and
  a way back that does not go through the reflog.

### 1.2 The backup ref and the printed undo

- **Status.** Proposed by the agent (hist-1 L441), "old-head-kept agreed" by the owner (hist-1 L556). triocfd warned about the
  upstream and wrote a backup too (inventory in cf1143cf6, item A1).
- **It was used.** I found three real uses of the printed undo by a session, each within a minute or so of the
  rewrite. All three undid a wrong *result*. None recovered a lost commit.

| When | Where | Why |
| --- | --- | --- |
| 6 December | b6878ddf L8303-8304 | A search matched a message that quoted the subject, so the wrong commit was reworded. |
| 7 December | 137579f3 L1525-1526 | The shell expanded backticks in an unquoted heredoc. The message held test output. |
| 14 December | 79378b66 L4060-4061 | The same shell mistake. |

- **What matters.** The printed command was what they used. They did not look in the list of
  backup refs. The way back was needed for minutes. The search covered transcripts still on this machine, so three is a minimum.
- **Still true.** After any rewrite, the agent must be able to see the result and go back in one command.

### 1.3 `backups` refuses to drop a ref that alone holds commits

- **What could be lost.** An old version of a branch, when its backup ref is dropped.
- **Status: feared.** Origin: a design-conformance reviewer of the plan applied `no-operation-loses-content`
  (deliberation.md #arg-57), a third review tightened it (#arg-74, "D4"). The owner approved the agent's
  defaults D1 and D4 in a batch. No reason of his is recorded.
- **It got in the way.** 156 backup refs exist in this clone today, for 43 branches of which 42 are gone (`git
  for-each-ref refs/klarch-history`). After a rebase merge no branch ever holds the old commits, so the
  rule never allows a drop. The oldest are 17 days old. I found no session that ran `history backups`
  to clean up. Issue `backup-refs-of-a-branch-merged-by-rebase-accumulate` predicted it.
- **The owner later.** codex L35582, 18 December, on a backup held only by a slot: "backups are not worth
  preserving on time scales where such a thing truly matters either. And backups pointing to a commit
  from a slot seems like a weird situation". The agent then kept the rule (cf557aafa).
  His sentence undercuts the refusal more widely than that commit says.
- **Still true.** Someone will want the old version for a short time, and the refs need a normal way to leave.

### 1.4 What counts as "another holder"

Symbolic refs into the backup prefix, heads of worktrees marked prunable, another backup ref, blobs and tags under the
prefix, grafts files, replace refs. **Feared**, all of it. The chain is visible: 91133fa54 (items B1 to
B8), 852f3b8e5, c338e9d38, each titled as the repair of a review finding, each with a constructed repository. Behaviour was measured, but no user had such
a repository. The agent itself told the owner on 12 December: "They are hand-made states that exist before the run starts" (4428a073 L159).
One later question, a slot as the only holder (a0db60b98), was closed as not worth handling.

### 1.5 Uncommitted edits and `reword`

- **Status: happened and asked.** Two messages failed their check on 8 November while other work was uncommitted, and had to
  wait (`a-failing-message-waits-for-a-history-edit-while-work-is-uncommitted`, removed issue). hist-1 L1021: "This command has no reason to lose a dirty tree if done
  right."
- **A protection given up for a use.** The rule "no history edit with uncommitted work" got an exception for a rewrite that changes no file.
- **Still true.** Rewording should not require clearing the tree. Where only messages change, nothing in the tree is at risk.

### 1.6 Uncommitted edits and rewrites that change files

- **What could be lost.** Edits that no commit holds, when the working tree is brought to the new tip.
- **Status: happened as a class, with plain Git.** The dated incidents:

| Date | What | Where |
| --- | --- | --- |
| 23 October (report date) | `git checkout` to undo a mutation discarded uncommitted work in the same file. It was written again. | Retro rootpoint editor-conveniences-milestone, P2 |
| 4 November (report date) | `git rm -f` lost an uncommitted section of a record, rebuilt from its sources. The owner ruled that a slip needs no new text. | Retro goal-standard-revision, P1 |
| 13 and 30 November | `git checkout -- file` in a worktree. Only the agent's own discarded edit went. | Retro plan-directories-slice-1; df46c259 L1073 |
| 7 December | `git reset --hard` with an uncommitted edit, re-applied from the edit scripts. | 4f372436 L1465 |

  An earlier instruction says that the first kind "has already happened several times in thaum" (831519e8b:CLAUDE.md, line 476).
  I found no case caused by one of our commands.
- **The owner on the rule itself.** df46c259 L1074, on the 30 November case: "'losing' content was actually the point of the command
  here, no ? An exception could be made", with a reminder to check first that it "won't lose more than intended".
- **Protection.** `move-commits` and `squash-scattered` refuse a tree that is not clean, untracked files included. triocfd did too (guard G3).
- **Still true.** A command that writes files must not silently replace an edit nobody saved.

### 1.7 An ignored file overwritten by a rewrite

- **Status: measured, not met by a user.** The implementer confirmed on 7 December that `read-tree -u -m`
  overwrites one (5745f51d L5317-5322) and first only documented it, "as `git rebase` does" (L6017). Two reviewers held it against the
  principle, and it became a refusal the same day (4d0eb1c11).
- **Accepted remainder.** The printed undo does the same thing, unguarded (issue `the-printed-undo-overwrites-an-ignored-file`).
- **Judgement.** This is ordinary Git behaviour. The check is cheap and in one place, which fits what the owner said on 12 December about static cases
  (4428a073 L162). It is a courtesy, not an answer to a past loss.

### 1.8 Hidden index entries

An edit under `assume-unchanged` or `skip-worktree` passes the clean check, then the run fails after the move with
the edit kept. **Measured**. Known gap, no loss. Only triocfd's guard G4 and reviewers brought it up. No occurrence found.

### 1.9 A commit left empty

- **Status: happened in a neighbouring form.** GitHub's rebase merge dropped two empty commits that recorded the
  owner's rulings (a5cf14509, 4 October). The owner reminded a session: "An empty commit won't be kept by the merge" (1e82b811 L1325).
- The refusal to rewrite a commit into emptiness was derived from this by a plan reviewer (#arg-55). A rewrite that emptied a commit was not observed.
- **Still true.** A reason kept only in the message of an empty commit does not reach main.

### 1.10 Concurrent writers and refs

Compare-and-swap on every ref move, creation that refuses an existing name, no write through symbolic refs, a race kept
open on Git 2.40 and 2.43.

- **Status: feared**, or carried from triocfd (A2, `move_branch` by compare-and-swap).
- **The owner set the limit.** 4428a073 L7, 12 December: "the history crate can expect that no one else is using
  git in various ways on the same refs it is currently rewriting. A bit of effort can be made to detect such cases and abort early
  [...] but it is not needed to be able to recover perfectly from that".
- So the cheap swap fits his wish. The race issue on old Git and the symbolic-ref work go past it.

### 1.11 A range that another branch or worktree points into

triocfd refused it. Our `reword` does not. **Asked**: the owner ruled that a refusal would block the intended use, because
released slots stay on the branch's commits (1891a458d. I read this ruling in the commit only, the session is not on this machine). Measured on
this repository the same day. A protection deliberately left out, for a reason that stands while slots stay detached at old commits.

### 1.12 Automatic garbage collection turned off

triocfd's habit. Our own record says it "changes nothing there" on the Git measured. **Feared** at most. No loss was ever tied to it.

### 1.13 Preview before writing

Agent's proposal after triocfd. The owner, hist-1 L556: "I would argue for a reading of the plan in any case though, to avoid mistakes. But
the output must be in a concise format." **Asked**. The three undos of 1.2 are mistakes a preview might have
shown. All three runs passed `--apply` at once, without one.

## 2. The worktree pool

### 2.1 Why there is a pool

The pool was not made to protect work. 5cd482cf L13 and L204, 5 December: save build time in thaum, save manual steps, "One slot per dispatched reviewer is
the rule already". Real incidents behind it (removed issue
`the-review-s-worktrees-and-scratch-directories-are-made-by-hand`, `git show 7f12ce8eb^:docs/open-issues/...`): disk quota on
/tmp on 6 and 7 November, two mutations read as caught because of it; on 16 November
eleven parallel builds and an out-of-memory restart stopped all eleven reviewers. Later, codex L101126: the /tmp memory problem is "a good part of the reasons that
motivate me to using permanent worktree slots for reviewers".

Loss here is lost *running work*: reviews interrupted and results that could not be trusted.

### 2.2 What a slot holds between uses: protection built, then given up

| Date | What happened | Kind |
| --- | --- | --- |
| 5 Dec | Owner's sketch: check the slot "holds no change", delete untracked files except `target/` (5cd482cf L13) | Asked |
| 5 Dec | Agent notices the principle forbids that deletion. Owner: "q3 A", slots are an exception (5cd482cf L1488, L1498) | Asked |
| 5 Dec | A goals reviewer asks whether each deletion needs his word. "no need for my word. it is the same as a scratchpad that gets deleted on a timer without my word" (4c2ca87f L3049) | Asked |
| 5 Dec | An adversarial reviewer commits on a slot's detached HEAD and shows the next take drops it. Slots with such a commit are now skipped (a6ad71396) | Feared, constructed |
| 5 Dec | After a reword, **that rule skipped all 14 free slots** and the take built two more. Narrowed (49f617e67). The narrowing broke takes at an unreached commit, repaired again (2517fcb44) | Protection in the way, happened |
| 6 Dec | Three slots skipped for modified files. Two takes printed 24 and 21 warning lines. Asked, the owner says "clean them" (1da400a0 L1082). The agent saves the diffs first | Protection in the way, happened |
| 17 Dec | Reviewers show hidden edits and hook changes survive. More checks (1e0271968, 6d519f5be) | Feared, reproduced |
| 18 Dec | Owner: such worktrees are "fully throwable, as soon as they get unlocked. All of the current conservativeness was argued on relatively wrong premises" (codex L34399) | Asked |
| 18 Dec | Built: a release gives up everything but `target/` (3051ed523) | |

- **His reasons.** codex L34441: it "simplifies many things", and edits can be recovered from the transcript. He had just rebuilt a file he had
  "mistakenly deleted" that way. codex L34506: ignored files go too, no grace for existing slots, "these slots have only been used as throwable".
- **Accepted risk.** Edits, staged content, hidden edits, detached commits, untracked and ignored files are gone at the next
  take. I found no case of someone missing one.
- **Still true.** A place must have one meaning. If it is disposable, agents need to be told before they use it and to put results elsewhere.
  If it is not, it cannot be reused without judgement.

### 2.3 Two holders of one slot

- **Status.** The owner asked for "a lock per slot, so that two sessions don't take the same one" (5cd482cf L13). No double use happened. With 2 to 5
  parallel sessions (feature transcript L143, `git show 025d4a2a5^:docs/plans/specs/feature-worktrees/transcripts/1.txt`) the need is real.
- **No timeout.** The agent's design, "agreed". One lease of 5 December was still held on 6 December and was freed with
  `release --force` on his word (1da400a0 L1078-1110). Its cost was one slot.
- **Still true.** A tool cannot tell a slow agent from a dead one. Ending the wrong one lets two agents write in one checkout.

### 2.4 Reports in scratch directories

- **What could be lost.** The only copy of an agent's report.
- **Status, sharing a directory: happened.** Parallel searchers overwrote one another's files, one repeated its work (reported at the
  intake of 7 October, de551dbd6 and aa1c0ebb5; text in v0.12.0:crates/agent-skills/docs/design/reviews.md,
  `a-scratch-directory-per-subagent`). I read this in the record, not in the session. The owner wanted to
  know "who's scratch dir it is, and no risk of overlap" (5cd482cf L722).
- **Status, deletion by the tool: feared.** The owner first adopted scratch emptied at the next take. The record search and
  the agent's premortem (P8) argued against it, he agreed (5cd482cf L720-727). A lead kept in a harness scratch directory was lost once, by not being
  written down, in ventus (retro protocol-slice-2, 1 December).
- **`prune` reserved for the owner, with no default age.** Derived by an agent from "irreversible actions are the owner's". No request from him. His
  own comparison goes the other way, a scratchpad "gets deleted on a timer without my word".
- **Effect.** 376 takes are listed, none pruned in any transcript I could search. The cost is small, about 4 GB. Builds, not reports, were the disk problem (32 GB on 25 November, 91 GB in one session, a3408280 L13933).
- **Now changed by practice.** Useful reports are saved beside the plan (asked by the owner, c751a0e2 L335), so scratch is rarely the only copy for long.

### 2.5 The main checkout changed from a scratch directory

- **Cargo: happened.** 7 December, two reviewers ran `cargo new` in scratch and edited the main checkout's `Cargo.toml` and `Cargo.lock`. It was seen when a
  later `git pull` refused (retro three-small-issues, C1; owner exchange 137579f3 L2047-2064). It had been reproduced as a question on 5 December and left open.
  Fixed by one workspace file per agent. The owner's first idea, one shared file, was tried and failed after a prune.
- **Git: happened twice, 22 and 23 December.** `git add -A`, `git rm` and `git commit` reached the principal checkout from scratch, because a trial project was missing.
  The checkout was clean, so nothing was lost (`grounding@harnesses@failed-directory-changes`). **Not protected**: instructions only.
  See `git-in-scratch-reaches-the-principal-checkout`.
- **This is the live risk to real work.** The principal checkout and the feature worktrees are the places that hold unsaved work, and an agent
  can still reach them by accident.
- **Still true.** Scratch must be outside the project as far as each tool that searches upwards is concerned.

### 2.6 Feature worktrees

- **Purpose: asked.** Several sessions in parallel from one checkout, sharing the slots (feature transcript L7).
- **Removal guard withdrawn.** The agent proposed a check that every commit had landed. The owner: "it can probably be done more easily and
  reliably by the session's own judgement and one instruction" (L143). The agent then measured that `git worktree remove` already refuses a dirty tree
  and that a patch comparison misjudges a resolved rebase. So Git's own refusal and the check before merging suffice.
- **Rollback of a failed creation.** Careful undo of worktree and branch after a failing `post-checkout` hook, a
  hidden edit or a moved HEAD. **Feared**, by reviewers of 65caa4e68 and 5df566356 and later 1e0271968. git-lfs is named only as an example. No occurrence found.
- **Open defect.** `feat/x` and `feat+x` can use one directory in turn. Constructed by a reviewer, no loss shown.

### 2.7 Location and markers

- Out of `target/`: the owner, because `cargo clean` would delete the pool (5cd482cf L13). A reason, not an incident.
- Out of `.git`: real friction, repeated approvals in Codex (codex L541-562). Not about loss.
- Name reservations and ownership markers: they protect against old and new versions using one pool during the move of 17
  December. **Feared** by reviewers. The need ends once nobody runs the old version and no old slot is left.

## 3. The rule everything was measured against

The rule has a real origin. The root CLAUDE.md of 1 October (831519e8b, lines 468-478) forbids "operations that can lose
content" and says that `checkout -- <path>` run with uncommitted changes to revert a mutation "has already happened several times in thaum, where
this instruction comes from". It addressed what an agent types in a shell. By 9 October it was a design record (55c8dce27), and later
the tools were judged by it. On 19 October the owner ruled that a scratch worktree
is outside the Git rules, after a session broke its letter by reverting eight mutations (76e4783a5). That was the first correction of the same excess.
On 5 December both reviews and plans treated the rule as binding criteria, which produced sections 1.3, 1.4, 1.7 and the slot skips.

The owner's later words give the limits, in order:

- 12 December (4428a073 L7): "tools driving git, and tools writing files" have "room for infinite adversarial cases that are
  hard to handle, and often not very likely". Accept failure outside the intended conditions, detect early when cheap.
- 17 December (codex L9947): "mechanical to tools, judgement to agents, irreversible decisions to human owners".
- 18 December: disposable slots (2.2) and short-lived backups (1.3).
- 19 December (codex L42361): "Data being lost due to adversarial conditions is sometime ok too. git can delete data
  [...] itself, we have no reason to be more conservative when we are the ones driving git."
- 20 December (codex L66366): overwriting or deleting such a file automatically "is not such a big thinb to guard, they are in git history".

He did want ordinary work kept: "You can push intermediate work btw, to avoid any unfortunate loss" (codex L5522).

**My reading, for the new record.** Protect what a person or agent has in the principal checkout, a feature worktree
or an unpushed branch, against ordinary mistakes. Give a quick way back. Say plainly which places are disposable. Below that, follow Git.

## 4. The current record compared

I read the record after forming the account above. It added the count of the "empty commit" case and the 24-hour
warning. 38 loss arguments checked. "Strong" means the problem has an incident or the owner's word. It does not
mean every rival is supported.

| Support | Count | Subjects |
| --- | --- | --- |
| Strong | 14 | old-head-kept; clean tree before a tree-changing rewrite; reword with a dirty tree; reword refuses no range; report-before-apply; replay without a stopped rebase; release-relinquishes; take deletes untracked and ignored; clean-needs-no-owner-word; clean keeps target; one scratch per agent; scratch workspace; no verb removes a feature worktree; slot-persistence |
| Partial: a behaviour was measured, or a neighbouring need is real | 12 | no reflog as holder; ignored-file refusal; undo by swap and tree update; verification before the move; refusal of an emptied commit; read-tree update; take's checks before reset; exclusive lease; no timeout; prune's age and owner; take deletes no scratch; pool location |
| None found | 12 | backups-drop-only; holder through no backup ref; worktree head as holder; another backup ref; symbolic or non-commit ref; compare-and-swap argued from a lost commit; symbolic-ref targets; gc off; replace refs and grafts; dropped signatures named; release names its take; failed feature run |

About a third each: 37%, 32%, 32%. The split is my judgement and could move by two or three either way.

Arguments with no strong support that would mislead most if carried over:

- **backups-drop-only-what-another-ref-holds.** It presents the owner's reservation of irreversible actions as the ground. He later said
  the opposite about their worth, and the rule makes the list useless in practice.
- **a-replay-is-undone...** and **a-tree-changing-rewrite...** both quote "a loss that rule forbids". The rule was the source, not a user.
  The example of `CLAUDE.local.md` is an agent's. The danger of `reset --hard` itself is real (1.6).
- **slot-pruning.** "No default age because it would delete reports no one chose to delete." No report was lost this way.
- **the-report-of-dropped-signatures** already admits that it has no argument.
- **writes-turn-automatic-gc-off** already admits that it changes nothing.
- **take-deletes-no-scratch** is sound, but omits that the owner first agreed to the reverse.

`old-head-kept` attributes the owner correctly but adds "counts as a loss under" the rule. His complaint was that agents lost commits and that the reflog is
painful. He did not say that a commit in the reflog is lost.

## 5. Tests I met

The commit messages say why most were added. I ran none and did not review the suites.

**Backed by an incident, a real defect or the owner.** `a_package_made_in_a_scratch_directory_leaves_the_main_workspace_unchanged` (7 December
incident); `a_take_of_several_agents_warns_once_on_a_skipped_slot` (two sessions of 6 December);
`apply_with_a_dirty_tree_leaves_the_index_the_tree_and_the_status_as_they_were` (owner's ruling);
`released_experiments_leave_only_the_assigned_cache` and `prune_discards_released_experiments_and_cache` (owner's contract);
`a_dirty_tree_untracked_files_included_is_refused` (need happened, test ported from triocfd).

**Real defect of the tool found by a reviewer's constructed case, nobody met it.** `an_ignored_file_the_new_tip_would_overwrite_is_refused`;
`the_printed_undo_runs_as_one_command_whatever_the_branch_s_name` (a branch named `x;touch$(pwned)`).

**Only a rule, a mutation or a hypothetical behind them.**

| Test | Added for |
| --- | --- |
| `a_symbolic_ref_or_a_head_into_the_backup_refs_holds_nothing` | 852f3b8e5, review finding 1 |
| `the_head_of_a_prunable_worktree_holds_nothing` | c338e9d38, review F4 |
| `backups_never_select_a_symbolic_ref_or_a_ref_naming_no_commit` | 91133fa54, B2 |
| `a_failed_drop_exits_2_where_it_is_the_first_and_1_after_another` | 91133fa54, B4 to B6, surviving mutations |
| `a_write_of_a_symbolic_ref_never_reaches_its_target` | 91133fa54, B1 |
| `a_stale_move_and_a_create_over_an_existing_ref_fail_and_leave_it_as_it_was` (its extension) | 9b82f2c66, a surviving mutation |
| the unit tests that read `gc.auto=0` in the arguments of each write | the plan's claim list and 4d0eb1c11, "claims 1". They pin a line of code |
| `a_slot_named_twice_is_released_once`, `a_partial_release_leaves_the_take_record_unreleased`, `force_with_no_slot_is_refused_and_ends_nothing` | 3ebc1ce19, surviving mutations |
| `a_failure_of_git_after_it_made_the_worktree_removes_it_with_its_branch`, `an_undo_whose_removal_is_refused_keeps_the_branch` | 5df566356, re-review of repairs |

A test here can still be cheap and right. `force_with_no_slot...`, for example, prevents ending every lease by omission.
Its existence says nothing about a past problem. The owner made the same point (codex L42361): claims were "manufactured", and tests then pinned them.

## 6. What I could not establish

- A dated case of a commit lost in a history edit. The owner's report is clear but general.
- The sessions that planned and built the first slice of the history commands and the feature worktrees are no longer in the local transcripts. I used the committed
  copies. The rulings D1 to D4 and Q2 I know only through the agent's record of them.
- What triocfd's users met. This repository keeps its guards and a source reading, not its incidents. I did not open the triocfd checkout. hist-1 L556 has one
  report: rebases rarely stopped on a conflict there.
- Whether anyone lost work in a released slot without noticing. Silence is weak evidence.
- Whether the 7 October overwriting of scratch files lost more than one agent's time.
- I searched owner lines by keyword (three patterns) and read the matches. A remark in other words may be missing.

## 7. Notes for the page on migrating a record

**What paid off**

- Searching only the owner's lines, then reading the question above each answer. It gave every limit in section 3 in a few minutes. None of them
  is in the design record of these crates as the reason for doing *less*.
- Searching for what was *run*, not discussed. The commands `update-ref`, `worktree prune` and `history backups` in tool calls showed which safety nets are used.
- Counting what is there now. 156 refs and 376 takes settled a question no document did.
- Commit messages that repair the previous repair (a6ad71396, 49f617e67, 2517fcb44). A chain of three marks an over-strict rule.
- Closed and removed issues. They held the dated incidents that the design left out.
- Committed copies of discussions, where the live session had been deleted.

**What misled**

- Words. "Loses content" in the record meant "breaks our rule", and only sometimes "someone lost something". Ask who lost what.
- "Reproduced" and "measured". They read like evidence of a problem. In section 1.4 they are evidence of a construction.
- "The owner approved". Often a batch of the agent's defaults (D1 to D6). Look for a reason in his own words.
- Agreement between design, plan and commit. In section 1.3 it is one review finding copied forward.
- The number of tests, for the reason in section 5.
- Searching for "lost" across agent text. Most hits were about lost arguments or text, few about files.

**A question that sorted most cases**: who was sorry, and when? Then look for the opposite: where did this protection stop someone?
