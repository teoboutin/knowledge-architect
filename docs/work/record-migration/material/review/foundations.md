# Foundations review, c768346f1 against da1777de8

I received copies of some of the owner's own messages in my context. I did not receive the working conversation. I read the
relevant exchanges through `cargo klarch transcript`.

## Questions

1. Do the commitments fit together and say what the owner wants?
2. Does anything still rely on a principle or assumption that was dropped?
3. Does each new or changed one guide more than its first case? Where would it mislead?
4. Do two pull in opposite directions without saying which gives way?
5. Does the delivered handbook contradict them?

## What changed

| Kind | Change |
| --- | --- |
| Goals | None added or dropped. `extensive-agent-assistance` and `owner-participation-in-design` gained text. |
| Principles added | `teach-methods-before-rules`, `git-is-reached-through-the-shared-library`, `non-use-is-not-uselessness` |
| Principle dropped | `managed-resource-lifetime`, the only one |
| Principles changed | `protect-project-work` rewritten, one sentence of `lifetime-cost-of-work` |
| Assumptions | None added or dropped. `git-development` and `linear-development-history` rewritten. |

`rules-serve-quality` is unchanged since main, but something it states has become false (finding 2).

## Findings, most serious first

### 1. "We do not support projects without Rust" is still missing where someone would look (demonstrated)

The new subject on autonomy says an answer lets agents act alone "where later agents find it". Its own example is the owner's
statement of 27 November (c2ce8874 L2745), "a project with no rust is no longer something we officially support and cater to in
anyway". It was not recorded, a setup guide was written, and the owner had to answer again (Q1519).

Today the statement is in two places: `design@cli@rust-scaffold`, on what `init` writes, and the autonomy subject, as an anecdote.
The pages a contributor reads first say something weaker.

| Page | What it says |
| --- | --- |
| `goal@rust-projects` | "Prioritize projects built with Rust and Cargo" |
| `design@knowledge-architect@development-scope`, "Who do we build this for?" | "That focus is a preference." Extending it is "too much effort". |
| docs/assumptions.md, README.md | nothing |

**Case.** An agent asks whether to write setup steps for a Python project. It reads the goals, the assumptions and the scope
subject, as the investigation method says. It concludes that this is low priority and permitted. That is the same mistake again.

**Limit.** The owner also said that a consumer is free to do it at their own risk, and that the idea is "to bind and narrow how
this project is built". So it bounds support, as the Git condition does. It is no ban. Whether it belongs in the goal is
the owner's decision. Stating it in `development-scope` needs only a faithful edit.

### 2. `principle@rules-serve-quality` says the checker offers something this branch removed (demonstrated)

The declaration ends: "The checker lets a project put the requirement off until someone has worked on the text."
That was `legacy-records`, removed under Q1480.

- `design@model@record-migration-window`: "Now it cannot pass until someone has judged them all."
- `a_subject_without_an_internal_heading_hides_nothing_else` in crates/testing/tests/foundations.rs expects exit 1.
- `cargo klarch check` in this slot exits 1 on 12 such headings.

The consequence goes beyond a stale sentence. This is the principle's worked example of a rule giving way to quality. The
checker now creates the pressure it warns about, since repeating titles as headings is the quickest way to pass. The owner was told
of this cost and recommends a long branch. The example should say that.

`design@check@design-layout-migration` says a project can write headings "progressively". That holds on a branch only.

### 3. `protect-project-work` contradicts what `generate` does (demonstrated)

The principle: a tool "that would overwrite or delete what it did not make there refuses before its first write, or keeps
it and says so. A file that Git ignores counts too." The same subject, under Generating: `generate` and `check --fix` "delete
anything else in the directories they own, untracked files included".

I wrote an untracked my-notes.md in .knowledge-architect/handbook/methods/ in this slot and ran `cargo klarch generate`. It
printed `my-notes.md retired` and the file was gone. Git had no copy.

The row "Generated files | The sources can make them again" does not cover it, because no source makes that file. Only the
later prose shows the exception, and docs/principles.md omits it. `issue@check@handbook-edit-before-regeneration`
leaves open whether protection is worthwhile.

**Which way?** Either is defensible. The directory may be declared disposable, as slots are, or the tool may keep foreign
files. At present someone judging a new generator gets opposite answers from the principle and from its application.

### 4. Two texts disagree on whether non-use is enough, and the heading overstates the owner

- `design@git@one-tested-way-to-use-git`: "An operation nobody uses any more can go." This stands in the subject that declares
  the Git principle.
- `principle@non-use-is-not-uselessness` covers features and tools, and adds that "a library function that others may call is different".

**Case.** A contributor finds a public function of the Git library without a caller. One page says delete it, the other says find
out its purpose. `design@knowledge-architect@this-repository-s-consumer-interface` settles it, since `git` is internal and
promised to nobody. The principle does not point there. "Others may call" is true of every public function in our crates, so read
alone it protects code the owner calls internal.

**Overstatement.** The owner said past use "is not always indicative" and that it "is an argument for removal". The title says
"Past use says little about future use". The handbook (methods/design.md) says "Past use does not tell you about future use",
right after calling it an argument for removal. The owner called the instructions "clear and actionable", so this is a
wording point. "Does not always tell you" is what they said.

