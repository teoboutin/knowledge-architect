# Knowledge integrity and faithfulness review, first contact

Subject `fd1a226df`, compared with `25a993f02`. Intermediate review.

## Assessment

The increment does what the owner agreed to, and the accounts given to the
owner match the tree wherever I could check them. I found no invented
decision and no essential responsibility weakened between the old and new
shared introduction. Findings 1 to 3 are worth repairing before building
further on this page. Finding 1 needs a decision. The others are corrections
to records or wording.

| # | Finding | Weight | Confidence |
| --- | --- | --- | --- |
| 1 | The root was exempted because the project introduction explains it, but that introduction may be empty and nothing reports it | Medium | High |
| 2 | Two standing design subjects now contradict the built result | Medium | High |
| 3 | The settled page order and its reasons are only in the plan, which points to a design subject that omits them | Medium | High |
| 4 | “Grounding” means two different things on the newcomer's first two pages | Medium-low | High on the text, moderate on the effect |
| 5 | The repository guide keeps the “it leaves when” column we now teach authors to avoid | Medium-low | High |
| 6 | The changelog does not tell adopters that their introduction moved to the top | Low-medium | High |
| 7 | The project-wide issue listing was dropped from the agreed lookup table | Low | High |
| 8 | Smaller drift in the plan, README and remaining compatibility prompts | Low | High |

## Findings

### 1. A project can arrive with no account of what it is

- Q899 (discussion, “The root component”) exempts the root because “The
  project introduction already serves that purpose”. The owner agreed on
  that premise.
- `crates/knowledge/docs/design/project-knowledge.md:314` repeats it: “Let
  the project introduction explain the implicit root.” Setup tells adopters
  the same (`.knowledge-architect/handbook/references/setup.md:29`).
- The introduction is optional. `references/handbook.md:18-21` says it “can
  stay empty if the assembled page already gives readers what they need”.

**Reproduced.** I ran `klarch init` with two nested components in a scratch
repository. The source it wrote contains only “Introduce this project here.
This source may be empty.” The page opened with “Working with
knowledge-architect”. The map's root line was `p  .`. The check reported
`PASSED: no findings`.

**Consequence.** Every component must explain itself while the project need
not. No other part of the assembled page can supply the project's purpose, so
the condition for leaving the source empty never holds for that row. The first
familiarity in `design@knowledge@contributor-familiarity` is the one that can
be missing silently.

**Limits.** A new project may have little settled scope, and a required field
can invite filler. The plan already weighs this for components. This
repository has an introduction and is unaffected.

**Recommendation.** Tell the owner that the premise of Q899 is only a
convention. At least change the handbook reference to say the project's
purpose always has to come from here. Whether the checker or `init` should
report an empty introduction is a choice for the owner.

### 2. Two design subjects describe the previous design

**a. Component declarations.**
`crates/knowledge/model/docs/design/anchors.md:181-183`, in
`design@model@a-component-carries-what-a-project-attaches`, puts the list on
the register “because a Component is declared by its path in `[project]
components` and has no table of its own: a table per Component would declare
the Components twice.” Each component now has an inline table with a path and
a description. The stated reason for keeping register lists elsewhere is
gone, and nobody has said whether the conclusion survives. A maintainer could
now reasonably add `registers = [...]` to that table, or cite this passage to
argue that the new format is wrong.

**b. Position of project prose.** `crates/create/docs/design/general.md:134-135`,
in `design@create@init-keeps-existing-files`, says to “Preserve project prose
after the managed introduction.” `handbook::assemble` now puts it before
(`crates/knowledge/methodology/src/handbook.rs`, `format!("{introduction}\n\n{shared}")`).
Someone following this subject would restore the old order.

No commit in the range revisited either passage. The model design documents
were not edited at all beyond the directory move.

**Recommendation.** Correct (b). For (a), re-argue the choice from what still
supports it. One candidate is that an attached register's scope and its
carriers are read together. Avoid only swapping the wording.

