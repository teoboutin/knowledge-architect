# Knowledge and instruction review of implementation gaps

Reviewed range `5c7f31082..c6fd598d4`, judged against
`docs/plans/engineering-knowledge/implementation-gaps.md`. Line numbers
refer to `c6fd598d4`. No tracked file or Git state in the reviewed checkout
was changed.

## Judgement

The model, the selection and the teaching fit the agreed design. Most marked
gaps match what the software does. Four points deserve correction before
integration. An untouched design passage still teaches the retired rule.
One mark misdescribes present behaviour. The advice on retiring a mark can
delete declared premises. The history offered as a reason for the old rule
does not match its source. The remaining points are smaller.

## Findings to correct

### 1. A design subject still teaches the rule this change retires

**Demonstrated contradiction.**
`crates/knowledge/methodology/docs/design/project-knowledge/discovering-valuable-knowledge.md:176`
says “Keep intended future behaviour in the plan until the tree supports the
claim.” The file is unchanged in the range. It contradicts
`design@knowledge@design-ahead-of-implementation`
(`crates/knowledge/docs/design/project-knowledge/kinds-of-account.md:58`)
and the new essential responsibility in the recording method
(`.knowledge-architect/handbook/methods/record.md:17`).

The passage belongs to `design@methodology@grounds-for-a-choice`. Source
comments in the Record, Design and Implement methods cite that subject as
their reasoning, so a later maintainer of those methods is likely to open it.
That person would find support for restoring the old instruction. The plan
asks for affected durable explanations to be updated.

The next sentence, about investigating a conflict between an account and the
implementation, still holds. A repair can keep it and point to the new subject.

### 2. The register inventory mark describes behaviour that design registers lack

**Demonstrated by trial.**
`crates/knowledge/query/docs/design/general/what-the-commands-answer.md:103`
says that the inventory “answers over a broken record and marks the entries
it cannot name.”

I removed one subject identifier from the Gates design in a disposable copy.

| Command | Result |
| --- | --- |
| `show register@gates@design` | Prints the register line and a repair message, lists no entry and exits 2 |
| `show 'register@*@design'` | Exits 0 and labels Gates as an incomplete listing |
| `show register@query@design` | Exits 0 without mentioning the damage in Gates |

The statement does hold for an issue register. With one unreadable issue,
`show register@history@issue` exits 0 and prints `[missing title]` for it.
A grounding register with a missing subject identifier refuses with exit 2,
as the design register does.

The earlier text said the inventory “offers some of this help”. The rewrite
turned a qualified statement into a general one. Someone repairing a design
register would expect a list of entries and receive a refusal. Someone
planning the validation work would misjudge what remains to change. Say which
registers still answer and which already refuse.

### 3. Following the advice on completed work can delete declared premises

**Demonstrated by trial. The consequence for a future editor is a risk.**
The table in `.knowledge-architect/handbook/methods/record.md:325` (source
`crates/knowledge/methodology/src/handbook/bundle/record.md:336`) tells the
author to describe the behaviour as it is and “remove the marked section”.
Two of the six live marks contain `relies-on` declarations that speak for
the whole subject.

| Marked section | Declarations inside it |
| --- | --- |
| `what-the-commands-answer.md:199`, the audit inventory | Lines 208 and 209, on refusing an incomplete model and on what a tripwire guards |
| `selecting-material-for-investigation.md:34`, partitions | Line 36, on `principle@validate-before-exploration` |

Both files are in `crates/knowledge/query/docs/design/general/`. The two
audit declarations predate the mark and do not concern the missing behaviour.
Adding a heading above the last paragraph placed them inside the section.

I removed both sections in the copy and regenerated. All three declarations
disappeared, the partition subject left the principle's list of declared
applications and `check` still passed. The partition reliance matters most
once the behaviour meets the principle, which is when the advice would
remove it.

Move subject-wide declarations out of marked sections. The method could also
tell the author to keep any premise or reasoning that outlives the gap.

### 4. The reason given for the old rule reverses its history

**Supported by the sources named below.**
`kinds-of-account.md:81` says “We used to keep such a design in a plan until
its implementation. Three branches had recorded unbuilt behaviour as though
it existed, and review caught each one.” A reader will take the three cases
as the experience that led to the rule, all from this project.

`docs/plans/engineering-knowledge/material/recording/recovery/design-before-implementation.md`
gives another account. The rule dates from 1 October 2026 (`46fdebd8d`). Its
recorded reasons were that an early account presents a hypothesis as fact,
that it makes missing code look defective and that telling the two apart needs
a marker on every entry. The three cases came afterwards. Two were slices in
Ventus, a different project, known here through a retrospective analysis
(`1c59b37d8^:docs/retrospective-reports/2026-12-01-ventus-protocol-slice-1-klarch-workflow.md`,
section “harvest-row-schedules-unbuilt-design”). The third was the history
commands work here, repaired in `61631efe7` on 6 December.

