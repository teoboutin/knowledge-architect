# Plans, issues and subject registers. What the design was for and what still holds

Read at 7a160b88e. Paths are relative to the repository root. An older path is
written as `REVISION:path`. Short names used below are

- MP for crates/knowledge/model/docs/design/plan-documents.md
- MR for crates/knowledge/model/docs/design/registers.md
- CR for crates/knowledge/check/docs/design/registers.md
- OP for v0.12.0:crates/model/docs/design/plan-documents.md
- OA for v0.12.0:crates/agent-skills/docs/design/plan-documents.md
- SP for 19312941d:docs/plans/structured-plans/README.md, the milestone that first gave plans a checked structure
- FP for 3cf8078f3^:docs/plans/project-foundations, the retired plan that replaced that structure

Statements marked **tried** were exercised in a disposable project with a release build of the
checker. No Rust or TOML file changed in a commit made after that build. Statements marked **read** come from source or
history. **Inference** marks my own reasoning. No test suite or gate was run.

## What to decide with this

1. One plan shape, a free outline, a tool-owned location and a project-wide plan listing all
   survive challenge. Keep them, with shorter arguments.
2. Three arguments no longer hold as written. Planned paths rest on plans being the only place
   that describes unbuilt work, which the agreed implementation gap design ends. The promise that
   splitting the plans directory rewrites no citation is too broad. The claim that per-instance
   options cannot sit in the manifest is a preference stated as an impossibility.
3. Moving design and grounding to the subject shape left a group declaration beside them
   accepted in silence. This is a small regression in Check.
4. Freeing the plan outline also removed the only mechanical route to a plan's secondary
   documents. Two documents of the active plan cannot be reached from its README today.
5. MP still has fifteen subjects shaped by the retired layout. About six questions remain.
6. Check's public README describes plan kinds that no longer exist.

## Plans

### How the representation changed

| When | Representation | What it was meant to serve |
| --- | --- | --- |
| Before 2 October 2026 | Prose files, fixed by a skill and unchecked | The founding issue says a decision taken but unbuilt existed only as prose, and nothing told another session or branch what was decided (19312941d^:crates/core/docs/open-issues/structured-plan-documents.md). |
| 272e5330c and d6d2398c4, 2 and 3 October | Anchor `plans`, registers `spec` and `milestone`, one anchor per milestone, four item registers identified by section | Checked citations of plans, a record whose threads and arguments could cite each other, and slice names unique only inside a milestone |
| 518cf47ca, 13 November | Every plan document a directory with a closed set of files. A landed slice frozen under harvested/ and read for definitions only | Keep deliberation out of the text searchers had to read, and stop finished records from failing checks as the project moved |
| a93779630, 19 December | One directory per plan, any authored Markdown, optional `item`, unchecked material/ | Let the explanation take the shape the work needs |
| b1d7a359c, 20 December | No committed listing, and the plans directory may be absent | Remove edits to a shared generated file |

The order matters. The first structure was wanted by the owner, including citable items and
citations by kind (SP, arguments a6 and a42). The owner also
said a wholly different model was acceptable for plans (a67). On 18 December the owner agreed to
keep thread and argument identities for the time being, with free sections left for later
(FP/material/transcripts/1.txt, Q90 and Q91). The next day's implementation went to free sections.
FP/planning-execution/README.md, under Q414–421, records the later agreement. I found no committed
transcript of that exchange, so its wording and the exact assent are known only through the plan.

### Which arguments survive

