# Review of the Query migration and the shared exploration verdict

Roles applied are knowledge review and correctness. The material is commit
`f0ffcbc44`, compared with `a46f8d371`. Every line number refers to
`f0ffcbc44` unless another revision is named.

## Assessment

The new division of the Query record works. All seventeen earlier subject
identities survive, the new areas follow questions a reader would bring, and
most behavioural statements match the source. The parent record states the
owner's direction clearly. One Model function judges the whole record, every
exploration starts from that verdict, the verdict can be cached for one
model, and the work is deferred.

Five things should be settled or corrected. The first misinforms someone
about to dispatch workers today. The second and fourth leave the future
implementer without an answer. The third still permits what the owner
withdrew.

| No. | Finding | Nature | Weight |
| --- | --- | --- | --- |
| 1 | The partition subject promises refusals that goals, issues and custom heading registers do not get | False statement about current behaviour, established from source | High |
| 2 | The record disagrees on whether an ordinary broken citation fails the verdict | Unresolved design choice written as settled in one place | High |
| 3 | A Model subject still says other registers can be examined while one is malformed | Contradiction with the confirmed direction, introduced on this branch | Medium |
| 4 | Whether `anchors` falls under the verdict appears only in the plan report | Knowledge at risk, with a real conflict in behaviour | Medium |
| 5 | Two kinds of outside damage have effects the Query record omits or misdescribes | Incomplete account | Medium |
| 6 | The interim advice to check first is missing from the delivered method | Risk | Low to medium |

## 1. Damage inside a selection can still shrink an assignment silently

`crates/knowledge/query/docs/design/selection.md:74` says that the command
refuses if a selected component's register has a missing or repeated
identifier. The gap at line 91 lists "An unreadable source or a broken
register outside the selection". A reader concludes that damage inside the
selection is caught, apart from duplicate principles and missing premises.

That holds for registers with the subject shape. `partition` accepts any
register, and the other branch behaves differently.

- `select` in `crates/knowledge/query/src/partition.rs:158` checks heading
  and file registers for repeated identifiers only.
- It then takes its entries from `records` at line 170. That function starts
  from the entity table (`crates/knowledge/model/src/records.rs`, function
  `records`), so a heading without a slug never appears.
- An unreadable file is kept as a document with empty text
  (`crates/knowledge/model/src/model.rs`, `Document::unreadable`). It defines
  no headings. As a file entry it keeps the identifier from its path.

| Damage inside the selection | What `partition` returns |
| --- | --- |
| A goal heading that lacks its slug | The other goals, with no warning |
| One unreadable file of a goal register split over several files | The goals of the readable files, with no warning |
| An unreadable issue | An entry with an empty body, its identifier standing in for the title |

The checker reports all three. `unslugged_headings` in
`crates/knowledge/model/src/entity.rs:1499` raises the first in phase 3 and
`crates/knowledge/model/src/tree.rs:60` raises the others in phase 2. The
first case is realistic. An existing test plants exactly such a goal and
shows that `show register@goal` marks it `[missing slug]`
(`crates/testing/tests/binary.rs:2902`). The inventory therefore reveals an
entry that a partition of the same register omits.

The consequence is the failure the subject was written to prevent. A
dispatcher reads that the command refuses, sends out the portions, and
nobody examines the missing goal.

The same distinction is missing from lookup. If `docs/goals.md` cannot be
read, `show goal@<id>` finds no definition and reaches
`crates/knowledge/query/src/show.rs:353`. It prints "resolves to nothing" and
exits 1. The function documents exit 1 as the answer for a reference that
names nothing, so a caller can take an existing goal for a deleted one. The
gaps in `lookup.md` cover incomplete reference lists and never mention a
false denial that the entry exists. The table at `lookup.md:54` also has no
row for heading registers. Those print "Incomplete listing. Cannot read" and
still succeed.

The code predates this migration. The narrower wording is new. The base said
that a selection proceeds when "a source is unreadable" without confining
that to sources outside the selection
(`crates/knowledge/query/docs/design/general/selecting-material-for-investigation.md`
at `a46f8d371`).

