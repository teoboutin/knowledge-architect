The main repair is sound: the claims that the project owes consumers a tool are gone from the passages it touched. I found six defects, all in the record, not in code. Three are missed or misattributed claims that would mislead a maintainer now. The other three are smaller.

I compared `9045314` with `c5b1022` and recovered the old goals from `b587c252d^`. The owner's replies to Q1021–1028 came from the journal (L81653 and L81693). I changed nothing and ran no gates.

## Demonstrated defects

**1. The old promise survives under a third principle.**
- **Location:** `crates/knowledge/query/docs/open-issues/no-command-lists-the-numbers-in-use-in-a-plan-across-its-history.md:42-43`.
- **Evidence:** It says the hand search is "a task of the kind `principle@incomplete-verification` gives the published checker". That principle (`docs/principles.md:570`) is about making missing coverage visible and gives the checker no tasks. `b587c252d` swapped `goal@tasks-a-tool-does-better-are-the-tool-s` for it and left the argument as it was.
- **Consequence:** This is the exact error the commit sets out to repair. A maintainer triaging the issue would still think a principle assigns the task to the checker. This file has no "former installed suite" warning.
- **Cause:** The commit message names only two replacement citations, tools and judgement and product scope. A search by those destinations cannot find this one. The old goal citations in the diff of `b587c252d` would.

**2. `components.md` still credits xtask with the criterion this commit removed.**
- **Location:** `docs/design/components.md:915-917` and `:937-939`, both citing `design@xtask@a-local-task-is-the-maintenance-tool-s`.
- **Evidence:** Both say xtask holds tasks "this repository's own instructions require, or whose procedure they fix". The cited subject (`tools/xtask/docs/design/general.md:13-29`) now asks whether the work is specific to maintaining this repository. The second passage uses the old test to justify the component's single purpose.
- **Consequence:** The two tests disagree when our instructions require a generic operation. `components.md` places it in xtask. The new subject treats a shared operation as separate from our use of it. The old text settled that case by excluding tasks the installed text asks of every project, and by keeping a local command only until a published crate shipped its generic part. Neither rule is stated in the new subject.
- **Also affected:** `the-merge-predicate-has-no-command.md:8-10` in xtask's issues infers placement from "a procedure this repository's own instructions fix". Its conclusion probably holds, but its stated ground no longer does.

**3. The prior-art issue now misstates its evidence.**
- **Location:** `crates/knowledge/methodology/docs/open-issues/no-installed-procedure-runs-a-survey-of-prior-art.md`, "Why it matters".
- **Evidence:** The new text says comparing "the other engines with a partial account of the system" can hide a concept, and that "the boundary inventory above exposed three". The Context describes two separate cases:
  - One project surveyed two open engines.
  - Another project (ventus) inventoried the boundary of the earlier system its design was replacing. The three missing concepts came from this one, after a partial reading of that earlier system.
- **Consequence:** A method designer would take this as evidence about surveying external engines. It actually supports fully inventorying a predecessor system. No recorded evidence shows an engine comparison missing a concept.

**4. An edited issue still relies on the retired goal, now unnamed.**
- **Location:** `docs/open-issues/this-repository-s-own-tools-are-not-checked-for-a-generic-part.md:24-25`.
- **Evidence:** It still says "the goal's purpose, one toolchain for every target project, stays unmet". The commit rewrote the introduction but left this. No goal is cited in the file, and I found no current goal that states this purpose. `common-development-workflow` covers common practices, which is a different claim.
- **Consequence:** The audit still reads as closing a gap against a binding goal. The "former installed suite" notice softens this but does not identify the goal as retired.

**5. The performance issue adds an old condition to a current goal.**
- **Location:** `crates/knowledge/methodology/docs/open-issues/improving-performance-has-no-activity.md:26-28`.
- **Evidence:** It says `goal@usable-development-methods` covers each activity "whose generic part knowledge-architect's owner has taken in". The goal says "each activity" and has no such clause.
- **Consequence:** A reader would attribute the owner's reservation to the wrong source. `shared-product-scope` is where it lives. This predates the commit but belongs to the same class.

**6. The plan describes repaired passages as still broken.**
- **Location:** `docs/plans/engineering-knowledge/recording.md`, "A citation can keep its destination and lose its authority".
- **Evidence:** It says the rename issue's words "still say that the project owes a command", and that "the live xtask design… also attributes the earlier promise to the principle". This commit removed both, then added "The repair reached beyond knowledge" directly after.
- **Consequence:** Someone using this as the worked example will look for defects that are gone. It needs the past tense or a named revision.
- **Related gap:** The section names only `built-on-the-model.md`. The gates, scaffold and release passages came from a second goal, `generic-tools-and-procedures-are-shipped`, in `docs/goals/together.md`. That goal said a part is taken in "by that owner's choice, and not because it is generic". A reader recovering the gates example from the named file would find the wrong promise.

## Unresolved question

**Who may add a gate to the recommended list?** The old text said a gate "enters the list on the owner's word". `crates/gates/docs/design/general.md:58-63` now calls recommending "a separate decision" without saying whose.

This matters for a gate already shipped but optional, such as `cross_clippy`. `shared-product-scope` reserves taking a capability into the product, and that has already happened here. The old rule was argued from the retired goal, and `d0741f981` attributes only specific gates to the owner. I therefore can't say whether a standing reservation was lost or an overreach was correctly dropped. The owner could settle it in one sentence.

## Challenged and found sound

- **Specific owner choices survive** for the documentation and clean-tree gates, `cross_clippy`, transcripts, the mutation tool, feature worktrees, the history commands, and the accepted reword and phrase-search tasks.
- **Removing the quoted owner reservation** from the recorded-mutation issue was right. The quoted sentence belonged to the old goal, not to the subject cited for it.
- **"Between them, two scripts…"** in the rename issue matches its listed instances and is more accurate than before.
- **Dropping `skill` from the xtask introduction** matches `main.rs`. The merge-predicate issue still lists `skill` as an existing command at line 22, which is older staleness.
- **The plan's account of the owner's two effects of a rename tool** is faithful, and it correctly says no agent behaviour has been observed.

## Recommendations, separate from the defects

- Repeat the sweep from the removed goal citations in `b587c252d`, not from their replacements. Read each surviving argument, whatever it cites now.
- Consider stating in the xtask subject what the owner said at Q1022: routine local project tasks should be automated, with xtask as their destination. The plan records this, but the subject only says what may stay there.

## Limits

- I read every changed hunk, but not every document that cites the changed subjects.
- My search for leftovers used the old goals' vocabulary, so a paraphrased promise could remain.
- I did not trace each owner acceptance to its original conversation. For most I relied on the earlier record.
- I read the owner's messages closely only for the Q1021–1028 exchange.
- I listed earlier worker reports but did not open them, so some findings may repeat theirs.