| Subject in MP | Verdict | Reason |
| --- | --- | --- |
| `plan-register` | Survives | A spec and a milestone differed in how many branches they predicted. Reclassifying work as it grew changed its address without changing what a reader needed. The present account says this. It omits the original need, which was that other sessions could not discover or check unbuilt decisions. Restore that. |
| `plans-dir-fixed` | Survives on one reason | A shared method can name the path. The older parity argument, that a declared path would be the only one among built-in homes, adds little. The stated price is one move at adoption. |
| `plans-at-root` | Partly | See below. |
| `plans-split-dirs` | Survives | A reader looking for continuing work needs the whole set. The slug names the two directories the design abolished and now misleads. |
| `plan-document-directory` | Survives, incomplete | It explains why progress belongs where a newcomer looks. It says nothing about finding the other documents. |
| `plan-model-first-class` | Survives | Shared discovery repaired a real problem. At v0.12.0 the layout was read in three units that no test compared (v0.12.0:crates/model/docs/open-issues/the-plans-layout-is-read-in-three-units.md). The title answers a different question from the slug. |
| `plan-document-kinds` | Survives, slug obsolete | One name per plan lets a reader find every caller. There is now one kind. |
| `plan-items-by-section` | Survives, overstated and slug reversed | Items are now independent of sections. MP lines 86–87 say no reader used the categories to drive work. One did. The audit seed selector read “What is already decided”, as Check's own account still says (crates/knowledge/check/docs/design/plan-documents.md) and as FP/planning-execution/README.md notes. |
| `plan-item-scope` | Survives as a choice, evidence expired | See below. |
| `item-registers-built-in` | Survives | One meaning for the syntax across projects. A sentence would do. |
| `spec-directory-is-an-anchor`, `milestone-entries-are-directories`, `slice-directory-is-no-anchor` | One question | Together they say that the plan directory is the only namespace, however its documents are nested. The first argument still matters. Nested anchors would let two plans' subdirectories collide and would change citations when a document moves. |
| `a-harvested-slice-is-frozen`, `a-harvested-slice-is-cited-from-inside-its-milestone` | Problem survives, names do not | Evidence must be preservable without conforming to today's rules. Nothing is harvested or frozen now. |

### A split of the plans directory would rewrite citations

MP line 37 says a later split adds anchors and rewrites no citation. The argument dates from when
plans were to be cited under the root component, so that new plans could be added as
`plan@core@<id>` beside existing ones (SP, a13). The anchor then became the fixed word `plans`
(a80), and the sentence was carried forward.

Today a plan that moves to another directory changes from `plan@plans@<id>` to another anchor, so
its callers change. Plans left in place keep their citations. Items keep theirs in either case,
because the plan's own name is their anchor. No project can perform the split anyway. The tool
fixes the location, and **tried**, a `[registers.plan]` table is refused in phase 1. State the
narrower fact or drop the sentence.

The two owner premises still stand as reports. Few plans should be open at once, and plans break
each other when designed ahead of one another (a39 and a40). This repository has two open plans,
which fits the first but proves nothing about other projects. The clause saying that one directory
keeps them in view reads as the owner's words. In the source it is an agent's conclusion. The
second premise was also used for the opposite cause, to argue that plans should cite each other's
items (a59).

### Why cross-plan items were refused and later allowed

The refusal was the owner's, and its reason was timing. Item citations force detailed redesign of
one plan at the moment another retires, which may be a bad moment (a85). Whole-plan citations plus
a question issue on the citing plan were the substitute (OA, `retiring-plan-opens-issue`). The
agent's own withdrawal rested on concurrent dependent plans being rare (a84).

The reversal has a concrete base. In the parent of 3cf8078f3 the foundations plan cited items of
the operations plan nine times, one of them as a syntax example, with none in the other direction.
A sequencing table named successive items of the other plan (FP/README.md 573–577). Citing the
whole plan could not have expressed that order.

**Tried.** Removing a plan leaves an item citation in another plan dangling and the check fails.
So the owner's original cost has returned. MP line 94 says the judgement was reversed and never says
what the cost was. Say that the retiring contributor should establish whether the premise still
holds without having to redesign the other plan then.
`design@methodology@retiring-plans` already carries that half.

Both plans have retired. Outside material/ there are now no item definitions and no item or planned
citations under docs/plans. The capability is cheap and has a demonstrated use. The present tense in
MP lines 92–94, “two active plans are large enough”, is stale.

Items stay refused outside plans. **Tried** from an issue, the repair names the whole plan. That
remains sound, and a commit message gets the same refusal, because a plan leaves and the maintained record should not depend on its interior.

### What a free outline lost

Eighteen ordered sections proved presence without proving usefulness. That argument survives, and
the old rule was not even complete. An unexpected section passed, as an adopter's review found
(v0.12.0:crates/check/docs/open-issues/a-plan-readme-s-level-two-section-outside-the-fixed-list-passes.md).

The old layout also did something useful. A milestone's generated index listed every slice, live or
harvested. Now neither the inventory nor the check looks past the README.

- **Tried.** A nested authored document that no README links to passes the check. The plan listing
  and a partition of the plan register with bodies deliver the README alone.
