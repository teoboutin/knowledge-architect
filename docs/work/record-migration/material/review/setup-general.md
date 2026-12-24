# General review of origin/main..9daad69c3 (version-control component and migration plan)

I started without the authoring conversation. My harness copied some of the owner's messages (Q1484 to Q1490)
into my context. I used them only to check attributions. I had no access to the questions they answered.

Verdict: the move is sound and the merged findings kept their text and conditions. The plan needs repair
before someone starts the pilot from it (1 and 2). One repaired test does not do what its comment says (3).

## Findings, by consequence

### 1. With `legacy-records` off, the pilot loses more than a passing check (demonstrated)

docs/plans/record-migration/README.md, "The branch", says `check` "fails until the end and lists what remains".
I turned the mode off in a separate clone of 9daad69c3, committed, and added a citation to a subject that does
not exist (`design@git@nonexistent-thing`).

| Command | Result |
| --- | --- |
| `cargo klarch check` | exit 1, 294 missing headings. "phase 4 was not judged". The dangling citation is not reported. |
| `cargo klarch commits` | exit 1 on the commit, same 294 findings |
| `cargo klarch generate` | exit 2, "Nothing was written" |
| `cargo klarch show design@git@...`, `show register@git@design`, `show design@gates@...` | "Repair design under <component> before reading subjects", until every subject of that component has a heading |
| `cargo klarch show principles`, `show principle@...` | refused, because the root is not migrated |
| `cargo klarch migration` | refused, since the mode is off. The plan's counts come from this command. |
| `show` on `knowledge`, `model`, `version-control`, goals and issues | works |

Consequence: the pilot will merge, rename and drop subjects cited across the workspace. No tool will report a
citation it broke until all 294 subjects have headings, which is the last part of the plan. After the first
stage neither the owner nor the fresh reader of step 3 can open the pilot's subjects with `show`. AGENTS.md
and the handbook cannot be regenerated, so an edit to the component list or handbook sources stays unpublished.

The issue `retiring-legacy-records` does say that `check` stops at the first phase that fails. The plan does not
draw the consequence. Also unsaid: the guide forbids pushing a commit before `commits` has passed
(`design@knowledge-architect@push-after-the-commits-check`). The plan records the owner's advice to ignore that
check for consumer projects only, so a contributor cannot tell whether they may push this branch. The owner should
settle that. Possible repairs: check citations in a throwaway copy with the mode on, or turn the mode off last.
The second departs from what the plan attributes to Q1486, so it is the owner's choice.

### 2. The pilot's first question already has an account at the root, and the plan does not say so (demonstrated omission)