### 5. Guards: two principles give different first questions (risk)

`protect-project-work` says "be no stricter than Git" and asks who lost something this way, "or how someone would in ordinary use".
`non-use-is-not-uselessness` includes "checks" and says a lack of past use is far from enough. For a **new** guard only the first applies.
For an **existing** guard that never fired, both do.

**Case.** An agent finds that a refusal in `worktree take` never triggered in any recorded take. One principle suggests that it goes.
The other asks for its purpose and for the need to be gone. They can be reconciled: name an ordinary use in which it would
matter, then weigh what the guard costs people. Neither mentions the other. I found nobody misled by it.

### 6. The handbook sends an exclusion to the goals, against our own issue and practice

methods/record.md, table under "What did the owner tell you that the next agent would have to ask?": "What they want, or do not want to support",
"We don't serve hospitals.", goes to "A goal, in words the owner confirms".

- `issue@methodology@owner-knowledge-without-a-good-home` says "Goals state what to achieve, and an exclusion is easy to miss there."
- references/foundations.md asks to separate required support, cases outside the promise and cases positively excluded.
- The owner's own exclusions became assumptions here (Git, linear history), because they were meant to bound design (codex:01a27ad6
  L27730). We put the one on Rust in no goal.

**Case.** An owner says in passing "we don't do Windows". The agent proposes a goal. The owner says yes, and later contributors
must bring every compatible contribution back to them. `design@knowledge@goal-authority` warns of exactly this.
"In words the owner confirms" reduces the risk. Letting the row distinguish a boundary of support from a refusal would remove it.

### 7. `linear-development-history` leaves unclear whether we still require it (wording)

"We used to require it because..." reads as if we no longer do. The issue it cites says that it "holds for every project that follows our
workflow". The gate `rebased` and the integration procedure require it. The owner did write "used to **require** linear history
methodology, rather than recommend" (codex:01a27ad6 L75729), so the past tense is theirs.

"The one debatable requirement among those" has no antecedent here. The owner meant the shared procedures for Git, gates, merging and
worktrees.

### 8. The plan claims a little more agreement than was given (small)

The plan says the owner "read the wording of both goals and agreed". The message they answered (c751a0e2 L13163) quoted one
added sentence of `owner-participation-in-design`. The other, on "the familiarity they need to propose a different approach", came
from an earlier commit (ec7a9e3b9), and I found no message that showed it. It is faithful to their words at L11681. Show it to
them with the pull request.

## The dropped principle

`managed-resource-lifetime` said to keep a resource out of reuse until something shows that its last user has stopped. I looked
for each part.

| Part | Where it is now |
| --- | --- |
| A report does not show that work stopped | review method, "Collect the report before releasing the checkout" |
| End the agent first, then look for processes | the same place, in that order |
| No reuse on doubt | `design@worktree-pool@no-timeout-frees-a-lease`, `design@worktree-pool@slot-lease` |
| Isolation is the adopter's | `assumption@routine-agent-access`, setup |

Nothing in the current record cites it or `resource-handoff`. Dropping it is sound. The commit says it "had one use". There was arguably a second. After
SIGTERM to `mutate` alone, its command can go on while the file is restored and another run starts. The old page named
that case. `design@mutate@hard-kill-leaves-the-command` tells people to stop the command, so nobody decides wrongly there. Someone who writes a
**new** tool that lends something would no longer meet the general question. That is a small loss.

The old sentence "Only the owner can authorise irreversible loss of project work" is now "If it is someone else's and cannot be made
again, ask the owner". This follows the owner's division (codex:01a27ad6 L9947) and lets an agent discard its own draft.

## The new and changed ones, tried on other cases

| Declaration | Case tried | Result |
| --- | --- | --- |
| Autonomy in `extensive-agent-assistance` | An agent finds an old "yes, publish" in a transcript | Holds. Design tells it to check authority for irreversible actions separately. |
| Same | A priority has changed since it was recorded | Holds. The agent acts and says so in its report. The subject names this risk. |
| `owner-participation-in-design` | An owner fills a form of facts and leaves the rest to agents | Holds. The owner rejected this on 18 December (codex:01a27ad6 L32089). The goal keeps understanding first, and the handbook says recorded answers are no reason to skip a discussion. |
| `teach-methods-before-rules` | An agent uses it to skip the mandatory reader | Holds. The earlier review's repair is in the declaration. |
| `git-is-reached-through-the-shared-library` | A shell workflow, an independent test, choosing which commits to fold | Holds. All three limits are stated. `mutate` is an open exception with an issue. |
| `git-development` | A contributor offers support for another version control system | Holds, and matches the owner's words at L27730. |
| `lifetime-cost-of-work` | A long search in an agent or in the main session | Holds, and agrees with AGENTS.md. |

The handbook's advice on launching agents, on pruning slots and on mandatory review agrees with the principles.

## Not examined

- Principles and assumptions unchanged since main got a reading for conflicts only.
- I did not read every design subject that cites a changed declaration.
- I ran no agent on the new wording, and no test suite.
- I searched transcripts by phrase. A remark in other words could have escaped me.
- The recheck of removals argued from non-use has its own investigator, so I did not repeat it.

The only file I created in the slot was removed by `generate`. `git status` there is clean. No process was left running.