**Suggested correction.** Limit the claim at line 74 to subject registers.
Say in the gap what happens to heading and file registers inside the
selection. Add the three cases above and the goal lookup to the trials in
`issue@knowledge@validate-record-for-exploration`. The code can wait for the
common verdict.

**Confidence.** I traced this through the source and did not run it, since a
damaged project would have required Git writes excluded by the assignment. A
test using `select_over` with an unslugged level-three heading would settle
the first case.

## 2. Does an ordinary broken citation make the record unfit?

The accounts give different answers.

| Place | What it requires |
| --- | --- |
| `crates/knowledge/docs/design/project-knowledge/reading-explanations.md:77` and `:127` | The "declared relationships" resolve to permitted targets |
| `crates/knowledge/docs/design/project-knowledge/connections.md:209` | A citation directs attention. A semantic relationship is a separate thing, illustrated by reliance |
| `issue@knowledge@validate-record-for-exploration` | Names only a missing reliance target |
| `crates/knowledge/query/docs/design/lookup.md:202` | The verdict "would also require every existing citation to resolve" |

The last statement cites the parent subject, which does not say it. The
branch's own recovery of the discussion noticed the question. It reports that
the owner's words cover a reliance and that ordinary citations deserve
"an explicit answer in the revised account"
(`docs/plans/engineering-knowledge/material/migration/transcript.md:89`). I
found no such answer in the maintained record or in the migration report.

The choice changes what contributors experience. Suppose a Rust comment cites
a renamed subject. Under the wide reading, every `show`, `issues`, `id` and
partition in the project refuses until it is repaired. Under the narrow
reading they answer, and the checker reports the comment. The inconvenience
for `id` described at `lookup.md:199` to `:205` exists only under the wide
reading, unless the unfinished citation is itself a reliance.

There are arguments on both sides. The confirmed direction covers all
relational preconditions, and the owner expects a passing record at each
commit, which favours the wide reading. An unresolved citation in prose does
not hide a definition or remove a row from another entry's list, which
favours the narrow one. The wide reading would also bring path references and
their ignore rules into the verdict.

**What would settle it.** Ask the owner whether relational validity includes
citations in prose and in code comments, and path references. State the
answer in the parent subject. Until then, word the `id` passage as depending
on that choice.

## 3. A Model subject still allows exploring the healthy parts

`crates/knowledge/model/docs/design/registers/subjects.md:88` says that a
malformed register still supplies locations for repair "and other registers
can be examined meanwhile". This is unmarked and stands as the current
design.

The owner withdrew the permission to explore independently sound registers.
`docs/plans/engineering-knowledge/recording.md`, under "Should exploration
require a sound record?", says to replace it. The parent subject now rejects
"allowing exploration through local failures".

The base was more careful. It said the model "can still examine other
registers for diagnostic purposes" (`crates/knowledge/model/docs/design/registers.md:36`
at `a46f8d371`). The rewrite dropped the last three words, and with them the
condition that made the sentence compatible. The citation of the parent a few
lines later helps, but it follows a sentence that already gave permission.

Two smaller statements lean the same way.

- `crates/knowledge/model/src/foundations.rs:82` tells callers that readers
  "can still inspect individual registers". Someone implementing the verdict
  will read this comment.
- `crates/cli/README.md:247` asks for repair of an invalid hierarchy and adds
  that a missing citation target "can still be investigated by reading the
  explanation that cites it". It is unclear whether that means opening the
  file or using `show`.

**Suggested correction.** Restore the diagnostic purpose in the subject and
give the source comment the same limit.

## 4. `anchors` has no recorded place in the new boundary

The verdict governs any exploration, and nobody has written down whether
`anchors` is one. The conflict is concrete.

- `lookup.md:235` promises that `anchors` prints `missing` and exits 1 when a
  required home is absent. The code does so at
  `crates/knowledge/query/src/anchors.rs:94`.
- An absent required home is a phase 2 finding
  (`crates/knowledge/model/src/tree/finding.rs:17`). A command that starts
  from the verdict would refuse with 2 and could never print `missing`.
