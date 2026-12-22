# Knowledge review of the final record changes

Range examined is c20336a48 to 97ed55565 on knowledge-migration. Line
numbers refer to the tree at 97ed55565.

## Judgement

The record is sound enough to integrate. I found no false account of
current behaviour in the changed validity, transcript or verification
subjects, and no earlier commitment lost without a trace.

Finding 1 deserves a short addition before integration. An agreed
requirement will stop regeneration in a situation this project has
already met, and nobody opening the implementation issue would learn that.
Finding 2 names a boundary that an implementer would otherwise have to
guess. Finding 3 concerns the handoff. The remaining points are small.

## 1. Requiring the full verdict for generated collections makes a known recovery problem worse

**Kind.** A consequence missing from an agreed design. The current code
behaves as documented. The future failures below are inferred from
source and have not been reproduced.

**What changed.** The new gap in
`crates/knowledge/check/docs/design/run-phases.md:55-61` requires the
exploration verdict before deriving a collection of principles or
assumptions. The verdict includes every checked citation and path
(`crates/knowledge/docs/design/project-knowledge/reading-explanations.md:87-91`).
Today generation needs only the first three phases. The gate is
`complete_working_tree` in
`crates/knowledge/model/src/phases.rs:320`, called through
`crates/knowledge/check/src/commands/mod.rs`. The account of today's
behaviour is therefore right.

**Case A, a rebase.** Main renames a subject. A branch commit still
cites the old name. An assembled changelog or a collection conflicts
at that commit.

- The guide tells the contributor to run `generate` at the stop
  (`.knowledge-architect/guide.md:276-279`). The history commands call the
  same generator for each replayed commit (`generated_files_of_commit`
  in `crates/knowledge/check/src/commands/history/tree.rs:913`).
- A stale citation belongs to the last phase, so both can proceed today.
  Under the stricter rule the collections would have to be withheld.
- One function returns collections, assembled changelog and handbook
  together, and a refusal by the collections returns no list at all
  (`generated_list`, same file, line 1012).
  `design@check@one-list-of-generated-files` explains why there is one list.
  Unless that changes, a stale citation would also stop regeneration of
  the changelog, which draws nothing from citations.
- This has a precedent.
  `issue@check@a-generated-index-at-a-rebase-stop-cannot-always-be-regenerated`
  records a rebase where main had renamed cited entries and generation
  refused. The contributor resolved the file by hand and chose a wrong
  count in eight commits. That refusal came from phase 3, and the issue
  leaves its exact findings unestablished.

**Case B, a missing output.** The root README links to
`docs/principles.md` and `docs/assumptions.md` (`README.md:99-100`).
The checker judges such a link by whether the target exists
(`crates/knowledge/check/src/check/references/paths.rs:156-161`).
If a collection is absent, that link is broken. If links count towards
the verdict, `generate` would need the file to exist before creating
it. The experiment in the validation issue recreated a removed
collection, but describes no link to it. A `path@` citation to a
collection has the same shape. I found none in the maintained record.

**Consequence.** Someone could implement the gap exactly as written and
block ordinary recovery. The owner agreed at Q1384–1385 that repairs
should have preconditions suited to the repair, and that generation
should follow what is consumed and produced. Both cases sit on that
boundary. The exchange raised neither.

**What already helps.** `run-phases.md:63-65` asks for each output to be
assessed separately. The validation issue asks the implementer to trace
inputs to other generated files. Subjects that declare reliance on the
writer rule now display the new gap. I confirmed this for
`design@check@fixes-after-a-full-check`.

**Suggested response.** Add both cases to
`issue@knowledge@validate-record-for-exploration`. Cite the rebase issue
and `design@check@check-publishes-the-generated-files-of-a-commit`
there. Leave the remedy open. Judging references to an output as though
it had been written is one lead for case B. No software change is needed
on this branch.

## 2. The verdict does not say which existing reference findings it includes

**Kind.** An unresolved boundary presented as nearly settled. Its effect
falls on the later implementation.

The principle says to include “every recognised checked citation” and to
check path references “according to what their form asserts”. The handoff
says “ordinary checked citations, paths and declared relations”
(`docs/plans/engineering-knowledge/migration-report.md:5-6`). The
checker's reference family contains cases that fit neither side clearly.

| Case | Why a reader could go either way |
| --- | --- |
| A planned path whose file now exists | The form asserts absence, so the principle appears to refuse. Creating the planned file would then stop every lookup until the plan is edited. `design@model@planned-path-form` treats this finding as a useful prompt to revisit the plan. |
| A full citation missing its backticks | It is not recognised as a citation, so it seems to fall outside. Yet the trial at `docs/plans/engineering-knowledge/recording.md:614-618` shows the same “referenced by nothing” answer as an unreadable file. The checker reports the likely mistake. |
| A relative Markdown link to a missing file | It appears among the drafting trials for validity. Neither the principle nor the issue says whether a link is a path reference. The answer decides case B above. |
| A path that resolves but uses a refused form, such as naming a file through a distant anchor | The destination is known. The complaint could be project policy or a relation to a target that is not permitted. |

The first case matters most. The design explains that exploration is
most useful before editing. It does not mention that starting the
planned work can itself disable exploration.

The issue does say “Review which checks belong in the common verdict”,
so an attentive implementer has permission to decide. They have no sign
that these cases produce different answers. Adding them as contrasting
trials would be enough. Whether a planned file should stop exploration
is worth a question to the owner, since the exchange described the
finding without this consequence.

## 3. The integration handoff has two gaps