- **Observed here.** Following relative links from docs/plans/engineering-knowledge/README.md
  reaches 21 of 23 authored documents. across-methods.md and examples.md link to each other and
  nothing else links to them. Every
  file under material/ is linked from some document.
- CR argues for heading registers that “a subdocument nobody links is a home nobody finds”, and
  subject areas enforce the same through maps. Nothing explains why a plan differs.

A difference can be defended. A plan is a draft, and a mandatory map would punish the exploratory
note that the free shape exists to allow. **Inference.** The need is a way to see the other
documents, not a rule that every one be mapped. Showing the authored documents when someone opens a
plan would serve it without another obligation. That is a proposal for discussion.

### Material is preserved evidence, with one trap

The old freeze exempted a landed slice from content checks but still read its definitions, so later
slices could cite it and a number could not be reused (OP, `a-harvested-slice-is-frozen`). Its cost
was that an obsolete file could satisfy or collide with a current reference. Material drops the
definitions. The original motive is stronger than MP says. Judging a finished record against each
later tree makes someone edit history until it passes.

A plan reserves material/ only directly under its root (crates/knowledge/model/src/plan.rs). A
subject register reserves the name at every depth (`subject_material` in
crates/knowledge/model/src/entity.rs). **Tried.** A Markdown survey in a plan's nested/material/
defined a slug that collided with the live item and stopped the run in phase 3. A CSV file there
was refused with a repair pointing to the root material directory. The Markdown case explains
nothing about material. MP lines 126–129 state the root rule but give no reason for the difference.
Someone who learnt the convention from subject registers will be surprised. Align the two or say
why they differ.

### Planned paths need a new argument

`design@model@planned-path-form` allows `planned@` only under docs/plans, “since a plan document is
the one place that describes unbuilt work”. It declares reliance on `plan-register`. At v0.12.0 that
was a deliberate division in which design homes held built intent and plans held unbuilt intent (SP,
a45).

The agreement in docs/plans/engineering-knowledge/implementation-gaps.md ends the division. An
agreed design may enter the record before any implementation and with no plan. A design subject with
a gap could then need to name a file that does not exist. It would be refused a checked form and
told to name the plan that creates the file, which may not exist. The implementation-gaps branch
leaves the restriction and its reason in place.

Another reason might justify the restriction. A design should perhaps describe a missing behaviour
without fixing a file path. Nobody has made that argument yet. Raise it before the gap work
integrates. The same work requires revising the opening of MP, which says plans hold the work still
to do and its reasoning.

## Issues

### What each part of the entry was for

File registers arrived in a9ea4f28a on 5 September 2026, replacing one shared tracker per component.

| Feature | Original reason | Today |
| --- | --- | --- |
| One file per entry | Sessions editing a shared tracker with stream editors had replaced text across entries more than once. Each entry also gets its own history, and deleting it exposes every caller. | Survives. The last two reasons are the durable ones. The first is a report without a preserved instance and depends on how agents edit. |
| Closed kinds | Unknown kinds would owe the wrong three subsections in silence. | The subsections are gone for new entries. CR now argues that a kind filter finds the intended work. **Tried**, `issues --kind nonsense` prints an empty listing and exits 1 without naming the accepted kinds, so the filter does not yet deliver that benefit against a misspelled query. |
| Mandatory Summary, Details and kind-specific subsections | Let a reader judge and act. | Replaced by introductory prose. FP/knowledge-recording/README.md, Q515–519, gives the reason. Small observations should be cheap to file, and a compulsory closure section was read as authority for a particular fix. |
| `deferred` | Name a trigger. | Retired. The owner reported such issues were hard to schedule (Q510–514). |
| README and generated index | The README kept Git from dropping the directory, and an index nobody generates silently stops listing. | Both reasons expired once homes derive from declarations and listings from the model. |
| Final Supplement | Lets a reader omit detail while judging relevance. | Survives as a use of `show --without-supplement`. |

**Tried.** An introduction alone passes. A fenced block alone does not count as an introduction.
Closing the last issue leaves the check passing and `show` still names the destination with zero
entries.

The old kind list carried a warning that the design has since dropped. The list might grow with
each situation until it stopped partitioning anything
(909bcd4ad:tools/knowledge/docs/tripwires.md, `issue-kind-list-grows`). With no subsections at
stake, that is now the main risk of customised kinds. One sentence beside the choice would keep it.