- `crates/knowledge/docs/design/project-knowledge/finding-an-explanation.md:22`
  values component orientation because it stays available "even during repair
  of the record". The module behind the map, `project_map.rs`, opens with the
  same purpose.

So there is a good reason to exempt orientation, and an unconditional rule
that would remove it. The migration report raises the question under "Query
and the new validation boundary". The issue does not, and neither does the
`anchors` subject. When the plan retires, the implementer will find only the
unconditional principle.

The report also says that the author treated `id` as exploration. The Query
study had put that to the owner as an open question
(`docs/plans/engineering-knowledge/material/migration/queries.md:156`). The
confirmed wording, any exploration, supports the author's choice. The durable
gap gives the cost fairly and never says that the inclusion was weighed.

**Suggested correction.** Name the commands in the issue, including `id`,
`issues`, `tripwires`, the principle and assumption collections, and
`anchors`. Record the question about orientation there. `changelog` reads
Cargo's graph and needs no exemption, as `docs/design/README.md` of Query
already makes clear.

## 5. Two effects of damage elsewhere are described incompletely

### Competing declarations disturb unrelated lookups

`lookup.md:154` attributes the loss of declared uses to a design or grounding
register that cannot be organised. Duplicate declarations have the same
effect. `Foundations::read` fails if any principle or assumption in the
project has more than one definition
(`crates/knowledge/model/src/foundations.rs:163`).

Take one principle declared in two components. Every lookup of a design or
grounding subject then says that declared uses cannot be distinguished. The
lookup of any other principle fails, and so does `show principles`. Partitions
and tag selections of the same tree answer without a word. That contrast is
the best available demonstration of why one verdict is needed, and it appears
nowhere. The issue describes only the two silent operations.

### An unavailable premise may exist

`selection.md:91` says that a partition gives no sign of a broken register
outside the selection. With `--bodies` there can be one. When the register
holding a premise is broken, `limits` returns `Unavailable`
(`crates/knowledge/query/src/premises.rs:126`). `Entities::declaration` does
the same for a competing definition
(`crates/knowledge/model/src/entity.rs:1210`).

The base stated the first case, saying that a premise from a broken register
appears as unavailable. The new text speaks only of a premise that cannot be
found or has no target (`selection.md:94`, `:155` and `:207`, and
`lookup.md:162`). Someone may then replace a correct citation when the target
register needed the repair. The printed message is better than the record,
since it asks the reader to check both the citation and the target register.

**Suggested correction.** Give both causes in
`design@query@limits-of-direct-premises`, and add the duplicate declaration
to the list in `design@query@reverse-lookup`.

## 6. The interim protection may not reach the person who needs it

Each gap ends by asking the reader to run `klarch check` first. The CLI README
repeats this for `show`, `issues` and `tripwires` at line 127. Neither the
partition example at line 246 nor the dispatch instructions at line 546
repeat it, although `selection.md:98` says to check before dispatching.

The delivered investigation method teaches the reverse lookup at
`crates/knowledge/methodology/src/handbook/bundle/investigate.md:231`. When a
use is missing, it suggests looking at the revision and the scan boundaries.
It does not mention that an unreadable file can cause the omission today. The
passage on previewing a managed search at line 575 has no such advice either.
An adopting project receives the method and may never open our Query design.

This is a risk and not an observed failure. The owner expects broken states
to be short, which limits the exposure. A sentence in the two CLI passages
seems proportionate. A change to the method deserves the author's judgement,
because the advice becomes unnecessary once the verdict exists.

## Smaller points

- **Refusals of `show` are under-documented.** The `# Errors` section at
  `crates/knowledge/query/src/show.rs:49` omits the refusal of a subject or
  register whose own structure is broken, and the failure of a principle
  lookup described above. Both return `Err`, hence exit 2. This predates the
  migration.
- **A wide listing succeeds while incomplete.** `show 'register@*@design'`
  marks a damaged component as incomplete and exits 0. The table at
  `lookup.md:57` gives the marking without the exit code, so a script author
  would not learn that success covers this case.
