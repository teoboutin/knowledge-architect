# Contribute

Prepare the change against the branch that will receive it. A conflict
discovered after review can change the very behaviour a reviewer examined.
For [intermediate reviews](../methods/review.md), tell the reader
which parts are ready and what remains open.

Usually you bring the branch up to date and run the checks, have it reviewed, then give the history its shape and integrate.

When you bring in other people's commits, look at which designs and issues on your subject they added or changed. One of them can already hold what you were about to record.

A failed check or conflict can leave you choosing between two
different behaviours. Before you repair code, read [What else could a repair change?](../methods/implement.md#what-else-could-a-repair-change)
Reopen [design](../methods/design.md)
when the choice itself needs reconsideration.

Before you run a failed check again, read what it printed, and save it if you do not know the cause. **If the check then passes, still find out why it
failed.** A failure that comes and
goes can return at a worse moment, such as a release, and nobody can explain it once its output is gone. The gates of the standard
Rust setup keep what a failed one printed in target/gates/failed/. If a reasonable search does not find the cause, put that output in an issue, or in the one that
describes the failure already. You can go
on with the work if the failure clearly has nothing to do with it. If it could come from your change, tell the owner in your report.

## Essential responsibilities

These are mandatory whenever they apply. Only the owner can make an
exception, for the case at hand or as a standing one recorded with its scope.

- Verify the contribution before integration. Run the applicable checks
  before requesting any further review of the integration candidate.
- Confirm that verification covers the result being integrated. If a repair
  or a change to the base affects an earlier conclusion, repeat the
  relevant checks.
- Confirm that someone independent answered each
  [question the work raises](../methods/review.md#which-questions-does-the-work-raise)
  and looked at how the parts fit together, with a reviewer for each question
  unless the change is very small. Work beyond a trivial correction
  needs a reader even if you saw no question. Remember what you settled with
  the owner. The diff does not show it.
  Work added since the review raises its own. Whether a repair or a rebase
  deserves [another reading](../methods/review.md#repair-what-you-accept) is yours to judge. Ask whether it changes behaviour, or a claim, that a
  reviewer had examined, or makes a new consequential choice. A repair that adds behaviour counts too. A correction that you can check directly needs none.
- Establish what the owner has authorised you to integrate and publish.
  A standing delegation may already answer either question. A choice they left
  unanswered can [hold the merge](../methods/discuss.md#whose-choice-is-it).
- Confirm the outcome before retiring working material. Preserve unrelated
  work and branches that still serve a purpose.

## Prepare a history others can follow

Commit often while you work, and commit each repair by itself, so that a reviewer can see what you
repaired. A later reader wants to know what the contribution brings to the project, and seldom how it got there.
This section says what shape the branch should have for them.

### Focused commits for the code, one commit for the records

| Commits | What goes in |
| --- | --- |
| The code | Each commit holds one change that a reader can follow by itself, with its tests and comments. A refactor stays apart from the change it enables, and so does a move. It can help to divide by the parts of the project that have a responsibility of their own. |
| The records, last | One commit with the final text of designs, grounding, issues, guides and changelogs, and with the pages generated from them. |

Someone who searches the history later, often an agent, takes the text of an old commit for valid. Gathered in one commit,
the records show their final text and no version that a review corrected. That commit is large, so its message can say little about each
line. Keep the reasons for the present state in the designs themselves, and tell in the message which judgements changed and why.

A commit of code can cite a design that arrives with the records. Prefer commits that build, unless that would blur
the division.

This is a default and not worth much effort. If the branch already reads well, or the rewrite meets conflicts,
leave it as it is. No reviewer needs to ask for it.

Gather the commits of records once,
after the last review and before you integrate or open a pull request. How to do that depends on the branch. The tools below can help.

### Rewrite without losing anything

| Tool | What it helps with |
| --- | --- |
| `cargo klarch history squash-scattered` | Gather commits that you name into one, at the place of the oldest or, with `--anchor newest`, of the newest. Or fold each `fixup!` commit into its target. The others keep their content. |
| `cargo klarch history move-commits` | Change the order of commits, or move the branch onto a new base. |
| `cargo klarch history reword` | Replace or edit messages. |
| `cargo klarch history split-by-path --group 'records=*.md'` | Split commits that hold both code and records. Fold `fixup!` commits first. It prints the ids of the records for `squash-scattered`, those of an archive or a retired plan among them. To keep these out, give their directories a group of their own, with `--group 'kept=docs/work'`, and exclude them from the records with `--group 'records=:(exclude)docs/work'`. A group is a path pattern of Git, so exclude Markdown that is part of the product. |
| `cargo klarch history prune-dead-paths <path>` | Remove from the past a file that was committed by mistake and deleted since. Without a path it takes every file that the branch added and deleted, except working documents, archives and issues. |
| `cargo klarch history list-large-paths` | See the large files that the branch would leave in the history. |
| `git reset --soft <commit>` | Undo the commits after one and keep their files, to divide them anew. |

All of these but the last two print their plan and change something only with `--apply`. They check the files and keep the old
head. `git rebase -i` is hard to use without an editor.

Even when the files at the end are the same, a rewrite can lose something.

- **A plan, a report or a saved discussion that the branch retires.** Its last text exists only in the middle of the branch,
  also when main had an earlier version. Keep the commits that hold it apart. `squash-scattered` names in its plan each file that would be `in no commit afterwards`. Afterwards, try to retrieve it the way its pointers say, for example by the subject of a
  commit. See [retiring a plan](../methods/plan.md).
- **Good divisions.** Regrouping by path merges a refactor or a move with a change of the same files.
- **What a message explained.** Read the messages of the commits that go, and keep what a later reader needs.
- **Revisions named in a handoff or given to a reviewer.** Update them if they will disappear. In a working document, name a commit of the branch by its subject, which a rebase keeps.

If the integration procedure itself squashes commits, arrange for the documents to survive first.

## Archive the discussions behind this branch

Before you open a pull request, or before the merge if there is none, ask whether a [design discussion](../methods/discuss.md) with the owner led to this branch, or is related to it, and is not archived yet. If so, archive it on this branch.
Someone who questions the choice later can then read what prompted it and what the owner agreed to.

- **What:** the discussion up to the message that closed it, and what the owner ruled afterwards on the same subject. Begin where someone, often the owner, brought the first substantial proposal that it took up, also when that was before the discussion was opened. If the subject was put off and taken up much later in the session, you can leave the old message out. Each discussion gets a file of its own. One that took a single message and a yes needs none, since its outcome is in the commit message.
- **Where:** in two commits at the end of the branch. One adds the file and the next removes it. They stay as they are when you give the other commits their shape. If the integration squashes commits, they would vanish, so agree on a lasting place with the owner first.
- **How:** before you write the file, read [Save a discussion](../references/knowledge/recovery.md#save-a-discussion-for-later-readers). It has the commands and says what to check before others can read it.

`git log --diff-filter=A --oneline -- .knowledge-architect/history/` shows what is archived already. A discussion saved in the `material/` of its plan is not listed there and needs no second copy. If the owner ruled on an archived discussion since, archive that part in a file that names the first.

An archive is no reason to open a branch. If nothing was built, the discussion goes with the branch that records why. If you have to merge without an archive, for example because the owner has not yet allowed its publication, open an issue that names the session, its first and last message and
where you saved the file outside Git.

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

## Show the owner where to look first

An owner can rarely read a large branch from end to end. Tell them, in the
report or the pull request, which few places deserve their attention and why.
For example, name a choice you made without them, a promise to users that
changed or the part you are least sure of. Say which commits only move or
rename things.

## Prepare against origin/main

Bring the branch up to date as the Git section of .knowledge-architect/guide.md describes.

Count its commits with `git rev-list --count origin/main..HEAD`. GitHub refuses a rebase
merge of more than 100. If you come near that, group the commits that belong together, leave room
for repairs, and check that plans and reports from the middle of the branch survive.

Run `cargo --locked x gates --merge-ready` in the feature worktree and resolve the failures before
asking for a review. Run it again after repairs.

## Review and open a pull request

- Check that someone independent answered each question the branch raises, as the
  essential responsibilities above require. Launch a reviewer for any gap.
- Verify findings against their sources. Check repairs and any new risks they introduce.
- Wait if the owner asked to examine the result first or if the contribution
  still needs a decision reserved to the owner or reopened with them.
- What an open design discussion is about waits for the owner, and so does a consequential choice
  that came up while you worked alone.
- If they left another suggestion unanswered and the choice is within your
  discretion, decide it on its merits, and ask once more if it matters. If
  merging would reach users at once or be costly to undo, wait for the answer.
  Tell the owner what you decided and why, and that they have not answered. Never
  present silence as approval.
- Once the branch is ready and those conditions are met, proceed through
  the merge without asking again. Publication requires separate authority.

Give the branch its shape first, as described above. A rewrite after the pull request is open costs another run of CI.

Open the pull request with `gh pr create --title <title> --body <body>`, or `--fill`. This starts CI, and so
does every later push. The body is a good place to say
[where the owner should look first](#show-the-owner-where-to-look-first), and `--fill` takes it from the commits. If the branch touches paths, processes or line endings, you can open it before the
review ends. Windows runs only there and often finds that kind of defect.

After opening it and after each push, wait for the check of the commit you pushed. Run this as one
background command, so that you are called when it ends.

```sh
cargo x ci-watch
```

| Exit | Meaning |
| --- | --- |
| 0 | The check passed. |
| 1 | It failed, or was cancelled. Read its log. If you did not touch what failed, see `design@knowledge-architect@blocking-jobs`. |
| 3 | The branch conflicts with main. Bring it up to date. |
| 4 | There is no pull request, or no result in time. Did you push your commit? |

Other ways to ask mislead. The latest run of the branch can belong to the commit before,
`gh run list --commit` can miss a run for minutes, and `gh run view --exit-status` exits 0 for a
cancelled run.

## Merge through GitHub after CI passes on the current head

```sh
git fetch origin main
git merge-base --is-ancestor origin/main HEAD    # exit 1: main moved, bring the branch up to date
gh pr merge --rebase --match-head-commit "$(git rev-parse HEAD)"
```

GitHub refuses the merge unless the check passed and the branch contains main. The last option
also refuses it when GitHub has another commit than you. Do not wait for Windows.
If moving the branch changed a line you wrote, look at it again as you would a repair.

A merge publishes nothing.

## Confirm the result and retire the branch

Keep cleanup separate from the merge so the feature worktree stays
available until the outcome is known. Use `gh pr view <number> --json
state,headRefOid,mergeCommit` to confirm MERGED for the reviewed head.
Return to the clean principal checkout on main. Fetch with
`git fetch origin main` and fast-forward with `git merge --ff-only origin/main`.
Confirm main contains the reported merge commit.

Check the feature worktree for local files worth keeping, ignored ones
included (`git status --ignored`), since Git deletes those without a word. Remove it
with `git worktree remove <path>` only when clean. Retire only branches
still pointing at the confirmed head and no longer needed. For the
published feature branch use `git push origin --delete <branch>`.
GitHub rewrites commit identities during a rebase merge, so Git may
refuse ordinary local deletion. After verifying the merged head against
the local feature branch, use `git branch -d <branch>`, or `git branch -D <branch>`
if the rewritten identities prevent deletion.

Then read the result on Windows. Run this in the background too. It exits with the codes above.

```sh
cargo x ci-watch --windows <number>
```

If it failed, repair the code or the test on a new branch while you remember the change, or
open an issue. It does not stop other merges. It stops the next release.

If the merge added a published crate, or removed one that has only its placeholder on crates.io,
tell the owner. They publish or delete the placeholder, as `path@agent-config@release.md` describes.

## Clear what the work left behind

Temporary material protects you while you work. Left in place, it makes
the next person stop and wonder whether it still matters. Look for what your
own work created.

- **A backup from a history rewrite.** Do this as soon as you have checked the
  rewrite, while the old branch is still there to compare. Check the files and
  the [historical documents](#rewrite-without-losing-anything). Then run the
  command the rewrite printed to drop its backup. If you kept the old head on a branch, delete that.
- **A backup you missed.** `cargo klarch history backups` lists those of every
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
  ones when space runs short. Look at `cargo klarch worktree list`, then run
  `cargo klarch worktree prune --slots-only --unused-for <days>`. Without
  `--slots-only` it also deletes scratch directories. `--dry-run` lists what
  would go, to show the owner when you ask.
- **Notes and files made for one trial.** Keep what someone would need to repeat
  a finding, with the finding.

Look at what something holds before you delete it. Leave alone what another
session made, and ask before removing anything the owner may want.