### 3. The reasons for the page's shape would retire with the plan

`first-contact.md:311-313` says Q902–905 settle five things, including “the
separate local and shared introductions” and “early vocabulary and citation
reading”, then says “See `design@knowledge@contributor-familiarity`.” That
subject (`methodological-knowledge.md`, from `##contributor-familiarity`)
covers the five kinds of familiarity, the limits of checking, the narrative
and the choice of example. It does not cover:

- why the project speaks before the shared text;
- why vocabulary comes before the methods, so later methods can assume it;
- why the first lookup is a register and not a chosen goal. The plan explains
  this at lines 323-327: the example stays stable and still works with no goals.

`design@methodology@root-introduction` is also silent on order. The two
maintenance comments in the shared introduction source point to subjects that
do not explain it either. An editor could swap the order back, or replace
`register@goal` with a concrete goal, without meeting the reason.

**Recommendation.** Add these three reasons to `contributor-familiarity` or
`root-introduction`, then let the plan point there.

### 4. “Grounding” changes meaning between two consecutive pages

- `AGENTS.md:84` introduces Grounding as the answer to “What did someone
  observe, measure or report?” Recording and foundations agree
  (`record.md:38`, `foundations.md:24`).
- `methods/investigate.md:11` uses Grounding for “Which commitments and
  earlier choices constrain a repair?” In the new table those are goals and
  design subjects.

The investigation wording is older. The conflict matters now because
AGENTS.md defines the term immediately before sending every contributor to
that method. A careful reader could file a commitment as evidence, or look for
constraints among surveys.

**Recommendation.** Rename the investigation row, for example “Constraints”.

### 5. The local guide still asks when knowledge “leaves”

Q909 replaced “when it leaves”, and `methods/author.md` now teaches the reason.
`AGENTS.md` sends every contributor to the repository guide for “where project
knowledge lives”. The guide has a second section with the same title, “Where
knowledge goes”, with the column “it leaves when”. Its cells show the
predicted effect:

- a design area leaves when “the shared design changes”;
- owner rulings behind a goal change leave when “keep the approved direction
  in the goal home”, which answers a different question.

Reworking this table is an agreed deferral (`first-contact.md:236`), so its
continued existence is no defect. The deferral covers comparing destinations.
It does not mention that this column is the pattern the owner described.

**Recommendation.** Rename the column and fix those cells now, or add the point
to the plan row. Say how the local table relates to the shared one.

### 6. Adopters are not told that their text moved

The local introduction used to follow the shared text and now opens the page.
The entries for the next release describe the map, the lookups and the
arrival guidance (`CHANGELOG.md:205-209` and `271-274`) but not the move.

I tried a local source reading “## Local rules / The shared duties above also
cover data releases.” The generated page put it first, above the only
level-one heading, with “above” pointing at nothing. Nothing in the generation
or the changelog prompts the author to look.

**Recommendation.** Add a sentence to the Workflow entry asking projects to
reread their introduction as the opening of the page. The scaffold comment
could say the same.

### 7. No route to all issues

The table shown to the owner gave `cargo klarch issues` for issues.
`AGENTS.md` ships `register@<anchor>@issue`, which needs the component first.
Someone who has a symptom and does not yet know the component gets no
project-wide listing from the page. Setup mentions the command, but a
contributor diagnosing a problem has no reason to open setup. The later
account to the owner did not mention the change.

The current form suits someone who knows the component. The full listing is
long here, at 230 lines, which may be why it was dropped.

**Recommendation.** Name the command beside the anchored form.

### 8. Smaller drift

- **Plan describes the old page.** `first-contact.md:291-295` says the
  current page “puts the project's introduction after shared rules” and shows
  no citation. Both changed in this range. Line 354 still proposes trying the
  file example that Q914 replaced. The numbered trial order (from line 54)
  does not say which items are done. A session resuming from the plan would
  have to reconstruct this.
