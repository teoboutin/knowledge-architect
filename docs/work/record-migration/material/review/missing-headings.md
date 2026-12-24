# Review of cdce4deea: a missing internal heading no longer stops everything

Read against its parent 4a2278cbe. I started without the conversation behind the work. My harness copied in some
of the owner's messages (Q1484 to Q1495), including the Q1491 ruling this change carries out.

**Conclusion.** The agreed behaviour holds in every command I tried. I found nothing that should block.
Findings 1 and 2 are worth fixing before the merge. The others are small.

## Findings

### 1. No test protects the finding for grounding and custom registers (demonstrated, a test regression)
`internal_headings` in crates/knowledge/check/src/check/registers.rs:122 reports in every subject register and lets
`legacy-records` quiet design alone. Every new or changed end-to-end test uses a design subject. I made two edits
in the slot and ran all tests of `check`, `model` and `testing` after each. All passed (exit 0).

- Report nothing outside design (`register.name != "design" || legacy`).
- Let the window quiet every register (`if legacy`).

The base covered this. `the_window_defers_only_design_landmarks_and_preserves_their_locations`
(model/src/subjects/tests.rs) crossed design, grounding and a custom register with the window on and off, and
required the refusal. The rule has moved to `check` and that part of the test did not follow. Its name now describes
something it no longer tests, since the model result is the same with the window on or off.
Consequence: someone could drop the finding for grounding or custom registers and see all gates pass.
A test in `check` with the same three registers and two settings would settle it.

### 2. "A project can also work without the setting from the start" is false for a usual 0.12 project (demonstrated)
crates/knowledge/check/docs/design/registers/conversion.md:30-32. In a trial project with the setting off, I added a
`docs/rejected.md` with one old entry and a broken citation elsewhere. `check` stopped in phase 3 on the old entry,
did not report the broken citation, and `generate` refused with exit 2. With the setting on, the same tree reached
phase 4 and reported the citation. A tripwires.md does the same. Our own tree at v0.12.0 had both kinds of file.
The sentence is true when missing headings are all that remains, as in our record. A project on 0.12 reading it
could turn the setting off first and meet the very blocking this commit removes. State the condition: old
rejected and tripwire entries have to be moved first. The same condition belongs in the changelog advice that
docs/plans/record-migration/README.md still has to write.

### 3. `check` prints the `registers` findings in two separately sorted groups (demonstrated, low)
check/src/check/mod.rs:250 calls `family(...)` a second time for the same family.
`design@check@findings-ordered-where-collected` asks for path order within a family. With a malformed issue and bare
subjects, `check` printed docs/open-issues/zed-bug-x.md before docs/design/alpha.md. `commits` sorts by family and printed
the same findings in path order. Merging the two lists before the one `family` call repairs it.

### 4. The record lost why grounding and custom registers get no allowance (low)
model/docs/design/registers/subjects.md:88-90. The base gave the reasons. Older grounding had no identified subjects, so
converting it already needs an editorial decision, and a custom register starts with the convention. The new text
only says they "get no such allowance". I found the reasons nowhere else in the design (searched by wording). Someone
asked to extend the window to grounding would have to work them out again. One sentence would keep them.

### 5. Descriptions that now leave something out (low)
- The title "A missing internal heading fails the check and hides nothing" (subjects.md:71) is untrue for design under
  `legacy-records`, where `check` passes. The last paragraph says so. The title is what an outline shows.
- check/README.md, on what `registers` judges ("the shape of what each anchor carries: a file register's optional
  introduction, ..."), does not mention internal headings.
- The comment in registers.rs beside `Shape::Subject | Shape::Section => {}` says subject structure is checked when
  collecting definition sites. The heading check now sits a few lines below it.
- check/docs/open-issues/visibility-of-deferred-checks.md says the strict run "stopped before later checks" and so the
  count of other repairs is unknown. True of that old run. A strict run today answers it: 294 findings, all missing headings.

## The questions

**1. Behaviour.** Holds. I built a trial project with a bare subject in design, grounding and a custom register, plus a
principle, a reliance on the bare finding, an issue and a broken citation.

| Command | Setting off |
| --- | --- |
| `check`, `check --staged` | exit 1, three missing headings and the broken citation in one run |
| `commits` | the commit fails on its tree, and its message is now judged too (a broken citation in it was reported) |
| `show` on each subject, an area, register inventories, `--tag`, `principles` | complete text, premises and uses |
| `partition` on the three registers | complete |
| `generate`, `generate --staged`, `id`, `issues`, `anchors`, `setup` | work |
| `check --fix` | runs to the end, exit 1 on the same findings |
| `migration` | refuses because the setting is off, as before |

With the setting on, `check` drops the design finding and keeps the other two. `migration` lists the design subject. It no longer
mentions the grounding one, which is acceptable: `check` reports it with the setting on, and the first lines of the
inventory send the reader there. On this repository with the setting removed: 294 findings and nothing else, `show` opens
root subjects, `show principles` and `generate` succeed.
I read the callers of `headings`. All iterate, filter or search. None takes a first element.

**2. Does something now get through that should stop?** I found nothing. The reader still records the identity, text and boundaries.
A duplicate subject beside a bare one still stops in phase 3, and `show` and `generate` refuse. A mistyped `###Heading` is
in the text and the missing heading is still reported. Declarations that open no section are still structural problems.
The principle asks for sound sources, identities and relations, and an absent outline damages none of them.

**3. Tests.** Removing the finding fails `a_subject_without_an_internal_heading_hides_nothing_else` and a test in
checks_over_mocks. Making it block again fails tests in all three crates, the new end-to-end test among them. For design the
tests are stronger than before, since they go through the real commands. See finding 1 for the rest. The change in
`record_compatibility_belongs_to_the_selected_tree` is right: a stray slug stops in phase 3, before headings are judged.

**4. Architecture.** The split is clear. The model observes and `check` decides whether it is a fault, which suits a rule
about readability. Renaming to `missing_headings` and filling it for every register is reasonable. The type is absent
from v0.12.0, so no released caller breaks. "Built once" is true of `references` and the heading check only.
`generated::collections` still builds its own table in that phase, and `foundation` builds one that `check` drops. Both
predate this commit and cost only time.

**5. Record and changelog.** The issue on retiring the mode and the plan are true. Their account agrees with my run on this
repository. The handbook asks for an internal heading and says nothing of blocking, so it stays right.
No new changelog entry is needed. v0.12.0 has no internal heading rule, so projects never met the blocking version, and
`design@knowledge-architect@changelog-entries` asks for net effect. The existing entries stay true. The migration advice still
to be written should say that missing headings do not block and that old rejected and tripwire entries do.

## Not checked
- An extension checker in a separate project. I read that extensions are prepared after the first three phases, so they now
  run on such trees, and tried none.
- A rewrite with `history` over commits holding bare subjects, `partition` for workers from another harness, `audit`, Windows.
- The full gates, which you reported as passing. I ran the tests of `check`, `model` and `testing` only.
- The figures 598 and 265, kept from the base, and the owner's quotations in the plan beyond the messages I received.

The slot is restored and clean, and no process of mine is running. `demo/`, `A.log` and `B.log` beside this file are my trial.
