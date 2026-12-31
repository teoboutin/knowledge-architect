# How to split commits by path, and which files to remove from past commits

The design discussion of 30 and 31 December 2026 on `klarch history split-by-path` and `prune-dead-paths`, Q1 to Q7, from the owner's request to the message that
left the code to the agent. It shows what the owner wants the two commands for, and which proposal of the agent they changed. It also has the origin of the assumption that
the history commands are for branches without merges.

Instructions quoted here may no longer apply. What holds today is in the design area by-path of the history component. Several choices were made after this exchange, while
building and after the review. Among others, half of the content has to match for a move, a file that was copied keeps its past as a moved one does, and `squash-scattered` names the files that no commit holds afterwards.

The working document docs/work/history-commands/discussion.md that the exchange names was folded away with the branch. This archive takes its place.

On 31 December, after the work was done, the owner added that the other project they had spoken of will not use these commands, since it has a tool of its own. They work outside a project of ours
mostly for others that have none.

Passages about another project are left out or reworded, each marked with square brackets. The numbers after L are lines of the session 610bbb81.

[L3 owner 2026-12-30 21:20]
I want to finish implementing the history commands plan. The plan is quite dated, so first look into it, try to determine what is still applicable vs what is not. Overall it should still be quite useable, given this is a feature mostly orthogonal to the rest of the project.
If you find important open points, or other points needing some design we'll settle it through a design discussion before implementation.

[L27 agent 2026-12-30 21:20]
I'll start with the standing context and locate the plan.

[L150 agent 2026-12-30 21:22]
First findings: some of the plan's rules no longer fit, and one conflicts with how we archive discussions today. I'm testing those on scratch repositories, not just reasoning about them.

[L176 agent 2026-12-30 21:23]
The plan is still usable as a goal, but several of its rules have expired, and one would now do harm. Only `split-by-path` and `prune-dead-paths` are left to build. I'm opening the design discussion here and have changed nothing in the project.

## What still holds

| Plan | Today |
| --- | --- |
| Reference tool `tcfd` at `40a08434` | Holds. The revision is still in your clones, and I read its design for both commands. |
| No change is lost, the files at HEAD stay the same, and there is a plan before `--apply` | Holds |
| Write the generated files again in every new commit | **Expired.** `commits` now judges only the newest files, and neither command can cause a conflict. |
| Refuse a dirty tree, then update the files | **Expired.** Neither command changes the files at HEAD, so both can work beside uncommitted edits, as `reword` does. |
| Refuse if a commit would become empty | **Doubtful**, see Q3. An agent decided this, not you. |
| Remove every path added and then deleted | **Harmful now**, see Q2 |

**What I think a solution must achieve** (please correct this):
- An agent can separate mixed commits without an editor.
- Nothing disappears that the plan didn't name.
- The commands also work in repositories without our manifest.

## Q1. How do you say which files go together?

`tcfd` takes only literal directories, such as `src` or `docs`. Our documents are spread over `crates/*/docs`, READMEs and changelogs, so your preferred shape (code commits, then one for the records) would need dozens of arguments.

**I propose** named groups of Git path patterns. Whatever no group claims stays in a first commit:

    klarch history split-by-path --group 'records=*.md'

    before   A (code + docs)    B (code + docs)
    after    A   A records      B   B records
    then     squash-scattered gathers the records into one last commit

- **Why:** mixed commits are common. In the branches and backups still in the clones, I counted 225 of 540 commits here and 77 of 143 in [another project].
- **Trial:** I simulated this split on 68 branches, then gathered the records last. There were no conflicts, and the final files were identical every time.
- **Strongest other way:** keep literal directories. `tcfd` chose them because it can't tell whether two patterns overlap. We can check the files each commit actually changes, and refuse one that two groups claim.
- **Weak spot:** a file moved from one group to another becomes a deletion and an addition in separate commits, so `git log --follow` loses it. This is rare between code and Markdown (1 of 2,042 renames), but common between components (1,284 of 1,971, in 29 commits). I'd name these files in the plan.

You said you sometimes split by module. Would you use this command for that too, or mainly to separate code from records?

## Q2. Which paths may `prune-dead-paths` remove?

We now archive a discussion by adding it in one commit and deleting it in the next. To this command, that is a dead path. Between v0.15.0 and v0.16.0 there were exactly three dead paths: two archived discussions and a retired working document. The planned command would have targeted all three.

**I propose** that you name the paths to remove, and that it refuses any that exist at HEAD or at the base. `list-large-paths` already shows which large files are dead.

- **Cost:** you can't clean up a whole branch without looking at it first.
- **Strongest other way:** select everything within directories you name, as `tcfd` does. It is quicker on a messy branch, but `docs` would again include retired plans.

## Q3. What happens to a commit left with nothing in it?

The usual case is "Add the big file" followed by "Remove the big file". Both commits become empty, so the plan's rule would refuse the very case the command is for. `squash-scattered` offers no way around it: I tried, and it refuses too.

**I propose** to drop such commits and list each one in the plan, as `tcfd` does. Their messages are lost, but they only describe a file that is gone. Commits that were already empty stay.

## Q4. Is `prune-dead-paths` still worth building now?

I found a clear need for splitting, but none for pruning in your current projects. `list-large-paths`, its natural first step, had no recorded runs in December. I'd build and try the split first, then decide. [Left out: a question about another project.]