The analysis attributes the Ventus errors to plans that scheduled entries
in advance. The recovery report warns that they say little about deliberate,
visible marking. It also found no case where someone built against an agreed
but unrecorded design and calls that benefit conjecture. The subject says
nothing of either limit.

The decision still stands without this history. Give the original reasons,
present the cases as later examples with their origin and say that the
benefit of earlier recording is an expectation. The next person to reconsider
the rule needs to know which arguments were tested.

## Smaller points

### The plan's trial table is too broad

`docs/plans/engineering-knowledge/implementation-gaps.md:152` says `show`
answers when another component has a broken design register. In that trial
`show principle@validate-before-exploration` and `show principles` both exit 2.
A subject lookup answers with a notice. The maintained account in
`design@query@reverse-lookup` makes this distinction correctly, so only
the plan needs the qualification.

### The principle leaves out part of the relational gap

The mark in
`crates/knowledge/docs/design/project-knowledge/reading-explanations.md:87`
says lookups, partitions and selections by tag can answer over an unreadable
source, then says that “others” accept a reliance on a missing subject.
A reader could conclude that the first group detects a missing subject.
It does not refuse one either. With a reliance on a nonexistent subject, `show`,
`partition` and `show --tag` all exit 0. Only the output with bodies names
the premise as unavailable.

### The issue listing falls short with no mark in its component

This gap predates the change. With one unreadable issue,
`klarch issues history --kind opportunity` exits 0 and omits that issue
without notice, because its kind cannot be read. No design subject in Query
marks this. The principle's word “lookups” may be meant to cover it. The
plan's statement that the marks cover the five query subjects falling short
could be read as complete. Adding the case to
`issue@knowledge@validate-record-for-exploration` would preserve it.

### The title advice and its example disagree

`record.md` says to name the missing behaviour in the title. Its example,
“Batch import still uses a default”, names what still happens, as do the
live marks. Those titles work well in the outline. The advice could ask for
a title that lets a reader recognise the limitation.

### The parent plan still has an open heading over a settled choice

`docs/plans/engineering-knowledge/recording.md:696` is titled “Open after
Q1331” and line 710 says to keep the existing guidance until the question is
settled. Later sections settle it. Someone arriving at the heading could follow
the retired guidance. A sentence there pointing to the agreed direction would
be enough. The assignment links to this heading, so renaming it needs care.

## What held up

| Question | What I examined |
| --- | --- |
| Are the other marks real? | An unreadable issue, a broken register elsewhere and a missing premise reproduced the partition, reverse lookup and tag selection gaps. For the audit inventory I read the code, which applies the same structural gate as `id`. That gate accepted the missing premise. |
| Are they gaps or defects? | The principle was recorded on 21 December for operations built under an earlier expectation, so the marks fit the agreed definition. The unreadable source also has a defect issue, `issue@query@unreadable-input-disappears-from-lookup`. The mark does not replace it. |
| Does the qualification travel? | Opening the principle alone shows it. The partition and tag selection subjects, and their shared area, name the principle's gap and the subjects using it. |
| Do generated copies agree? | `check` passes, including the generated files. The six changed method and reference sources match their published pages apart from the existing project addition to Audit. |
| Is the alternative tag gone? | No live instruction offers it. It remains in historical plan material and in tests of its refusal. It never appeared in v0.12.0, so it needs no release migration note. |
| Are unsuitable selections refused clearly? | Goals, grounding registers, paths and single subjects exit 2 with the accepted forms. An unknown area or component exits 1. |
| Could the tag be used silently elsewhere? | A grounding heading carrying it fails the check. |
| Do instructions leave priority and authority alone? | Record, Investigate, Plan and the release guide all say or imply that a mark commits nobody to the work. The reviewer role asks whether the difference was knowingly accepted. |

## Limits of this review

- I relied on the plan and the committed recovery reports for the owner's
  decisions at Q1335 to Q1357. I did not read the original conversation, so
  this is no check of faithfulness to it. An interrupted attempt to consult
  it returned nothing.
- No fresh reader tried the guidance. Statements about what someone would
  conclude are inference.
- I did not run the test suites or the full gates, and I read the Rust code
  only to check documented claims.
- I did not test custom subject registers with the new tag, or duplicate
  identities across components.
- `issue@knowledge@custom-subject-registers` has an “Agreed direction”
  section with no mark in the design. The assignment excludes a general
  migration, so I note it as a candidate for the owner.