The first stage asks "how do our Git tools avoid losing someone's work?", and the new design README claims that
problem for `version-control`. The root already answers much of it in
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`, which declares
`principle@protect-project-work` and has passages on slot reuse, pruning and feature worktrees. `git`, `history`
and `worktree-pool` all cite it, and so do `create`, `mutate` and `model`.
`design@knowledge-architect@no-operation-loses-content` covers the workflow side.

The plan scopes the stage "across three components" and leaves the root for the next part. A contributor starting
from the plan could write a second account and learn of the first afterwards. The plan and the design README should
name the root subject and say what each keeps, for example the general promise at the root and what Git makes hard
in the parent.

### 3. The repaired pool test still passes with nothing read when the pool moves to another depth (demonstrated)

crates/version-control/worktree-pool/src/lib.rs, `the_mutation_record_is_the_name_the_mutation_harness_asks_for`.
Its comment says "a move of either crate fails here instead of passing with nothing read". The root is found
as `../../..`. I moved the pool to crates/worktree-pool, fixed the Cargo paths and changed `MUTATE_RECORD` to the
wrong name `knowledge-architect-mutant`. The test passed. `../../..` was then above the repository, no manifest was
found and the test returned.

By reading, not run: a move of `mutate` does fail, and a move of the pool at the same depth goes on reading the file.
So the claim holds for one crate of the two. Searching the ancestors for the manifest would cover both. That widens a second, unlikely case: an
adopter who vendors this crate three levels down and runs its tests. There the repository found is not ours and
`expect` panics. Looking for a manifest that names this project avoids it.

### 4. The issue that proposed this grouping is still open and now reads as if nothing was done (demonstrated)

docs/open-issues/shared-knowledge-of-git-and-agent-operations.md presents a Git group as a suggestion to test
"before moving directories". The directories have moved. No text of these commits cites the issue. Its Git half is
answered by `design@knowledge-architect@version-control-component`. Its harness half may still be open.
docs/plans/engineering-knowledge/first-contact.md cites it, so check that passage if the issue closes.

### 5. docs/roadmap.md omits work the owner put first (demonstrated)

"Before the next release" lists working documents, custom registers and goal context. The new plan and
engineering-knowledge/README.md place the record migration before those. A contributor choosing work from the
roadmap would not learn of it.

### 6. Two counts in the plan do not match (demonstrated)

- The table gives the root 107 subjects. `cargo klarch migration` lists 106, at d6433061a and at 9daad69c3. The
  table adds up to 295, the text says 294.
- "Declare 280 reliances": I count 292 `relies-on` bullets in the design registers of the twelve components
  (125 of them in the root). My count of "rival" or "rivals" is 213, consistent with "about 200". The author may
  have counted reliances another way. The plan gives no command.

### 7. The grounding introduction understates where measurements of Git still are (demonstrated, minor)

crates/version-control/docs/grounding/README.md says many still sit "in the three components below this one". Others
are in crates/gates/docs/design/general.md (from line 441), crates/cli/docs/design/general.md (line 70) and
crates/knowledge/check/docs/design/git-and-the-walk.md (line 49, Git 2.43.0). The plan's version-control section has
the same scope. The gates and cli parts could move theirs, but `check` is outside the plan. The same page says "the
checker relies on some of it too", while the only citation from outside the three tools is from `gates`.

### 8. Smaller points in the plan

- It does not say whether the present branch merges first or is itself the long-lived branch. The mode is still on
  here, although "off from its first commit" is the rule and three commits exist. "The pilot is next" leaves the
  first action (merge, create a branch, turn the mode off) to be guessed.
- "In that same plan", for section 7 of roots.md, refers to a plan named one section earlier. Name it. The section
  does list ten issues and all ten files exist. It suggests moving one to Journal, a component that no longer exists.
- The version 0.12 skill is quoted without its place:
  crates/agent-skills/content/skills/decision-recording/SKILL.md, lines 87 to 92, at tag v0.12.0.

## The five questions

**1. Behaviour and tests.** I found no live code, build file, workflow or release step that still assumes the old
place. The release workflow uses package names and release.md reads directories from Cargo metadata. There are no
symbolic links. `cargo klarch commits` passes on the three commits and on the four before them, whose trees have the
old layout. The repair of `package_include.rs` is sound: Cargo itself refuses a missing member, and the final assertion
fails if no nested crate is read. The pool test is finding 3. By reading, `this_repository.rs` in cargo-reader and
`dependency_rules.rs` already follow workspace members and fail on an empty list. The other path-based tests I read
fail when a file is missing. The example output in crates/gates/src/gates.rs is only sample text.

One command in the record now reads less: `grep -ln unreachable_pub crates/*/src/lib.rs` in
docs/open-issues/the-tools-facade-head-names-neither-gates-nor-mutate.md lists 5 crates where a recursive search
lists 12. The issue dates its count to an earlier milestone, so the count is history, but someone repeating the
command would be misled. The move of the knowledge crates had already broken it.

**2. Consumers.** Package names, versions and dependencies are unchanged. The crates.io pages of 0.12.0 for the three
crates link to blob/main/crates/{git,history,worktree-pool}/README.md. Those links will be dead from the merge until
0.13 is published, and stay dead on the 0.12.0 pages. The knowledge move did the same to the check link on the cli
page and got no changelog entry. I see no need for one here: nothing a consumer must change or can use.
The new pages point to the new places. Tell the owner about the dead links.

**3. Project record.** The five findings are word for word the same, with version, source and "not measured" limits.
I compared both old pages with the new one. All six citing places still say something true. No old citation remains
outside archived plan material. The dropped sentence about measurements beside design arguments is now, better, in the
register introduction. Statements made wrong or incomplete are findings 4, 5 and 7.

**4. Architecture.** Yes for findings about Git and for what stays with `git` or the pool: the component subject gives
a usable rule and a condition for reconsidering it. No for design, where the boundary with the root is missing
(finding 2). The parent has no design subject yet, so its value over a plain place for findings is still a bet, and the
text says so.

**5. The plan as guidance.** Its evidence table, method and order are usable, and the quotation from 0.12 is accurate.
In its original place the rule covered decisions "such as a default approved in a batch", and it asked to bring a tie
to the owner. The plan's "arguments that nobody had made" is a fair reading of it, not a quotation. Findings 1, 2 and 8
would stop or mislead a contributor who starts now.

## Not checked

- I did not repeat the gates, `cargo publish --dry-run`, package lists or anything on Windows or macOS.
- I did not try a squashed migration, which the plan already leaves open.
- I did not check the plan's account of the owner's answers against the transcript.
- I did not check the five findings against Git's documentation again, only against their earlier text.
- I did not open the crates.io pages. The dead links follow from the CRATES-IO.md files at v0.12.0.
- My search for tests that read nothing was by pattern and reading, not by mutating each test.

I restored the slot to 9daad69c3 and removed the trial clone. No process of mine is still running.
