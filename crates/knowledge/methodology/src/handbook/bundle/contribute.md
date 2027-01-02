# Contribute

Prepare the change against the branch that will receive it. A conflict
discovered after review can change the very behaviour a reviewer examined.
For [intermediate reviews](handbook:methods/review.md), tell the reader
which parts are ready and what remains open.

%% Stages and no commands, per `design@methodology@one-commit-for-the-records`.
Usually you bring the branch up to date and run the checks, have it reviewed, then give the history its shape and integrate.

%% See `design@methodology@plan-handoff`. Someone who rebases in the middle of the work reads this page and not the part of Plan on taking up work.
When you bring in other people's commits, look at which designs and issues on your subject they added or changed. One of them can already hold what you were about to record.

%% See `design@methodology@repair-decisions`.
A failed check or conflict can leave you choosing between two
different behaviours. Before you repair code, read [What else could a repair change?](handbook:methods/implement.md#what-else-could-a-repair-change)
Reopen [design](handbook:methods/design.md)
when the choice itself needs reconsideration.

%% See `design@methodology@what-a-method-keeps`.
Before you run a failed check again, read what it printed, and save it if you do not know the cause. **If the check then passes, still find out why it
failed.** A failure that comes and
goes can return at a worse moment, such as a release, and nobody can explain it once its output is gone. The gates of the standard
Rust setup keep what a failed one printed in target/gates/failed/. If a reasonable search does not find the cause, put that output in an issue, or in the one that
describes the failure already. You can go
on with the work if the failure clearly has nothing to do with it. If it could come from your change, tell the owner in your report.

## Essential responsibilities

%% See `design@methodology@readers-are-told-what-binds`.
{{fragment:mandatory}}

- Verify the contribution before integration. Run the applicable checks
  before requesting any further review of the integration candidate.
- Confirm that verification covers the result being integrated. If a repair
  or a change to the base affects an earlier conclusion, repeat the
  relevant checks.
- Confirm that someone independent answered each
  [question the work raises](handbook:methods/review.md#which-questions-does-the-work-raise)
  and looked at how the parts fit together, with a reviewer for each question
  unless the change is very small. Work beyond a trivial correction
  needs a reader even if you saw no question. Remember what you settled with
  the owner. The diff does not show it.
  Work added since the review raises its own. Whether a repair or a rebase
  deserves [another reading](handbook:methods/review.md#repair-what-you-accept) is yours to judge. Ask whether it changes behaviour, or a claim, that a
  reviewer had examined, or makes a new consequential choice. A repair that adds behaviour counts too. A correction that you can check directly needs none.
- Establish what the owner has authorised you to integrate and publish.
  A standing delegation may already answer either question. A choice they left
  unanswered can [hold the merge](handbook:methods/discuss.md#whose-choice-is-it).
- Confirm the outcome before retiring working material. Preserve unrelated
  work and branches that still serve a purpose.

%% See `design@methodology@where-to-divide-work-for-review-and-merging`.
## Prepare a history others can follow

Commit often while you work, and commit each repair by itself, so that a reviewer can see what you
repaired. A later reader wants to know what the contribution brings to the project, and seldom how it got there.
This section says what shape the branch should have for them.

{{fragment:branch-shape}}

### Rewrite without losing anything

%% These commands were written because `git rebase -i` needs an editor. See `design@history@changing-past-commits`.
| Tool | What it helps with |
| --- | --- |
| `{{command}} history squash-scattered` | Gather commits that you name into one, at the place of the oldest or, with `--anchor newest`, of the newest. Or fold each `fixup!` commit into its target. The others keep their content. |
| `{{command}} history move-commits` | Change the order of commits, or move the branch onto a new base. |
| `{{command}} history reword` | Replace or edit messages. |
| `{{command}} history split-by-path --group 'records=*.md'` | Split commits that hold both code and records. Fold `fixup!` commits first. It prints the ids of the records for `squash-scattered`, those of an archive or a retired plan among them. To keep these out, give their directories a group of their own, with `--group 'kept=docs/work'`, and exclude them from the records with `--group 'records=:(exclude)docs/work'`. A group is a path pattern of Git, so exclude Markdown that is part of the product. |
%% `design@history@folding-away-a-file` says what a gather can lose.
%% The default of the prune keeps working documents and archives, per `design@history@what-a-prune-removes`.
| `{{command}} history prune-dead-paths <path>` | Remove from the past a file that was committed by mistake and deleted since. Without a path it takes every file that the branch added and deleted, except working documents, archives and issues. |
| `{{command}} history list-large-paths` | See the large files that the branch would leave in the history. |
| `git reset --soft <commit>` | Undo the commits after one and keep their files, to divide them anew. |

All of these but the last two print their plan and change something only with `--apply`. They check the files and keep the old
head. `git rebase -i` is hard to use without an editor.

Even when the files at the end are the same, a rewrite can lose something.

- **A plan, a report or a saved discussion that the branch retires.** Its last text exists only in the middle of the branch,
  also when main had an earlier version. Keep the commits that hold it apart. `squash-scattered` names in its plan each file that would be `in no commit afterwards`. Afterwards, try to retrieve it the way its pointers say, for example by the subject of a
  commit. See [retiring a plan](handbook:methods/plan.md).
- **Good divisions.** Regrouping by path merges a refactor or a move with a change of the same files.
- **What a message explained.** Read the messages of the commits that go, and keep what a later reader needs.
- **Revisions named in a handoff or given to a reviewer.** Update them if they will disappear. In a working document, name a commit of the branch by its subject, which a rebase keeps.

If the integration procedure itself squashes commits, arrange for the documents to survive first.

%% See `design@methodology@a-design-discussion-is-archived-with-its-branch`. It stands outside the replaceable part on the shape of the branch, so that a project with a
%% shape of its own still gets it.
## Archive the discussions behind this branch

Before you open a pull request, or before the merge if there is none, ask whether a [design discussion](handbook:methods/discuss.md) with the owner led to this branch, or is related to it, and is not archived yet. If so, archive it on this branch.
Someone who questions the choice later can then read what prompted it and what the owner agreed to.

- **What:** the discussion up to the message that closed it, and what the owner ruled afterwards on the same subject. Begin where someone, often the owner, brought the first substantial proposal that it took up, also when that was before the discussion was opened. If the subject was put off and taken up much later in the session, you can leave the old message out. Each discussion gets a file of its own. One that took a single message and a yes needs none, since its outcome is in the commit message.
- **Where:** in two commits at the end of the branch. One adds the file and the next removes it. They stay as they are when you give the other commits their shape. If the integration squashes commits, they would vanish, so agree on a lasting place with the owner first.
- **How:** before you write the file, read [Save a discussion](handbook:references/knowledge/recovery.md#save-a-discussion-for-later-readers). It has the commands and says what to check before others can read it.

`git log --diff-filter=A --oneline -- .knowledge-architect/history/` shows what is archived already. A discussion saved in the `material/` of its plan is not listed there and needs no second copy. If the owner ruled on an archived discussion since, archive that part in a file that names the first.

An archive is no reason to open a branch. If nothing was built, the discussion goes with the branch that records why. If you have to merge without an archive, for example because the owner has not yet allowed its publication, open an issue that names the session, its first and last message and
where you saved the file outside Git.

%% See `design@methodology@owner-told-which-entries-changed-before-a-merge`.
## Show what changed in the record

Before the merge, tell the owner what entered the record, what left it and what now says something else.
They follow the project through this. If they allowed you to merge without asking, you need not wait for an answer.

> **New:** "What should the import do with a malformed row?" It skips the row and writes the number of missing rows into the result.
>
> **Now says something else:** "What does a result hold?" Readings, and now also how many are missing.
>
> **Touched:** the guide for the laboratory, two issues. **Removed:** none.

Give one sentence on what each entry says today. For each one that was removed, give the reason, and also for a rule or an instruction that went from inside an entry, since only the owner may notice what is missing. Name the others only. Work that changed no record says so in one line. If you no longer have the whole work in mind, read the diff of the commit that gathers the records. Which entries changed in meaning is yours to judge.

Put the same summary into the message of the commit that holds the records, with

- what was decided, and
- for each choice that mattered, the strongest alternative and why it lost.

Without a change of the record, these go into the message of the code. Write only what was really weighed, and nothing to fill a gap. The rounds of a discussion do not belong there. Leave out private details, since a published message can hardly be taken back.

%% See `goal@branch-work-shaped-for-review`.
## Show the owner where to look first

An owner can rarely read a large branch from end to end. Tell them, in the
report or the pull request, which few places deserve their attention and why.
For example, name a choice you made without them, a promise to users that
changed or the part you are least sure of. Say which commits only move or
rename things.

%% See `design@methodology@procedure-replacement`.
{{fragment:integration}}

%% See `design@version-control@work-worth-protecting` and `design@history@old-head-kept`.
## Clear what the work left behind

Temporary material protects you while you work. Left in place, it makes
the next person stop and wonder whether it still matters. Look for what your
own work created.

- **A backup from a history rewrite.** Do this as soon as you have checked the
  rewrite, while the old branch is still there to compare. Check the files and
  the [historical documents](#rewrite-without-losing-anything). Then run the
  command the rewrite printed to drop its backup. If you kept the old head on a branch, delete that.
- **A backup you missed.** `{{command}} history backups` lists those of every
  session in this clone. Each name contains its branch. Drop your own by name,
  since an age alone would take other people's too.
- **Slots and temporary branches.** Copy a report worth keeping from its scratch
  directory to a place beside the work it supports. Release the slots once their
  agents have ended. If the release names a program that still works in one, stop
  it promptly if it is yours. The slot is already free for others.
- **Scratch directories.** Delete your own once you have copied what is worth
  keeping. Ask the owner before deleting one that another session made. It can hold
  the only copy of a report.
- **Slots that nobody uses.** Each keeps a build on disk. You may remove free
  ones when space runs short. Look at `{{command}} worktree list`, then run
  `{{command}} worktree prune --slots-only --unused-for <days>`. Without
  `--slots-only` it also deletes scratch directories. `--dry-run` lists what
  would go, to show the owner when you ask.
- **Notes and files made for one trial.** Keep what someone would need to repeat
  a finding, with the finding.

Look at what something holds before you delete it. Leave alone what another
session made, and ask before removing anything the owner may want.