### The preservation instruction predates the second archive

`docs/plans/engineering-knowledge/README.md:47-52` says all 42 commit
checks passed at the end of the earlier work, then asks to preserve
“the two subsequent archive commits”. At the time, that meant the first
archive and its removal. The range now contains two archive additions
and two removals, with five record commits between the pairs. It totals
51 commits above the local `origin/main`.

Someone regrouping commits could keep the first pair and fold the
second, whose net effect on history files is nothing. The command later
in the same page for recovering the Q1375–1394 exchange would then fail.
Name both archive subjects in the instruction and say that each addition
must remain a separate commit from its removal.

The check statement is honest about its revision and asks for the
resulting range to be verified. As committed, it
leaves the nine later commits without a reported result. The migration report's own
verification section names an earlier revision for the gates
(`migration-report.md`, “Verification”). Point one statement at the other
to avoid two apparent final results.

**Update.** While I was finishing, an uncommitted edit to the plan's
README appeared in the checkout. It reports that the gates and all 51
commits passed at 97ed55565, asks to preserve both pairs of archive
commits and asks for both retrieval commands to be tried on main. That
wording resolves this point once committed. I did not verify the reported
gate result. The older revision in the migration report's verification
section remains.

### Transcript review of the last discussion is not accounted for

Q1375–1394 settled design choices. The Review method requires an
independent transcript review as such a discussion concludes. The
migration report lists one transcript reading, which ended before this
exchange (`migration-report.md:102`). Nothing committed says whether the
later one is pending or done. The review may be under way elsewhere.
I could not establish that from the tree. State its status before
integration.

## 4. Smaller points

- **Evidence lost its revision.** The reasoning about recorded mutation
  recipes was moved to `design@methodology@reasoning-behind-tests`. Its
  account of two recipes rewritten when an encoding check moved no
  longer says where that happened. The previous wording referred back
  to the change at fecf832ea, which now appears only in
  `design@methodology@testing-sensitivity`. I checked that commit and it
  supports the observation. Add the revision beside it.
- **A plan pointer leads to one third of the old subject.**
  `docs/plans/engineering-knowledge/implementation.md:127` introduces
  “Which mistakes would we notice?” and the discussion of compulsory
  mutation, then cites test sensitivity alone. The history of that
  requirement now lives in `design@methodology@choosing-verification`.
  Add that citation. The other uses I followed lead to the right subject.
- **Some gap passages still describe the narrower problem.** The
  principle's own limitation (`reading-explanations.md:104-112`) lists
  lookups, partitions and tag selections. It omits `id`, `anchors` and
  generation. `docs/design/components.md:43-51` and
  `crates/knowledge/model/docs/design/the-crate.md:62-73` mention missing
  reliance targets but no ordinary citation or path. Their statements are
  true. A maintainer closing one from its local text could stop too soon.
  The issue carries the full scope, which limits the risk.
- **A rejected alternative survives only in the archive.** The discussion
  considered a form for citing knowledge that will exist later, similar
  to a planned path. It was set aside because prose already names a
  proposal and the form would add syntax and upkeep. The maintained
  design gives the chosen rule without this comparison. The question is
  likely to return the first time someone writes a forward citation.
  One or two sentences beside `reading-explanations.md:189-195` would
  spare the search.

## What withstood examination

- **Current behaviour and pending work.** Source confirms each new gap.
  `id` stops only on the first three phases (`crates/knowledge/query/src/id.rs:34`).
  `anchors` builds the model and applies no verdict
  (`crates/knowledge/query/src/anchors.rs:23`). Generation proceeds past
  a last-phase finding. The tag inventory lists the three new or revised
  gaps. A user is told to run the checker meanwhile.
- **Refusing `anchors` on a broken record.** I looked for a lost
  diagnostic. A missing required document is reported at its expected
  path (`crates/knowledge/model/src/tree.rs:142-153`). The project map in
  AGENTS.md remains readable.
- **The transcript rationale.** It now separates evidence of what the
  owner was told from evidence of what someone discovered. This agrees
  with the delivered Review method and transcript role. The priority of
  the owner's understanding and the unresolved question about short
  exchanges both remain.
- **The three verification subjects.** Each can be used on its own. A
  tool designer finds the effect of cheap experiments. A test author
  finds ways a passing test can mislead. Someone editing a test comment
  finds what to keep. The earlier incidents survive the split. The
  explanation of cheap automation is presented as a suggestion from
  experience, with its missing measurement acknowledged.
- **Comment cleanup.** The earlier advice to extract reasons as tests
  change became one option among others. This matches the owner's request
  to leave extent and timing open.
- **Delivered instructions.** The edit to the Implementation source
  changes only maintainer citations. The published handbook and
  AGENTS.md do not change in this range.
- **Counts and links.** The five design homes contain 32, 83, 79, 18
  and 75 subjects, as reported. Both archive subjects currently identify
  one commit each. The checker already built in this checkout reports no
  findings on the clean tree.

## Coverage and limits

I read the changed passages in their final surroundings, followed
incoming citations to the affected subjects and compared both revisions.
I inspected the relevant Model, Check and Query source and some tests.

I did consult the short second archive to test whether the record
represents the last exchange. The conclusions of Q1375–1394 match it.
That targeted comparison does not replace the transcript review above.
I did not read the long first archive or review the full branch history.

I ran no build, gate, commit check or mutation. I created no trial
project, so the cases in finding 1 still need reproduction when the
stricter rule is implemented. I did not recount the subjects described
as unchanged by the migration.