`kinds` in the manifest **replaces** the defaults. **Tried**, declaring one kind made `observation`
invalid. The README says so. The comment in crates/knowledge/model/src/manifest/registers.rs calls
it an extension, and MR does not say which it is.

### Groups and options beside the instance

A group is a directory so that `ls` shows it and regrouping changes no citation. That survives, and
so does checking the declaration in both directions. The only register.toml files in this
repository belong to test projects, so we have no use of our own to learn from.

CR says group options “cannot sit in the manifest without a table keyed by anchor”. That was a
reason to dislike such a table, not a proof. The manifest now records component attachments beside a
register and has a table for each location. The choice also sits uneasily with MR, where
declarations go in the manifest because what is checked is said in one place. The better defence is
locality. Someone adding a group edits one directory. That is my argument and not a recovered one.

### A group file beside design or grounding is now ignored

CR `instance-options-beside-the-instance` reports a register.toml beside a heading register, since
“left silent it looks like configuration that took effect” (`heading_home` in
crates/knowledge/check/src/check/registers.rs). Design and grounding were heading registers when
that was written. The check now skips `Shape::Subject`, and the subject reader passes over files
that are not Markdown.

**Tried.** A register.toml declaring a group in docs/design/ passes, and so does one in
docs/grounding/ with no other content. A CSV file beside the design map passes too, although
material/ is the reserved place for supporting data. The old concern applies unchanged. Subject registers have
areas, so an author might well try groups there. Extend the finding, or decide what a subject
register does with stray files in general.

## Subject registers

### The change of unit was deliberate

At v0.12.0 an entry was one decision at level three, titled with its answer, and level two merely
grouped. The present subject answers a reader's question and may join several decisions. The reasons
in `design@knowledge@design-subjects` survive. Splitting by argument produced chains of references,
and tracing the fate of each instruction missed the need behind it.

Some of the old protection moved to judgement. A decision with its own heading could not be buried,
and a rejected design could not be mistaken for the current one in a search result. The second
argument for a separate home had largely failed already. The owner had proposed placing
alternatives under the choice, and shared alternatives were the one objection still standing
(v0.12.0:docs/open-issues/a-rejected-entry-could-sit-under-the-head-it-lost-to.md). The migration
survey counted 206 of 218 alternatives with one citing entry and 12 with more (Q500–504). Most could
move. A shared one still needs a single home.

### What the shared organisation protects

| Rule | Problem it answers | Verdict |
| --- | --- | --- |
| Areas nest and subject identity ignores location | A topic outgrowing its file used to threaten every citation. | Survives. |
| Maps state order and files establish existence | Trusting the map hides an omission. Trusting names loses the order. | Survives. This is the clearest argument in MR. |
| Design begins as a directory | Agents tend to extend one file. | Survives as an owner observation, unmeasured. |
| At least one internal heading | Lets an outline expose a premise the title hides. | Defensible. Presence cannot show that it helps, which is the argument used against mandatory plan sections. The distinction is that authors choose the wording freely. |
| Absent homes are valid | Git keeps no empty directory. | Survives. Derived homes replaced placeholder files. |

Component-wide `design`, `grounding` and `issue` have a separate justification. A visible
destination prompts someone to record. That is why a missing issue directory is no longer a
finding while the register is still shown.

### Custom registers

The earlier report at docs/plans/engineering-knowledge/material/model-recovery/carriers.md covers
the history, and 0a2924dfe retired directory registers on its evidence. Four questions remain
separate. What kind of knowledge is it, who carries it, where does it sit and how is it organised?
`design@knowledge@custom-registers` holds these apart well.

- The file shape still has a real distinction to protect. The adopter's interpretation register uses
  a status that tells code not to depend on an ambiguous reading. A subject register cannot express
  that as checked metadata. The open issue `issue@knowledge@custom-subject-registers` states this
  correctly. **Tried**, its two reported refusals still occur. A custom subject accepts neither a
  warning tag nor a design's declared reliance on it. I did not inspect the adopter.
- `dir = "."` has no recorded user, and a location using it can carry nothing else. A body of
  knowledge kept there cannot have its own issues. Neither fact appears in
  `design@model@home-at-the-carrier-path`.