- **README route.** `README.md`, “Explore the project”, links “component” to
  the guide. The component table there was removed, so the link leads to a
  pointer to AGENTS.md.
- **Q907 lesson.** The reply to the owner proposed investing more explanation
  in practices that depart from ordinary ones. The plan keeps the owner's
  observation (lines 316-318), but the authoring lesson is recorded nowhere
  I could find. The owner did not rule on it, so this is a lost lead rather
  than a missed decision.
- **Commits gate.** The plan records the possible exception accurately and
  says no waiver was decided. It omits the owner's broader view that the check
  makes little sense to enforce overall and is often more problematic than
  useful here. That view bears on the standing policy the plan says to revisit.
- **Compatibility prompts.** The owner was told that an unconditional test of
  an earlier release's file had moved under an established commitment. That is
  true of `references/architecture.md`. `methods/implement.md:44` still says to
  check interfaces “including old files, commands”, with no question about
  whether anyone was promised support. `methods/review.md:63` uses opening old
  documents as its sample assignment. Both predate this range and neither
  requires support. They are leads for the owner's concern in Q912.

## What the owner was told, compared with the tree

| Statement | Result |
| --- | --- |
| 25 components, two harness adapters nested, `agent-config` listed separately | Confirmed |
| Four components nested under knowledge in a separate commit | Confirmed, `624cae340` |
| 22 Cargo packages | Count confirmed. I did not compare features and dependencies. |
| Missing descriptions reported with a repair | Confirmed in a scratch project |
| Misleading `klarch -h` sentence corrected, test no longer pins the wording | Confirmed. A search found no other claim that the tool judges whether a reason still holds. `README.md:60` says the opposite. |
| Register lookups work | Confirmed here for goals, principles, assumptions, plans, design and issues, and with no entries in a new project |
| Measurement example runs through introduction, investigation and implementation | Confirmed. Recording uses it too. |
| Compatibility shown with both outcomes | Confirmed. The unsupported case states the facts that justify dropping the reader. |
| Shipped example unchanged pending discussion at `2af100fa3` | Confirmed |
| Test totals, Clippy, 174 historical findings | Not rerun |

## Strongest reasons to think it works

- The introduction gives a cause, a consequence and a purpose in order, which
  answers the owner's objection in Q903.
- The rules on review, reporting, conflicts, paid launches and authority are
  carried over word for word.
- Both limits of checking appear at first use, with a case where a citation
  resolves and the conclusion is still wrong.
- Uncertainty is kept. The effect of the compatibility example is recorded as
  unmeasured, and the explanation from training experience as a hypothesis.
- The execution README contradiction noted in the new component-group issue is
  real: the README says it launches no process, and `src/supervision.rs`
  launches one.

None of this shows that newcomers work better. No fresh reader's behaviour was
observed in this review.

## Deferrals and open questions I did not count as defects

- Redesign of the repository guide, Git precautions, release and changelog
  guidance.
- The dedicated documentation reference (Q894).
- A sentence on review in the rationale (Q907).
- Further component groups and the commits gate policy.
- Historical trees without descriptions pass by design. The reason is in a
  comment in `check/generated.rs`.
- One subject followed through every kind of knowledge, offered for the
  recording method, remains in the plan.

## Scope and gaps

**Examined.** The full discussion file, `first-contact.md`, the opening of the
branch plan, all changed prose and manifests, the generated AGENTS.md and
changed handbook pages, the map and assembly code, the description check, and
the design subjects on introductions, anchors, creation and shared entry. I ran
the taught lookups here and in a scratch project, since removed.

**Not examined.**

- The owner's original annotations. I did not compare the saved diff with the plan.
- The native transcript. I relied on the supplied discussion file.
- Losses from the earlier primer, beyond a partial reading. In particular I
  did not judge whether the relative weight of goals, principles and design
  subjects reaches a newcomer.
- Most of the changes to creation code and tests, and the crate move itself.
- The project's gates, by instruction.