**Next round:** the messages of the split commits (I expect to drop `tcfd`'s editable plan file, since `reword` now covers it), whether to split all mixed commits or only named ones, and then the code.

[L180 owner 2026-12-31 00:34]
Q1 Mainly to separate code from records
Q2 I'd suggest adding a key in the manifest to declare paths or patterns that are to be ignored by this command.
[Left out: a remark on another project. There the command would be more useful, to clean up branches that hold files committed by mistake.]
Here it would be less useful, but it still has the advantage of easily removing a file added by mistake from past history in few steps, delete it on head, commit the removal, run the prune.
It will also be fairly useful for me outside of a project using klarch.
I also expect the combination of list large path and prune dead path to be useful in the future for future projects where I'd have several reasons to commit larger files, but would also want to control how much of them gets commited, to have gets and easy cleanups.

Q3 agreed these should be dropped, not refused, why would they be refused ?

Q4 right the most important question. I answered it a bit above. Overall I'm not yet certain, but if we don't build it no one is gonna use it, arguably. My exact needs are not yet fully determined on this, so the design would not really be fully stable yet. I still lean toward implementing it.

[L184 agent 2026-12-31 00:34]
Q3 is settled, and your use of prune [in another project] changes my Q2 proposal: naming every path would miss exactly the files nobody noticed. Before I revise it, I'm checking on real branches what an automatic selection would pick up, and what the manifest can already hold.

[L196 agent 2026-12-31 00:35]
The check changed my mind on two points. I'll put the settled part and the evidence in the working document on a branch, then come back with the revised proposal.

[L212 agent 2026-12-31 00:36]
**Settled:** splitting is mainly for separating code from records, `prune-dead-paths` drops the commits it empties, and we build it knowing its design may change with use.

**Why would they be refused (Q3)?** The rule was borrowed from the other rewrites. There, a commit that becomes empty is a surprise, and GitHub's rebase merge would then drop its message without telling you. Here, emptying them is the point, so the rule doesn't apply.

## Q5. What does `prune-dead-paths` remove by default?

I withdraw my Q2 proposal to name every path, because it would miss exactly the files [that contributors] never noticed. I tested an automatic selection on 81 branches of this repository and [another project]. Every dead path it found was a working document or an issue, and more than half of them had been renamed to a file that still exists.

**I propose** that it takes every dead path, except those it lists as kept:

    klarch history prune-dead-paths              every dead path
    klarch history prune-dead-paths tests share  only below these

| Kept | Why |
| --- | --- |
| What your manifest key declares, for example `[history] keep = ["samples/"]` | Your idea |
| Working documents, archived discussions and issues, in a klarch project | Our methods put them in history on purpose, and commit messages cite closed issues |
| A path later renamed to a file still at HEAD | Removing it would cut off that file's history |

- **An exact file name overrides all three**, so you can still remove a large file committed by mistake under `docs/work/`.
- **Your short route works:** delete the file, commit, then run the command.
- **Strongest other way:** your key alone, with nothing built in. It is simpler, but a project would probably learn it needed the key only after losing a discussion.
- **Limits:**
  - It refuses a branch that contains a merge, as all our rewrites do.
  - It doesn't remove an old large version of a file that still exists. `list-large-paths` reports that file as `alive`.

Do [the branches you clean up] often contain merges from the main branch? If so, that refusal would block the use you care about most, and we should discuss it now.

## Q6. What do the split commits say?

**I propose** that the first commit keeps its message, and each other one gets the same message with the group added to its subject:

    Read empty fields
    Read empty fields (records)

- **Why:** no text is lost, and anything that cites the old subject still finds the code commit.
- **Cost:** the records commit also describes the code, until you gather or reword it.
- **Strongest other way:** `tcfd`'s plan file, where you write each message before splitting. `reword --message-for` now does this afterwards, without another file format to maintain.

## Q7. Which commits does it split?

**I propose** every commit of the branch that touches more than one group, or only the ones you name. Naming them all would be tedious, since about half the commits I counted are mixed, and the plan shows each split before anything changes.

You didn't comment on the `--group 'records=*.md'` form from Q1. I'll go with it unless you object. One catch for this repository is that the handbook sources are Markdown too, so they would count as records unless you exclude them.

## Large files

I took "gets" to mean "gates". `list-large-paths` can't serve as one yet, because it exits 0 when it finds a large file and 1 when it finds none. I added this and the `alive` limit to its open issue, to handle separately.

**Next round:** the code, mainly one function in the Git library that rewrites a range with several commits, or none, in place of one. After that I expect to propose closing.

The discussion so far is pushed on the branch `history-path-commands`, in `docs/work/history-commands/discussion.md`.

[L213 owner 2026-12-31 00:40]
Q5 agreed on this design. I plan to use this tool in projects that uses linear history and rebase instead of merges. This can probably be added as a general operating assumptions of the history crate: it is intended for use in these conditions, any further support of merges is a bonus.
Q6 agreed
Q7 agreed

[L216 agent 2026-12-31 00:40]
Q5 to Q7 are settled. Next I'm checking the code design against what's there, including the running cost on a large repository, before I show it to you.

[L229 owner-queued 2026-12-31 00:40]
For the code no need to discuss in detail

[L232 agent 2026-12-31 00:40]
Understood: the behaviour is agreed and the code is mine to decide, so I'm building now, directly and without another plan. I'll read the implementation and review methods first, then write it.