- After the agreed phase-out of custom heading registers, only goals and migration-era registers
  would use CR `heading-register-two-shapes`. Its long case for a mapped directory would then serve
  a goals home that the owner prefers to read as one document (FP/project-record/README.md,
  Q231–234). Review it with that phase-out.
- Another loss was automatic. `search-whole-for` let a project say its interpretations must be read
  whole for certain components. `design@knowledge@recognising-relevance` keeps the reason and
  explains why teaching replaced it. I would not restore the option.

## Stale statements to correct

| Where | Problem |
| --- | --- |
| crates/knowledge/check/README.md 243–244 | Says `spec` and `milestone` are the plan documents, with threads, arguments, criteria and acceptance as items “described below”. The section below describes `plan` and `item`. |
| crates/knowledge/check/README.md 394–395 | Says the record search uses the Supplement cut. That search has been retired. |
| crates/knowledge/check/README.md 467–469 | Speaks of a frozen file under a milestone's harvested/. The name has no special meaning now, and **tried**, a broken citation in a plan's harvested/ directory is reported like any other. |
| Module comment of crates/knowledge/check/src/check/registers.rs | Counts `rejected` among component registers and calls every missing home a finding, then contradicts itself for file homes. |
| `Constructed::Plans` in crates/knowledge/model/src/entity.rs | Says the plans directory owes a README beside its two homes. The README is optional and there is one home. |
| `rel_from` in crates/knowledge/model/src/index.rs | Justifies upward links by two generated indexes that no longer exist. |
| MR lines 153–156 | Lists settings refused on a built-in register and omits `discovery`, which the code also refuses. |
| `issue@model@plan-citations-in-goals` | Quotes two passages no longer in the record. **Tried**, a goal citing a plan is refused and an issue citing it passes. Closing it needs only a plain statement of the rule. |
| `issue@model@tree-rs-holds-the-plans-layout-beside-the-declared-paths` | Its question may stand. Most of its evidence concerns the old layout and slices. |

`issue@model@old-plan-collections-look-like-misnamed-plans` is still valid. **Tried**, a
milestones/ directory holding a README and one old milestone is told to rename itself, which would
collapse the collection into one plan.

## A smaller set of explanations

Changing the plan solution suggests these questions. The grouping is a proposal.

1. How does another contributor discover unbuilt work, and why is there one kind and one listing?
   Combine `plan-register`, `plans-split-dirs`, `plans-at-root` and `plans-dir-fixed`.
2. What may an author arrange freely, and how does a reader find the rest? Combine
   `plan-document-directory`, `milestone-entries-are-directories` and the Check subject.
3. What does a plan name identify? Combine `plan-document-kinds`, `spec-directory-is-an-anchor`,
   `slice-directory-is-no-anchor` and the path refusal in paths-and-links.md.
4. When is part of a plan worth citing, and what happens when the plan leaves? Combine
   `plan-items-by-section`, `plan-item-scope` and `item-registers-built-in`.
5. How can evidence stay as observed? Combine the two harvested subjects and Check's
   `a-frozen-file-is-guarded-by-the-review`.
6. What must a reader of a broken plan directory still recognise? Keep `plan-model-first-class`.

The first two concern what readers can discover. Their reasons belong in Knowledge, which now lists
plans in `design@knowledge@kinds-of-account` without explaining their organisation. Model keeps
identity, discovery and exclusion. Check keeps what it enforces and what it leaves to review.
Methodology already explains lifetime, handoff and retirement, and needs no copy.

`a-harvested-slice-is-frozen` is the most cited subject here. Its callers in commit-messages.md,
reference-lints.md, run-model.md, entities-and-headings.md and git-and-the-walk.md all want the
exclusion of material. One rename can serve them.

## Questions for the owner

1. May a design subject with an implementation gap name a planned path? If not, what is the reason
   now that plans are no longer the only account of unbuilt work?
2. Should opening a plan show its other authored documents? Is an unlinked document acceptable in a
   draft?
3. Should material/ mean the same at every depth in plans and subject registers?

## Limits

- The planning exchange Q414–431 has no committed transcript. Neither does the September discussion
  that chose file registers. Their reasons come from plan summaries and commit messages.
- Counts of item citations come from text searches outside material/ at the named revisions.
- Reachability in the active plan follows inline relative links only. Documents named in plain
  prose or by a reference-style link would be missed.
- A complete old project was not migrated.
- Earlier recovery reports were used as leads. The history of custom registers relies on one of them.