- **Caller error and failed verdict will share an exit code.** The issue asks
  for a trial that distinguishes them. Under `design@cli@exit-code-ladder`
  both exit 2, as they do for `id` now. Say in the issue that the message
  must carry the distinction, or that the ladder should be reconsidered.
- **A plan pointer lags behind.** `docs/plans/engineering-knowledge/implementation-gaps.md:125`
  names `design@query@register-partitions` as a maintained account of
  premise delivery. That explanation now lives in
  `design@query@limits-of-direct-premises`.
- **The issue has a formatting slip.** Line 63 of
  `crates/knowledge/docs/open-issues/validate-record-for-exploration.md`
  begins with a stray space inside a run-on paragraph. A later commit
  repaired this while I was reading.
- **Search by text has the same hole as search by kind.** `klarch issues`
  matches words against the title. An unreadable issue has only its
  identifier, so a word from its real title omits it silently. The table at
  `lookup.md:59` mentions the kind alone.

## What withstood the challenge

| Challenge | Result |
| --- | --- |
| Did a replaced area strand a reader? | No maintained file cites the removed `general` areas. The remaining mentions are paths in archived reports. |
| Did a declaration of reliance disappear from Query? | None was lost. Three were added, and each supports the argument beside it. |
| Does the principle still carry its limitation when opened alone? | Yes. `show` on the principle, and on a subject relying on it, both bring the gap. |
| Is `Model` free to cache a verdict? | The parent asks for all inputs first, including configuration, and for a new verdict per tree. That matches the source, where the tree observations are gathered separately from the documents. |
| Does stricter reading force Query to depend on Check? | No. `foundation` already lives in Model, and the dependency test covers Query and Model. |
| Do three callers configure the manifest? | Yes, in `crates/cli/src/cli/mod.rs:518`, `dispatch.rs:81` and `workflow/server.rs:143`. |
| Does phase 3 catch duplicate principles and miss a lost target? | Yes, as the issue says. |
| Are output failures kept apart from query failures? | Yes. Captured output is written once, a write failure exits 2, and an ordinary refusal keeps its own message. |
| Does `changelog` avoid local records and the network? | Its dispatch bypasses the capture, and it passes both Cargo flags. The qualification about Cargo's cache matches the grounding. |
| Is the audit function unused? | Only its tests call it. Partitioning design does follow the same component order. |

The correction about the checker's dependencies is worth keeping. The base
said that the CLI depends on neither the gates library nor the mutation
library. It does depend on the latter, and `upgrades.md` now relies on the
gates library alone.

## Knowledge at risk

Three points would be lost if the plan and its material were retired today.

1. The open question about ordinary citations, in `transcript.md:89`.
2. The question about orientation under the verdict, in the migration report.
3. The table of what each command did with each kind of damage, under "The
   real case" in `implementation-gaps.md`. It is the closest thing to an
   acceptance test for the common verdict. The issue would be a better home,
   extended with the cases from findings 1 and 5.

One further consequence deserves a line in the issue. `ReverseIndex::build`
is public and accepts any model and entity table. A second display could use
it without ever asking for the verdict. The same concern about a forgotten
step is recorded for extension configuration, in
`design@query@a-function-takes-a-configured-manifest`, and not for validity.

## How this was examined

I read all of the Query source except the later tests of the changelog
command. I also read the Query record in both revisions, the parent subjects
on validity, connections and discovery, and the affected parts of Model,
Check, the CLI and the delivered investigation method. I formed the first
version of findings 1, 3 and 5 from the source before opening the Query
study. The study had already noticed that `id` needed a decision, and the
transcript report supplied the evidence for finding 2.

I used an existing release build for a few read-only queries and built
nothing. The queries confirmed the delivery of premises and the list of
marked gaps. `klarch check` also passed, but the checkout had moved to a
later commit by then, so that result does not vouch for `f0ffcbc44`. I
rechecked the cited lines against the launch revision.

I did not reproduce any damaged record, for the reason given under finding 1.
I did not read the original owner discussion. Statements about it rest on the
plan's accounts and on the assignment.
