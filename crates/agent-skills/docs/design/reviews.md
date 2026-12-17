# Agent skills design: Reviews

## Reviews

### The standing-state review runs before every merge, and reads every tripwire and every deferred trigger `##standing-state-review-before-every-merge`

The installed review skill sends the standing-state reviewer before every merge to the main branch,
whatever the change. That reviewer is the standing re-entry point of every tripwire home and of
every deferred trigger, and asks of each tripwire whether it fired and whether its horizon passed,
per `design@agent-skills@tripwire-horizon`, as the installed issue-tracking skill states: it runs
for every change, where the search before the work runs only for work that goes through the design
skill, a plan or a retrospective intake, per `design@agent-skills@no-search-before-other-work`.
A re-entry point that depends on whether a change looked related to a tripwire is one that a change
touching the guarded decision indirectly skips: the reviewer reads every entry of every home, not
the subset the diff seems to concern. This serves
`goal@documentation-stays-consistent`.

A deferred issue's trigger answers the question a tripwire's firing clause answers, what will make
someone do this, and the issue-tracking skill holds both to one test. So the reviewer reads every
deferred trigger against the change, as it reads every tripwire, and reports a trigger the change
meets as a finding, whose repair is the work the issue names or the owner's ruling. Without it, a
trigger met by work that does not go through the design skill has no reader at all.

**Relies on:**

- `design@agent-skills@no-search-before-other-work`

### A fresh reviewer reads every plan document against the goals, and the design heads and the rejected alternatives of the Components it touches `##plan-read-against-the-record`

At every moment the installed planning skill sends a plan document's reviewers, it sends the
design-conformance reviewer beside the cold implementer and the code-claims reviewer, which also reads
a branch's diff before its merge, per `design@agent-skills@code-claims-scope`, and the transcript
reviewer alone, before them for a document assembled from a transcript and again after their
repairs, per
`design@agent-skills@transcript-review-last-before-merge`. The design-conformance reviewer reads the document against the goals, which the root's goals home holds, against the
principles, which the root's principles home holds, and against the design homes and the rejected
alternatives of the project's root and of every Component the document touches. It reports a contradiction of a goal always, for the owner; a contradiction of a principle the
document neither argues nor lists as reversed or rewritten, since a principle binds above a head,
per `design@agent-skills@goals-bind`; a contradiction or a
widening of a head that the document's "What is already decided" does not list as reversed or
rewritten; a rejected alternative brought back without a recorded reopening; and an acceptance
criterion whose observable the record rules out. The second rule keeps it from reporting each
widening the document makes on purpose. It also reads the entries the document's record searches
left out of their selections, and labels a finding on one of them "left out by the search", per
`design@agent-skills@verdicts-reach-the-conformance-review`. It runs only commands that read the
project.

`goal@agents-work-without-drift` has what agents build stay within the design
the project has recorded, a design not kept coming back only by a change that reopens it on
purpose. A plan document states what its work will build, so a reading of it against the record
before that work starts is where a departure is caught at the lowest cost. The other reviewers
read the document against itself, against the code, or against the discussion. The design audit
reads design homes, but not goals, and it is run by the session that implements the work, which
may be the document's author, and skipped for a spec worked in the session that converged. Two
acceptance criteria that `design@agent-skills@synthetic-evidence-not-built` rules out each passed a
plan document's three reviews in this repository. The deleted spec
synthetic-evidence-and-plan-reviews holds both, as its instances 1 and 2, and
`git log --diff-filter=D --name-only -- docs/plans/` finds it. The decision's nearest rival, the
decision-record reviewer extended to plan documents, judges the record a diff writes and holds a
plan's items as not decisions yet, so it would carry two questions with two yardsticks. The cold
implementer, the other rival, asks whether the document can be acted on, and a document that
contradicts a goal can. The reviewer depends on a record worded wide enough, and a miss then
belongs where the workflow puts it: every part of the workflow depends on a project keeping its
goals and design records with diligence, and whether a miss is a defect of the published workflow
or of the project's own documentation is the retrospective's to judge. The owner reported that an
owner still watches what the agents do and interrupts them where they act against the owner's
intent. Its cost is one more dispatch at each
of those moments; what it buys is a reader of the record that neither the author nor the
implementing session is, which the two acceptance criteria above show the other reviews lacked.

**Relies on:**

- `design@agent-skills@goals-bind`

### The design-conformance reviewer reads the verdicts of the work's record search and the entries its selection left out beside the record `##verdicts-reach-the-conformance-review`

On the full path, the design-conformance reviewer reads the verdict files of the discussion's record
search, in the directory its brief names, beside the goals, design and rejected homes, per
`design@agent-skills@plan-read-against-the-record`, and reports a verdict the plan document leaves
unanswered. Since the verdict files sit in a scratch space that may be gone by the review, it also
reads a plan document's committed `search/discussion-<n>.txt` files, the searches' generated lines, per
`design@agent-skills@plan-commits-the-generated-lines`, and runs `show` on each entry a line gives a
verdict other than `constrains` and `unrelated`, reporting such a verdict the work answers by a
change that no argument of the document's `deliberation.md` records with that outcome. On the bounded path, the commit message carries the generated
lines of the grounding's search; at the review before the merge, the axis, owed as
`design@agent-skills@conformance-axis-owed-at-a-searched-merge` says, is dispatched on that message
and the branch's diff, runs `show` on each entry a line gives a verdict other than `constrains` and
`unrelated`, reports a verdict the work leaves unanswered, and reads as declared departures the heads
the diff rewrites and those the message names as reversed. It also contests the test's quotations
and migration instructions that the message carries, per `design@agent-skills@bounded-path-in-design`.

At every occasion, it runs `klarch worklist --left-out` on the directory of each search its brief
names, which the session keeps until the review before the merge: the entries of the snapshot's
whole record that the search's selection did not hold, per
`design@query@worklist-writes-and-verifies-the-reports`, a pull-in graded `unrelated` being read and
so not left out. It labels each finding on an entry of that list "left out by the search", so that
what the selection missed lands in the review records, where it is counted, per
`design@agent-skills@search-reads-a-selection`. The list is computed from the snapshot and never committed: the
lines a plan document or a commit message keeps cannot give it, since a pull-in graded `unrelated`
has no line and the planned files are in no lines file, and a committed list would be a second
record of the search beside its generated lines, per
`design@agent-skills@search-record-kept-per-occasion`.

The session acts on each verdict as `design@agent-skills@session-acts-on-the-verdicts` says, after
the verdict's one independent verification, per `design@agent-skills@at-least-one-independent-verification`; this reviewer's
reading is a review of the work, which that minimum admits, and this reviewer already reads the record
against the work, so on the full path the verdict files add reading and no dispatch. The rival, the
verdicts recorded and read by no reviewer, leaves a verdict the session misjudged to surface only
after the work, the rework the search before the work exists to prevent, per
`design@agent-skills@record-searched-before-the-work`.

**Relies on:**

- `design@agent-skills@plan-read-against-the-record`
- `design@agent-skills@plan-commits-the-generated-lines`
- `design@agent-skills@record-searched-before-the-work`
- `design@agent-skills@at-least-one-independent-verification`
- `design@agent-skills@search-reads-a-selection`
- `design@agent-skills@search-record-kept-per-occasion`

### At the review before a merge, the design-conformance axis is owed whenever the commit message carries a grounding search's lines `##conformance-axis-owed-at-a-searched-merge`

A branch whose commit message carries the generated lines of a grounding's record search, on the
bounded path, owes the design-conformance axis at its review before the merge,
whatever the verdicts its lines hold, reading as
`design@agent-skills@verdicts-reach-the-conformance-review` says. The search read a selection, per
`design@agent-skills@search-reads-a-selection`, and left entries that no agent graded, which only
this reviewer reads against the work: on `goal@agents-work-without-drift`, which has what agents
build stay within the recorded design, read as ranking a departure caught before the merge above one
more dispatch whenever a search left entries unread, against the reading that leaves a branch whose
lines hold only `constrains` and `unrelated` with no dispatch. That rival rests on a `constrains`
verdict asking the work only to keep within the sentence it quotes and an `unrelated` one asking
nothing, which holds of what the search graded and says nothing of what it left out. The cost is one
more dispatch at the review before the merge of every branch whose grounding ran a search, outside a
plan document.

**Relies on:**

- `design@agent-skills@verdicts-reach-the-conformance-review`
- `design@agent-skills@search-reads-a-selection`

### Before every merge, the transcript reviewer runs alone and last, and not with the other axes `##transcript-review-last-before-merge`

The installed review skill sends the transcript reviewer before every merge to the main branch last,
after every other axis has run and its repairs are committed, and not also in their batch, over the
whole branch and the transcripts of every session that worked on it. The findings of the other axes
reach the session as messages of its transcript, so only a reviewer reading it after their repairs
can tell whether each was acted on durably, per
`goal@design-is-recorded-with-its-arguments`. A transcript reviewer sent in
their batch as well would read the transcript before the owner answers the items the batch raises,
and an answer of the owner given after its extraction reads to it as missing, as
`skill@knowledge-architect-review@review-axes` says: its findings would report as missing what the
last transcript review then finds answered. Its own repairs land as
`design@agent-skills@transcript-review-repairs-are-additional-commits` says. An additional commit
that adds, removes or reverses a design head is reviewed by the decision-record axis at least, and
the review ends with that review's repairs; any other is reviewed by no axis again, so the review
ends, per `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`.

**On a branch whose work is a plan document assembled from a transcript, the transcript reviewer
also runs first, alone, before the other axes**, its repairs committed before they are dispatched.
The assembly turns a discussion and its grounding, often long, into the document, and a missing
decision, argument or condition there is the defect that the other axes cannot see, since none of
them reads the transcript. Run first, its repairs reach the cold-implementer, code-claims and
design-conformance reviewers, who then judge the restored content; run in their batch, its repairs
would be read by the last transcript review alone. First alone over in the batch: the session ranked
the other axes' reading of the restored content above one more serial wait, of one reviewer's
duration, which no goal ranks; both shapes dispatch two transcript reviews. The first run reads no answer of the owner to
the other axes' items, since none exists yet, so it cannot report one as missing. The last run
still reads whether every finding was acted on. The branch holds only the plan document, per
`design@agent-skills@plan-merges-alone-before-its-work`, so no earlier review of it exists to
hold the first run.

**Relies on:**

- `design@agent-skills@plan-merges-alone-before-its-work`

### The last transcript review's repairs land as additional commits, as many as their kinds need `##transcript-review-repairs-are-additional-commits`

The repairs of the last transcript review before a merge land as additional commits, as many as
their kinds need: a repair that the primer routes to a commit of its own stays one, and nothing asks
the dispatcher to merge them into a single commit. Additional commits win over the repairs landed
as a last commit: they are simpler, prevent any possible conflict, and need no exception and no
condition to check.
A repair that would leave an earlier commit failing is folded, per
`design@agent-skills@review-repair-appended-or-folded`.

### A review repair that adds, removes or reverses a design head is reviewed again by the decision-record axis, and no other repair is `##only-a-head-changing-repair-is-reviewed-again`

The installed review skill sends the decision-record axis at every repair commit that adds, removes
or reverses a design head, whether it answers the transcript reviewer or any other axis. A repair
made before the last transcript review is reviewed before it; a repair of the last transcript review
is reviewed after it, and the review ends with the repairs of that decision-record review. Any other
repair is reviewed by no axis again: a rewording, and an argument, a mention or a reference added
inside an existing head, included. One made before the last transcript review is still read by it,
as every commit of the branch is. Without the record review, a head added, removed or reversed in
answer to a review reaches the main branch with no review of its record, against
`goal@design-is-recorded-with-its-arguments`: the last transcript review judges
fidelity to the owner's rulings and not the record.

The trigger is a whole head, which the diff shows: a heading with a slug that appears or disappears,
or a reversal under `skill@knowledge-architect-decision-recording@reversal-check`. Each round of
repairs then adds at most as many re-reviews as it adds, removes or reverses heads. A trigger on any
repair that "makes a decision" lost: whether a rewording makes one is a judgement, and read wide it
re-reviews repairs that only reword a head. The rival that sends every axis again at every repair
lost on the same cost. A relaxation of an approved head, or a turn of its direction, that this
trigger leaves out still goes to the owner, per
`skill@knowledge-architect-decision-recording@head-shape`, and the last transcript review checks it
against the owner's rulings.

### A reviewer or an auditor that judges a head to hold more than one decision reports the partition step's output whole, each group with its entry verdict `##reviewer-reports-the-partition`

The installed decision-record reviewer, for a head it judges to hold more than one decision, reports
the partition step's output whole: each choice the head holds, its nearest rival and its group, and
each group's entry verdict, the entry test it passes, a comment at its code or the commit message
alone, not only the bundle
it noticed first; the design-record auditor's draft for such a head holds the same, and proposes a
group that earns no head as a comment at its code applied in the branch, never put to the owner. The
writer of the repair applies each verdict, then runs the partition step again on every head the
split leaves. The writer runs the same step before a head is judged one decision, per
`design@agent-skills@one-decision-per-head`, so a reviewer that applies it holds the whole grouping
once it has judged one bundle.

The nearest rival reports the first bundle noticed. It lost on a defect of the record: a report of
one bundle is repaired for that bundle alone, and the rest of the grouping is left to the memory of
the writer of the repair, so a head the repair leaves can still hold two decisions, and it reaches
the main branch wherever the re-review of the split, per
`design@agent-skills@only-a-head-changing-repair-is-reviewed-again`, does not notice it. The
retrospective of this repository's changelog-command slice reported three decision-record re-reviews
in sequence, each over the previous round's repairs and each finding a head its own repair had just
bundled, misgrounded or left without a premise; the instance of a split that left heads holding two
decisions is the one `design@agent-skills@one-decision-per-head` records. The nearest rival of the
entry verdict, a finding that gives the choices, rivals and groups alone, lost too: five parts of
splits state no entry test. Three pass one at best weakly, as
`issue@agent-skills@this-repository-s-heads-await-the-design-record-axis` records of each:
`design@history@a-stale-base-shows-in-the-plan`,
`design@history@no-reflog-entry-holds-a-backup-ref-s-commits` and
`design@worktree-pool@clean-needs-no-owner-word`. The other two pass none, and each is a `%%` line
beside the instruction it explains: one, on whether a kind of interface is a goal's outcome, beside
rule 2 of the goal standard; the other, on recommending the documentation lints on a published
crate their ask does not cover, beside the setup skill's lints. None of the split findings of pull
requests 108 and 114 stated an entry test per part.

**Relies on:**

- `design@agent-skills@one-decision-per-head`
- `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`

### The installed reviewers carry no table of the checker's finding texts `##reviewers-carry-no-table-of-finding-texts`

No installed reviewer holds a table that tells it how to act on each finding the checker prints.
The routing reviewer reads the `references:` and `registers:` lines of `check`, for a trend in the
counts; those lines are internal, as every form `klarch` prints is but its exit codes and its
verdict line, per `design@knowledge-architect@printed-output-internal-unless-named`, and change
with the text that reads them.

The rival keeps a table for a reviewer that meets a tree failing the checker, which can happen in
an adopting project, since the per-commit gate of `primer@branch-commits` is a recommendation and
the review skill asks no gate to pass before the reviewers are sent, as
`issue@agent-skills@a-review-is-sent-with-no-gate-required-to-pass` records. It loses: each row
would restate what the finding's own repair already says, per `principle@finding-names-the-repair`,
a statement no act needs, and would match a fragment of a text that is internal and changes with
no entry. Such a tree is a slip that the gates before the merge catch.

**Relies on:**

- `design@knowledge-architect@printed-output-internal-unless-named`
- `principle@finding-names-the-repair`

### The review before the merge does not wait for the owner's rulings, only the merge of a branch that builds a default waiting for its ruling `##review-timing`

The review before the merge runs once the work and its harvest are done, whether or not the owner
has ruled on the defaults the plan document lists. The merge of the branch that builds a default
waits for its ruling, per
`design@agent-skills@default-ruled-before-merge`, and a ruling that changes the work is a repair,
landed as `skill@knowledge-architect-review@what-review-leaves` says. No text gates the review on
the rulings.

The rival, the review run after every ruling, lost on two facts. The review gives defaults of its
own, the findings it puts to the owner, so a review that waits for every ruling waits for its own.
And a second full review would be owed whenever the first gives findings, where a repair is judged
as a repair, per `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`. A ruling
recorded after the last transcript review is read by no reviewer, a gap that
`issue@agent-skills@a-repair-of-the-last-transcript-review-can-make-another-axis-owed` records.

**Relies on:**

- `design@agent-skills@default-ruled-before-merge`
- `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`

### Subagents dispatched together each get a scratch directory of their own `##a-scratch-directory-per-subagent`

A dispatcher that sends several subagents together names in each brief a scratch directory distinct
from the others', as it names a distinct worktree for a reviewer that builds, and an agent that
writes working files writes them there only. The installed review skill states it among the
invariants of a dispatch, `primer@dispatching-work` states it for every dispatch of agents together,
and the record search's saved workflow, which holds its dispatch, per
`design@agent-skills@search-runs-a-saved-workflow`, gives each searcher the agent directory that
`klarch worklist` writes as its scratch directory.
Subagents sharing one scratch directory overwrite one another's files: parallel searchers in one
session did, and one repeated its work, and reviewers in another could not tell whether files of the
same names had been overwritten. A searcher that does not notice fills another agent's report,
which `goal@agents-get-a-complete-workflow` does not allow of a step every
design discussion runs.

The rival that keeps every agent from writing files lost: the searcher's own task is to fill its
report, and searchers told to write nothing wrote files all the same, so the instruction could not
be obeyed together with the task.

### Every installed agent holds `Write`, and its body, never its tool list, keeps it from editing the project tree `##agents-write-in-scratch`

Every installed agent's tools include `Write`, and the record searcher's `Edit` as well. Each
agent's body states that it edits nothing in the project tree and writes only in the scratch
directory its brief names, beside its rule that it runs only commands that read the project, where
it has one; the adversarial reviewer's mutations go in its own worktree alone. The reason a reviewer or an auditor edits nothing is that one that mutates the tree
corrupts what the other axes read, and a tool list cannot hold it: every installed agent holds
`Bash`, which writes anywhere. The nearest rival, a tool list without `Write`, prevents no write the
shell allows, and leaves an agent without the tool its own text asks it to use, as the design-record
auditor's instruction to write files in its scratch directory stood beside a tool list with no
`Write`. A restriction that prevents no action only surprises the agent it applies to.

### A reviewer writes its report whole to the path its brief names, and the dispatcher builds the record of the review from the files `##reviewer-writes-its-report`

A reviewer the installed review skill dispatches, an installed agent or a general-purpose one,
writes its report to the path its brief names in its scratch directory, distinct for each reviewer
dispatched together; the goal reviewer does so wherever its brief names a path, as the review
skill's briefs do. The dispatcher builds the record of the review from the files and restates no
report; where a write was refused, the text the reviewer returned is the only copy, and the
dispatcher writes it into the file before acting on it.

A dispatcher that saved each report as it arrived, from the message alone, saved condensed copies,
or none, against the instruction to save it whole, in seven of the twelve sessions the deleted issue
on it recorded, which `git log --diff-filter=D --name-only -- crates/agent-skills/docs/open-issues/`
lists. Two other rivals that issue named lost. A script of the dispatcher over the harness's files,
the task output files, a saved workflow's journal or the subagents' transcripts, failed in two of
the five sessions that used it, two reports coming out empty in one, and a file giving the wrong
text twice in the other,
and a saved workflow's completion notice cut the joined reports short. A verb of the checker's
`transcript` command that writes a subagent's last message to a file, as
`design@agent-skills@transcript-extraction-is-the-checker-s` would place it, reads that message
back from a transcript format the harness owns, a step per report after the reviewer has gone;
the reviewer already holds its report and a tool that writes it.

### A subagent writes a report file with a shell redirect, since the harness refuses its file tool on a report file by its name `##report-written-through-the-shell`

A reviewer, a record searcher filling its `report.md`, the code-split scout, the report step of
an audit's saved workflow, and any other dispatched agent whose brief asks a report file, as
`primer@dispatching-work` tells every brief, write their report file with a shell redirect,
`cat > <path> <<'EOF'`, or, for the searcher, by `Edit` of the skeleton, never by `Write`, and fall
back to returning the report as text where the harness refuses the write. The session writes each
report the record search's saved workflow returns as text into that searcher's `report.md` by a
shell redirect, at the step of the fragment of `design@agent-skills@search-steps-in-a-fragment` that
runs the workflow. An auditor writes each draft under
the name its brief gives, and with a shell redirect where the file tool is refused: the saved
workflows of the design-record and tripwire axes name a draft `<nn>-<slug>.md` or `<nn>-<id>.md`,
which no name the harness refuses matches, while the planning skill's dispatch names it by the head's slug, which the harness refuses
where the slug begins with `report-`.

The argument turns on the harness's behaviour. Claude Code refuses a subagent's `Write` of a new
`report.md`, of a new `findings.md`, of a new `summary.md`, of a new file whose name begins with
`report-`, and over an existing `report.md`, with "Subagents should return
findings as text, not write report files. Include this content in your final response instead.",
and lets the same subagent `Write` a `review.md`, a `scratch.md` or a `report.txt`, `Edit` an
existing `report.md`, and write a `report-bash.md` with a shell redirect; the record searchers and
the reviewers of the sessions that built this wrote their `report.md` with a shell redirect, none
refused. One general-purpose agent sent to make each of these calls in a scratch directory takes the
measurement again; it was taken in the
auto permission mode, and the default mode is not established. Two rivals lost. A file name the
harness does not refuse depends on a pattern no documentation states, which a release of the
harness can change with no signal. A skeleton the dispatcher creates and the reviewer fills by
`Edit` costs a dispatcher step per reviewer; it and the shell both write past the refusal's intent,
and the shell over the skeleton, which no goal ranks, is the session's ranking; the owner
reported judging it the safest of the shapes. The distinction between relying on a
harness mechanism and delegating a requirement to its configuration is
recorded in `design@methodology@configured-workflow`.

### A reviewer that writes its report file also returns the report whole as text `##reviewer-returns-its-report-whole`

The report file is the copy the dispatcher builds the record from, and the text returned is the copy
the session's transcript holds. The transcript reviewer finds the other axes' findings as messages
of that transcript, per `design@agent-skills@transcript-review-last-before-merge`, and its
extraction drops a tool result, such as the dispatcher's reading of a file, unless asked for it. The
nearest rival, a reviewer that returns only the path, keeps its findings out of the transcript the
last review reads.

**Relies on:**

- `design@agent-skills@transcript-review-last-before-merge`

### Every review whose diff adds to or changes agent-facing text owes an axis that judges each statement against the standard on that text `##review-judges-additions`

A row of `skill@knowledge-architect-review@review-axes` holds the axis on agent-facing text,
applicable to every diff that adds to or changes it, installed or a project's own, whatever activity
produced the diff. It judges each added, changed, removed or moved statement against
`skill@knowledge-architect-agent-configuration@admission-standard`, the standard every writer and
judge of that text applies, per `design@agent-skills@admission-rules-home`, at the scale
`design@agent-skills@reviewer-reads-touched-texts-whole` gives, on the text
`design@agent-skills@reviewer-judges-the-installed-copy` names, with a search of
the corpus for the statements that depend on one the diff removes or moves, argued beside the
reviewer's instruction, and no search for an added
statement's duplicate, per `design@agent-skills@reviewer-searches-no-corpus-for-an-added-statement`.
No other axis applies the need test: the routing axis judges where a statement goes, and the
reviewer agents leave style aside. Each axis that judges a statement, this one included, applies to
the statements of its own axis the record gate of `design@agent-skills@record-gate`, a question the
need test does not ask: whether a developer will need the statement at all, could not tell it by reading
the files the work loads or requires, and, for a reason, is likely to reverse the choice. In the thaum session that wrote a statement failing the need
test, five review axes passed over it, by the message of thaum's commit that added it. The review of
a diff is the cheaper place to catch such a statement: catching it there avoids the cost of an
audit.

The row sits in the review skill's table rather than among the axes the
agent-configuration skill adds to the reviews of its own activity: agent-facing text is also
edited inside other activities, such as an issue's closure or a plan's harvest, whose reviews an
axis of that skill would not reach. Text no branch touches is read by the lenses of the
agentic-workflow axis, L9 for need and L10 and L11 for place, per
`design@agent-skills@workflow-axis-lenses`.

The machine-local instruction file, which no branch holds, per
`design@agent-skills@local-file-machine-facts`, is judged by the same axis when the work edits it:
the session copies the file into its scratch directory before its edit, and the brief names the copy
beside the file, so the reviewer judges what differs between them as a diff, against the standard as
it stands, with no list of its own, per `design@agent-skills@workflow-axis-finding-standard`. The
rival, the axis reading the file whole at every review, loses: most branches do not touch it.

**Relies on:**

- `design@agent-skills@local-file-machine-facts`

### The agent-facing-text reviewer reads whole each text a diff touches, and judges each statement the diff adds or moves for its place there `##reviewer-reads-touched-texts-whole`

The reviewer reads whole each text the diff changes before judging any statement in it, and judges
each added or moved statement for its place there, by the kinds of cause of
`design@agent-skills@root-cause-repair`. The shape of a change binds every writer to read whole the
sections its change writes into or moves text from or to, per
`design@agent-skills@change-shaped-at-the-scale-of-its-texts`; the review reads wider, each touched
text whole, which holds the sections the writer read and those around them, since a group split
apart or an instruction away from its moment can span two sections of one text. The rival, the
statements of the diff judged alone, loses on a fact: a review that judges each statement of a diff
alone compares it with no other statement of the text, in the diff or not, and the duplicate that
`design@agent-skills@change-shaped-at-the-scale-of-its-texts` records merged past such a review
though both its copies were in the diff that wrote them, in two sections of the skill. The cost, the
reading this adds to each review, is no ground against it, since the rival's defect is a fact.

**Relies on:**

- `design@agent-skills@change-shaped-at-the-scale-of-its-texts`

### The agent-facing-text reviewer judges the installed copy a session loads, and reads the source for its reasons and as where a repair lands `##reviewer-judges-the-installed-copy`

The text the reviewer reads whole is the installed copy, as the harness delivers it to a session,
which the installed reviewer and `path@agent-skills@CLAUDE.md` both state; the source, through
`cargo x skill`, gives the `%%` reasons of the record and is where a repair lands. The rival, the
source as the text judged, loses: the source holds placeholders and `%%` lines that no session
receives, and a fragment, per `design@agent-skills@shared-text-fragment`, is one source read in
several hosts, where one of its sentences can be true in one host's context and false in another's.

**Relies on:**

- `design@agent-skills@shared-text-fragment`

### No search of the corpus looks for a duplicate of a statement a diff adds to agent-facing text, and the audit's L10 finds one across texts `##reviewer-searches-no-corpus-for-an-added-statement`

A duplicate of a statement a diff adds is searched for neither by the writer nor by the reviewer
beyond the texts the diff touches, and by no command: a duplicate of an instruction of a text the diff does not
touch is left to L10, per `design@agent-skills@workflow-axis-lenses`. The rival, a search of the
installed text for each added sentence's wording, by a command, by the writer or by the reviewer,
loses on the tally of caught slips: of the seven slips against the admission standard that the
intake of seventy-nine retrospective files of 2026-11-26 to 2026-12-07 tallied, which the message
of the commit "[review] Repairs of the second review of the branch" lists, the two duplicates are
each inside one text, which the whole-text reading of
`design@agent-skills@reviewer-reads-touched-texts-whole` reaches, and none is a duplicate across
texts. The duplicate of the branch thread-decisions-at-closure has both its copies in the fragment
`path@agent-skills@fragments/head-shape.md`, as
`git show ca5a5512 -- crates/agent-skills/fragments/head-shape.md` shows; the duplicate of the
branch plan-documents-thinning is inside one skill, as its workflow file says.

**Relies on:**

- `design@agent-skills@reviewer-reads-touched-texts-whole`
- `design@agent-skills@workflow-axis-lenses`

### The review axis on agent-facing text is carried by an installed agent, which holds the standard `##additions-review-agent`

`agent@knowledge-architect-agent-text-reviewer` holds the axis's procedure, naming the act of each
statement and then judging its evidence and its kind, and its report. For the standard itself it
hosts every fragment of `skill@knowledge-architect-agent-configuration@admission-standard`, per
`design@agent-skills@admission-rules-home`; a branch that changes one has the reviewer read its
definition from disk, as `skill@knowledge-architect-review@review-invariants` asks of every changed
definition. The nearest rival, a general-purpose subagent briefed with the axis's question, has each
dispatching session write the procedure into its brief anew, and a procedure rewritten per brief
drifts; every other review axis with a fixed standard has an agent of its own.

### A transcript reviewer checks that what a work's sessions established has a durable outcome, and that no ruling of the owner is recorded reversed, relaxed, turned from its direction or falsely attributed, nor an argument or an approval attributed in a head, a rejected entry, a tripwire or an issue entry `##transcript-reviewer-agent`

The installed agent `agent@knowledge-architect-transcript-reviewer` reads the transcripts of the
sessions that produced a piece of work, named as a commit range, and checks
durability, attribution and possible missing disclosures. First, that
each decision of the owner, each argument that decided something, each finding of a reviewer and
each thing met outside the task has a durable outcome: recorded in its home, acted on by a repair or
an issue, or judged to need nothing with the reason written where the owner reads it. What lives
only in a conversation is lost when the session ends or is compacted. Second, that no ruling of the
owner is recorded reversed, relaxed, a check, a claim, a criterion or the scope of the work made
weaker, turned from its direction, or attributed to the owner where the owner did not decide, and
that a design head, a `rejected` entry, a tripwire or an issue entry names no one as the source of
an argument or of an approval, per `design@agent-skills@only-underivable-premise-attributed`: only
the transcript shows whether the owner's words were an argument, an approval, a pick at a fork or a
fact the owner holds, which the record alone does not show. A refinement within the ruling's
direction is no finding, per `design@agent-skills@ruling-read-by-its-direction`. An attribution
still keeps the owner's scope and hedges, per
`design@agent-skills@attribution-keeps-the-hedges-and-is-checked`: a hedge dropped records a firmer
ruling than the owner gave, minor on a detail that is not load-bearing and major otherwise, per
`design@agent-skills@misstated-ruling-rated-by-what-it-changes`. The owner ranked where the
reviewer's weight goes, which no goal ranks: more on whether something from the transcript was
forgotten or not handled durably than on flagging every small addition as a finding, even a clearly
sane deviation. A ruling is a word of the owner on a question `primer@question-authority` reserves
to the owner; an answer on a reading or a fact is checked against its source, per
`design@agent-skills@answer-keeps-its-authority`. The reviewer assumes no shape of the work: a plan
document is one home among the others.

When agents do all the work, the next agent starts from what the last one left in the project.
A finding left without a repair or a record disappears from that starting point. An invented
fact or a stronger claim than the owner made can enter it as a premise for later work. A review
of the change alone can miss both. The transcript gives the reviewer an independent place to
look for the finding and to check what evidence a claim had when the session made it.

The same comparison matters to the owner's control of the work. An agent can act without
telling the owner something the owner was due to hear. The resulting tree alone shows neither
everything the agent did nor what it reported. Checking for such an omission takes evidence
of the action and of what the owner was shown. The two checks above cover the outcomes of
findings and the fidelity of rulings. They do not establish that every fact was verified or
that every action due to be reported reached the owner. Where a consequential
action is in question, compare the recorded request and outcome with the
agent's report. An agent message alone cannot prove delivery. Keep action
evidence in scratch. A tool result can contain private material and the
measured Codex session produced over 17 MB of JSON with tools enabled.
Use the relevant range and record uncertainty where the comparison cannot
establish an answer.

It is an agent, not a line in a skill, because its standard is fixed. Its extraction is the
checker's, per `design@agent-skills@transcript-extraction-is-the-checker-s`. It serves
`goal@the-owner-decides`, whose forks are the owner's, so a ruling misrecorded
decides in the owner's place. The durability check serves
`goal@design-is-recorded-with-its-arguments`. The check of rulings has shown its
worth: in the review of the change that installed the first skills, a reviewer briefed with it was
the one of six to find a decision recorded narrower than the owner's approval. The milestone
document of the v0.1 extraction holds that count, in its section on session B of step 5, and
`git log --diff-filter=D --name-only -- docs/plans/` finds it; the message of the commit "[review]
Six reviewers read PR 1: the hand-off rule, the shipped text and the record are corrected" records
the review's six axes and its finding.

The design this decision did not keep:
`rejected@agent-skills@transcript-reviewer-reports-every-clause`.

**Relies on:**

- `design@agent-skills@only-underivable-premise-attributed`
- `design@agent-skills@ruling-read-by-its-direction`

### Wherever fidelity to the position the owner was shown is judged, approved or not yet ruled, a refinement within its direction is no finding, except a goal's wording stricter than the ruling `##ruling-read-by-its-direction`

An acceptance, an agreement or an approval of the owner approves the idea and the direction, not
the wording. A position the owner was shown and has not yet ruled on, a default awaiting the owner
that the harvest records, per `design@agent-skills@unruled-default-recorded-at-the-harvest`, is
read the same way, since the owner's ruling will be on that position: a head that relaxes or turns
it records a choice the owner is not asked about. A refinement within the ruling's direction, stricter, more detailed or reworded, is no
finding; a clause that relaxes the ruling, so that a check, a claim, a criterion or the scope of the
work gets weaker, or that turns it from its direction, is one. The reading by direction is the
owner's report: an acceptance or an agreement of the owner is rarely about the exact wording, but
about the idea and the direction, so a refinement the agent later judges relevant is likely
acceptable, unless it relaxes a claim or a criterion so that unfinished work passes. A check of
scope that also reported a clause added within the ruling, "no obligation added", made a stricter
acceptance criterion a major finding.

The reading applies wherever fidelity to the position the owner was shown is judged, in the rules on heads, the
transcript reviewer, the record reviewers and auditors, the plan reviews and the retrospective,
with one exception: a goal's wording that rules out what the owner has not ruled out knowingly is a
finding, since a goal binds outright and rules work out, so a wording stricter than the ruling is no
refinement there; the transcript reviewer, the planning skill's plan reviews and the retrospective
each state it, and the case is new against
`rejected@agent-skills@transcript-reviewer-reports-every-clause` on that fact. The reading holds in
all of them, since each judges by the criteria that bind the writer, so that the criteria of the
reviews and of the audits agree, per `principle@reviews-judge-by-the-writer-s-criteria`.
How a misstatement this reading finds is rated is
`design@agent-skills@misstated-ruling-rated-by-what-it-changes`.

**Relies on:**

- `principle@reviews-judge-by-the-writer-s-criteria`

### A session is extracted with the checker's `transcript show`, and no installed text holds an extraction rule of its own `##transcript-extraction-is-the-checker-s`

The transcript reviewer extracts each session with `klarch transcript show --from --full`, or with
`--from-line` where the work begins at a line the owner did not type, and the
subagent that assembles a plan document extracts as the reviewer's section says; the command labels
every line by what the harness recorded of it, per `design@transcript@transcript-labels-in-code`, so the installed texts state
what the labels mean and no rule for which lines to keep or whose they are. A rule held in the
reviewer's text, with the command as a helper, is applied by a script each session writes again,
and stands in two homes beside the command's, against `principle@one-question-one-command`; a
fragment the build copies would still leave each session to write the script. It serves
`goal@agents-get-a-complete-workflow`.

**Relies on:**

- `design@transcript@transcript-labels-in-code`
- `principle@one-question-one-command`

### A transcript is found by the transcript command's listing, never by a session identifier `##transcript-found-by-listing`

The review skill, the planning skill and the transcript reviewer name a session by the opening words
of the message where its work begins, and find it with `klarch transcript list`; where the work
begins at a line the owner did not type, the review skill and the transcript reviewer name the
owner's last message before that line, with its number: `--branch` lists
the sessions that worked on a branch, `--containing` the session holding those words in a message
the owner typed. No installed text finds a transcript by a session identifier. After `/clear`, the
process keeps the earlier identifier in its paths while the harness writes a new file, as
`design@transcript@transcript-session-split` measures, so a session that derives its transcript from the
identifier it sees reads the session before the clear. The same reason holds at the three texts,
which is why it has this home. Retain the listed harness prefix because
two histories can share the same short id. A fork continuation may hold
the work without the opening words. Follow the link and verify its own
opening separately. The listing is computed from the transcripts, per
`design@transcript@transcript-query-verbs`.

**Relies on:**

- `design@transcript@transcript-session-split`

### A misstated ruling is critical only when it reverses the ruling, or relaxes it in what is built or a load-bearing decision `##misstated-ruling-rated-by-what-it-changes`

A misstated ruling is critical only when it is reversed, or relaxed or put in a state that changes
what is built or a load-bearing decision. A decision attributed to the owner that the owner did not
make, and a ruling turned from its direction, are major. A ruling recorded a little relaxed, or
firmer than its hedges, on a detail that is not load-bearing, an argument or a reading
attributed to the owner that is not the owner's, and an argument or an approval that a design head,
a `rejected` entry, a tripwire or an issue entry attributes to anyone, are minor and still go to the owner; a minor ruling
is no finding of the retrospective once caught before the merge; a refinement within the ruling's
direction is none at all, per `design@agent-skills@ruling-read-by-its-direction`, except in a goal: a goal recorded stricter than what the owner ruled out knowingly is major: it rules out work the owner did not rule out, a change of the ruling's direction short of a reversal, and it reaches no work before the owner's next ruling on that goal shows it. The cut is what the misstatement would build: a reversal, or a
change of what is built or of a decision others rest on, produces wrong work if it merges, where a
slip on a detail that bears on nothing built produces none, and is repaired once the owner sees it.
Such a slip is no critical defect. The owner reported, from real sessions, that each slip seen was
on a small detail that was not load-bearing, that in the owner's view the transcript reviewer
catches them reliably, and that the owner does not believe any instruction would do better, since
agents are trained to take a human's input seriously. A
reviewer flagging such a slip once in a while, for a decision that is not among the most critical
and with only a small deviation from the owner's word, short of a reversal, is no critical defect.
The rival, every misstated ruling rated critical, makes a reviewer's report of a slip read as a
critical defect, which it is not; the slip is still repaired, and it is no defect of the workflow.

### The review before a merge owes the goals axis, the goal reviewer in its merge mode, when the diff adds, rewords or removes a goal `##goals-axis-in-the-review-before-a-merge`

A row of `skill@knowledge-architect-review@review-axes` sends `agent@knowledge-architect-goal-reviewer` in its merge mode at a branch whose diff adds, rewords or removes a goal; an edit to a goals home's head alone changes no goal, so it owes none. It reads every goal the range adds or changes against the goal standard's rules that need no
statement of the owner, and against every goal of the tree, and reports each goal edit whose ruling
by the owner no commit message of the range records. A goal edit can be made inside another
activity: in thaum, a goal reworded as a plan's default reached the goals home inside a batch of
other defaults. The rival, no row, leaves such an edit to be read by no step before it merges,
against `goal@the-owner-decides`. Per `design@agent-skills@goal-reviewer-agent`,
the agent is the same one goal-setting dispatches.

### The shape of the code a branch writes is judged against the default shape and the module guidelines by an installed reviewer, before the branch merges `##code-shape-axis`

`agent@knowledge-architect-code-shape-reviewer` judges each unit of code a branch writes or edits
against the default shape of `design@agent-skills@default-code-shape`, each test it adds by
`design@agent-skills@test-economy`, and each inline comment it writes or edits against the record
gate of `design@agent-skills@record-gate`, whose comments no other axis reads, in the review before the merge, so every branch's code is
weighed against the shape before it merges. It also hosts the module guidelines of
`design@agent-skills@module-split-guidelines`, so a signal of them over code the range writes is a
departure like any other; one over code the range does not write is reported under a heading of its
own, for the dispatching session to route as `design@agent-skills@splits-planned-before-work` says.
`goal@the-workflow-leads-to-better-code` has what the workflow says about code
and tests aim at code of better quality, and the default shape is what it says about the shape of
code. The nearest rival, the shape applied by the session that writes the code and weighed by no
review, applies it only as far as that session did: a departure the writer did not see, or saw and
did not argue, merges with no finding. A general quality reviewer has no standard to judge against, and a
general-purpose reviewer briefed with the standard judges unevenly, per
`rejected@agent-skills@one-generic-auditor-agent`, so the axis is an installed agent, per
`design@agent-skills@additions-review-agent`.

**Relies on:**

- `design@agent-skills@default-code-shape`
- `design@agent-skills@module-split-guidelines`

### Where a project implements an external specification, an installed reviewer works out what it requires before reading the code `##spec-first-axis`

`agent@knowledge-architect-spec-first-reviewer` finds what the specification requires for a
change's claims, reads the departures from it the project states, and only then compares the code,
at development checkpoints where the change touches how the project implements it. A reviewer that
reads the code first reads the specification through it. It judges the code against the
specification as the project follows it, per
`principle@reviews-judge-by-the-writer-s-criteria`.
A project with no specification never dispatches it, so it costs such a project nothing. It is the
generic form of thaum's rules-first axis. A general-purpose reviewer briefed with the procedure would
judge unevenly, per `rejected@agent-skills@one-generic-auditor-agent`, so it is an installed agent.

**Relies on:**

- `principle@reviews-judge-by-the-writer-s-criteria`

### An adversarial reviewer's running time is kept down by its scope and by the tests it picks for each mutation, the wider suite run before it reports a survivor, never by a cap `##adversarial-scoping`

`agent@knowledge-architect-adversarial-reviewer` attacks the subsystem, family of claims or boundary
its brief names; several may be dispatched, their scopes overlapping, a gap the dispatcher's to
justify. For each mutation it runs the tests that bear on it, and it runs the package's wider suite
before it reports a mutation as surviving, since a test outside the narrow run can catch the mutant.
It has no cap on its running time. The owner reported, from thaum, that dispatching several
reviewers, each on a smaller scoped set of the changes and told to run partial tests, has so far
reduced the time a reviewer takes to report enough that no cap is needed, a cap that might stop it
finding more; whether scoped reviewers still run unbounded in real use is what a retrospective would
report. The rival, a cap on a reviewer's time, would stop the reviewer at an arbitrary point of its
attack.

### What an adversarial reviewer attacks within its scope is its own choice, never its brief's `##adversarial-reviewer-chooses-its-mutations`

`agent@knowledge-architect-adversarial-reviewer` chooses the mutations it runs within the scope its
brief names, per `design@agent-skills@adversarial-scoping`, and the brief that `skill@knowledge-architect-development` has the session write says
nothing of what to find. The rival, a brief that names the mutations or the claims to attack,
points the reviewer at what the author already mutated: the author mutated what each claim is about,
and the survivors sit next to it.

### An adversarial reviewer's brief names the operating conditions heads of the Component it attacks, and the reviewer labels each failure they exclude while it attacks everywhere `##adversarial-reviewer-reads-operating-conditions`

The brief of `agent@knowledge-architect-adversarial-reviewer`, which
`skill@knowledge-architect-development` has the session write, names the operating conditions heads
of the Component under attack, per `principle@code-designed-for-its-operating-conditions`, where it
has any. The reviewer still attacks everywhere, and reports a failure that needs a situation one of
them excludes in one line under a heading of its own, naming the head; the dispatcher triages each
failure as the development skill's table says. The heads are no "what to find" of
`design@agent-skills@adversarial-reviewer-chooses-its-mutations`: they name no mutation and no claim
to attack, only the writer's criteria a failure is judged by.

A reviewer that does not know the writer's operating conditions reports, as findings, failures the
writer's criteria exclude, which have no repair the writer's instructions give, so the next round
raises them again, per `principle@reviews-judge-by-the-writer-s-criteria`:
`rejected@agent-skills@reviewer-not-told-the-operating-conditions`. A reviewer told not to attack
outside them would miss a real defect found there, which the owner thought possible without being
certain of it, and the case a head excludes while the intended use meets it, which only a report of
such a failure shows.

**Relies on:**

- `principle@code-designed-for-its-operating-conditions`
- `principle@reviews-judge-by-the-writer-s-criteria`
- `design@agent-skills@adversarial-reviewer-chooses-its-mutations`

### An axis for code whose late finding would unbuild work runs at each development checkpoint, and the others once per branch, before the transcript reviewer `##review-cadence`

The adversarial and spec-first axes run at each development checkpoint, since a defect they find
late, in the code's behaviour, would unbuild work built on it. The code-shape and code-claims axes
judge what can be reworded or reshaped without unbuilding, and run once per branch, in the
review before the merge and before the transcript reviewer, per
`design@agent-skills@transcript-review-last-before-merge`. Every axis at every checkpoint would
multiply the dispatches, against the efficiency `goal@agents-get-a-complete-workflow`
asks of the workflow; the instrument that would show whether two more per branch are too many is
the retrospective's counts of `design@agent-skills@review-cost-counts`, whose series
`issue@agent-skills@the-review-cost-counts-are-not-compared-yet` holds.

### A code axis dispatched once per branch is a row of the review skill's table, and one dispatched at checkpoints a row of the development skill's `##code-axes-rows-home`

A diff of any activity can write code or a statement about code, a plan's harvest or an issue's
closure among them, and the review before the merge reaches each, so the code-shape and code-claims
rows sit in `skill@knowledge-architect-review@review-axes`, for the reason
`design@agent-skills@review-judges-additions` gives for the agent-facing-text row. The adversarial
and spec-first axes are dispatched at moments only the development activity names, so they are rows
of `skill@knowledge-architect-development@code-review-axes`, which the review skill's sentence on an
activity's added axes reaches. Each row has one home.

**Relies on:**

- `design@agent-skills@review-judges-additions`

### The code-claims reviewer reads every statement about code a diff writes, except the changelog's entries `##code-claims-scope`

`agent@knowledge-architect-code-claims-reviewer` reads, beside a plan document's statements, every
statement about code a branch's diff writes, a doc comment, a README, a design head, an issue entry,
a commit message, against the tree, except the changelog's entries, which the release's review
reads, per `design@knowledge-architect@changelog-reviewed-at-the-release`. The nearest rival, the
axis kept on plan documents, gives a change that writes many statements about existing code outside
a plan document no axis: a thaum case, a change that wrote no plan document but about 40 issue
entries and a record of about 1000 rows, where an improvised reviewer of those statements produced the
review's most consequential findings, showed the gap, as the issue file
`path@elsewhere@crates/agent-skills/docs/open-issues/the-code-claims-axis-reads-plan-documents-only.md`
recorded, read at the parent of the commit "[review] Repairs of the review before the merge: slice
0's harvest completed, the issues the milestone schedules closed, a fired tripwire", which deleted
it.

**Relies on:**

- `design@knowledge-architect@changelog-reviewed-at-the-release`

### The review asks whether the documentation of an item of the consumer interface a diff adds or changes states what a caller must respect `##consumer-interface-documentation-completeness-is-reviewed`

The review asks of each public item a branch's diff adds or changes, in the scope of
`design@agent-skills@documentation-completeness-read-on-the-consumer-interface-alone`, whether its
documentation states what a caller must respect: its invariants, what it expects of its arguments,
its errors, its panics and what it does not do. A caller meets the item through its documentation,
which the primer's knowledge table makes the home of what a caller must respect, and a lint answers
only whether that documentation exists: without the question, a doc comment that omits an error the
item returns passes every gate, and the caller learns it from a failure. The rival that asks
nothing has no procedure read what the documentation leaves out.

### The question on the documentation's completeness reads the consumer interface alone, not every public item `##documentation-completeness-read-on-the-consumer-interface-alone`

The question of `design@agent-skills@consumer-interface-documentation-completeness-is-reviewed` is
asked where a branch's diff changes the project's consumer interface, as its heads record it, per
`design@agent-skills@consumer-interface-recorded-in-heads`, of the items of it the diff adds or
changes. The rival asks it of every public item. It lost: an internal item's callers are all in
the project and change with it in the same change, which
`design@agent-skills@consumer-interface-argued-from-goals` keeps free, and a caller the project writes
later is written in the tree that holds the item's code, so no caller depends on its documentation
alone; what its doc comment states is still read for truth with every
statement about code the diff writes, per `design@agent-skills@code-claims-scope`.

**Relies on:**

- `design@agent-skills@consumer-interface-recorded-in-heads`
- `design@agent-skills@consumer-interface-argued-from-goals`

### The code-claims reviewer asks the question on the documentation's completeness, by the method it reads every statement about code with `##code-claims-reads-documentation-completeness`

`agent@knowledge-architect-code-claims-reviewer` asks the question of
`design@agent-skills@consumer-interface-documentation-completeness-is-reviewed`. It reads that
documentation by the method it reads every statement about code with, per
`design@agent-skills@code-claims-scope`, so the question costs no extra dispatch; the nearest rival,
a reviewer of its own for this question, would dispatch a second agent for the same method. That the
documentation exists is the lints' of `design@agent-skills@documentation-presence-is-linted`.

**Relies on:**

- `design@agent-skills@code-claims-scope`
- `design@agent-skills@consumer-interface-documentation-completeness-is-reviewed`

### The review owes no security axis: the adversarial axis attacks accepted inputs, and `unsafe` code is a lint gate's `##no-security-axis`

No installed agent reviews security as an axis of its own. The adversarial reviewer already tries to
reach a panic, a wrong result or a lost input from an accepted input, and code marked `unsafe` is a
lint gate's to refuse, not a reviewer's to judge. The setup asks every crate of a target project
for a lint on `unsafe` code, in `skill@knowledge-architect-setup@rust-project`, so the clippy gate
refuses an `unsafe` block nobody argued: a crate that forbids it fails to build, and one that denies
it warns on `clippy::undocumented_unsafe_blocks`, which the clippy gate with warnings denied turns
into a failure. The review relies on those lints, which makes them an ask, per
`principle@ask-by-reliance`.

**Relies on:**

- `principle@ask-by-reliance`

### A mistaken commit message is repaired by an amend only while its commit is the newest and the tree is clean `##a-message-repaired-by-amend-only-on-the-newest-commit-with-a-clean-tree`

The review skill has a mistaken message repaired by amending while its commit is the newest and the
tree holds no uncommitted work. The rival, `{{command}} history reword` for every message, needs a
base and a message file, which the amend of the newest commit with a clean tree does not.

### Otherwise a mistaken commit message is repaired by `history reword`, uncommitted work admitted `##a-message-repaired-by-reword-with-a-dirty-tree`

The review skill has a mistaken message that the amend of
`design@agent-skills@a-message-repaired-by-amend-only-on-the-newest-commit-with-a-clean-tree` does
not reach repaired by `{{command}} history reword`, which reaches every commit of the branch's range,
the newest included, and leaves the index and the working tree as they were; the record of a round
that leaves no repair commit, and that no later commit follows, rewords the branch's last commit the
same way. This repository's root
`CLAUDE.md`, `instructions@git-workflow` point 2, gives the same procedure. A rewrite that checks out
no tree is the second exception of `design@knowledge-architect@history-edited-only-with-a-clean-tree`,
so the repair needs no clean tree. The rival, a history edit only with no uncommitted work in the
tree, has every failing message wait for a clean tree; the immediate repair is ranked above one rule
with no exception by `design@knowledge-architect@history-edited-only-with-a-clean-tree`.

**Relies on:**

- `design@knowledge-architect@history-edited-only-with-a-clean-tree`

## The pool of worktrees

### Every installed text that tells a session or an agent to make or use a worktree names the pool's take and release, but for durable branch work, which a feature worktree carries, and a test of the Cargo configuration `##slot-users`

Each text of the installed workflow that gives an agent a worktree names `klarch worktree take`,
spelled with the project's declared command, for it and `klarch worktree release` once its findings have their outcomes: the review's
invariants, for every subagent that judges a commit and runs tests, a mutation or a command of the
checker or of a program the project builds; the adversarial reviewers of the development skill; the
design-record auditor the planning and plan-execution skills dispatch at the commit it reads; the project-audit skill
and its three saved workflows; and the agents those texts dispatch, each told to work in the slot
its brief names. An agent that reads the live tree and runs nothing gets no slot. Durable branch
work takes no slot, per `design@agent-skills@branch-work-takes-no-slot`: a session carries it in a
feature worktree, per `design@agent-skills@session-works-in-a-feature-worktree`, and a test whose result
depends on the Cargo configuration takes none either, per
`design@agent-skills@cargo-configuration-outside-the-pool`. It serves `goal@tasks-a-tool-does-better-are-the-tool-s`:
a worktree made by hand costs the dispatching session the actions and the choices of making and
removing it, which the take makes from a commit and a list of agents with no judgement.

The nearest rival gives slots to the subagents the review's invariants name alone, and lets every
other text make its worktree by hand. A worktree made by hand starts with no `target/`, so its first
build is cold, as a reviewer's was before the pool, and the dispatching session still makes and
removes it; a slot of the pool keeps its build between takes, per
`design@worktree-pool@slot-persistence`, for any agent, a throwaway test included, but a test of
the Cargo configuration, per `design@agent-skills@cargo-configuration-outside-the-pool`.

**Relies on:**

- `design@worktree-pool@slot-persistence`

### Durable branch work, where commits are made, takes no slot `##branch-work-takes-no-slot`

Durable branch work, where commits are made, takes no slot: a slot is detached, so a commit made
there is on no branch, and every take skips the slot that holds it until a hand recovers the work,
per `design@worktree-pool@take-resets-slot`, while a new file written there is deleted at the next
take, per `design@worktree-pool@take-deletes-unignored-untracked-files`.

**Relies on:**

- `design@worktree-pool@take-resets-slot`
- `design@worktree-pool@take-deletes-unignored-untracked-files`

### A test whose result depends on the Cargo configuration runs in a worktree made outside the main checkout, never in a slot `##cargo-configuration-outside-the-pool`

A test whose result depends on the Cargo configuration, such as a mutation of a configuration file,
takes no slot: it runs in a worktree the dispatching session adds outside the main checkout
and removes once the test is done. The ignored `path@knowledge-architect@.knowledge-architect/worktrees/slots/`
directory still places the build below the main checkout, per
`design@worktree-pool@pool-location`, and Cargo merges the configuration files of every parent
directory, per Cargo's documentation of its hierarchical configuration, so the main checkout's file
restores a key the test removed and the test reports the main checkout's configuration as the
commit's. That worktree costs what a slot does not: it lies outside the harness's working
directory, where the harness may ask for a permission at each action of its agent, per
`design@worktree-pool@pool-location`. A session started outside the checkout cannot rely on
inheriting its machine-local instructions from a parent directory, per
`design@agent-skills@local-file-one-per-main-checkout`. The agent is in no take, so the brief
names the agent's scratch directory, which no take printed. For that class alone, the worktree
made and removed per test, `rejected@worktree-pool@worktree-made-and-removed-per-review`, is kept
over a slot: a cold build costs time, where a slot gives a wrong result.

The rival that gives every mutation a slot, whatever it mutates, leaves a mutation of the Cargo
configuration surviving a test that would catch it in a worktree outside the main checkout.

**Relies on:**

- `design@worktree-pool@pool-location`

### No installed text instructs a session to run `worktree prune` or `worktree release --force`: each is the owner's `##pool-deletions-are-the-owner-s`

The review's invariants name `klarch worktree prune` and `klarch worktree release --force`
as the owner's, run by the owner or on the owner's word, and no other installed text names either as
a step, since each is an action `goal@the-owner-decides` reserves to the owner: why `prune` cannot
be undone is `design@worktree-pool@slot-pruning`, and why `release --force` cannot is
`design@worktree-pool@no-timeout-frees-a-lease`. The verbs that free what a session itself took,
`release <take id>` of its own take, are a session's step, since they delete nothing and end only
the leases the session took.

The nearest rival, an instruction that has a session run `prune` when the pool's disk grows or
`release --force` on a lease the warning reports stale, puts an action the goal reserves to the
owner on an instruction every adopting project's sessions follow.

**Relies on:**

- `design@worktree-pool@slot-pruning`
- `design@worktree-pool@no-timeout-frees-a-lease`

### A dispatch runs one take for its batch, copies each agent's slot into its brief or a workflow's arguments, and releases the take once every finding has its outcome `##dispatch-shape`

A session that dispatches a batch of agents runs one
`klarch worktree take --at <commit> --agent <name>[=<kind>] ...`, one `--agent` per agent,
`--at` defaulting to HEAD of the worktree it runs in, copies each agent's slot, target directory,
scratch directory and job count into its brief, and runs `klarch worktree release <take id>`
once every agent's findings have their outcomes. What the take prints, a line per agent or one JSON
object with `--json`, is `design@worktree-pool@take-output`, and every warning goes on stderr, out
of what a brief copies, per `design@worktree-pool@warnings-on-stderr`.

A brief for a reviewer creating a project in the printed scratch directory specifies
`klarch init --vcs git` in a fresh child. The workspace manifest that isolates Cargo,
per `design@worktree-pool@scratch-holds-a-workspace-of-its-own`, leaves Git discovery
unchanged. Plain `init` finds the parent repository whose ignore rule covers the child,
so the test needs a repository of its own.

A saved workflow runs no command and touches no file, per
`design@agent-skills@the-session-runs-the-worklist-commands`, so a workflow takes a take's `--json` output as
its arguments, or an agent step of it runs the take. In an audit workflow the run's own preflight
or setup agent runs the take, since only the run knows its group count, which keeps
`design@agent-skills@one-run-pass`: the preflight or the setup agent of the design-record and
tripwire runs, the preflight of the agentic-workflow run, and the agent that sets up the
agentic-workflow run's check worktrees each run one take at the commit they read, return its JSON,
from which the script builds every later prompt, and write it under the run's scratch directory,
where a restart reads it back; agents that share a worktree, a drafter and then its verifier, share
the one slot of a single `--agent` entry; the run's report names every take id, and the session
releases each once the pass's findings have their outcomes. A session that ran one take before the
run and passed its JSON as arguments could not serve the design-record and tripwire runs, whose
group count their preflight alone knows.

The nearest rival, a workflow that makes the worktrees itself, cannot run: a workflow script has
"No filesystem or Node.js API access", as `design@agent-skills@the-session-runs-the-worklist-commands`
quotes the authoring reference.

**Relies on:**

- `design@agent-skills@the-session-runs-the-worklist-commands`
- `design@agent-skills@one-run-pass`
- `design@worktree-pool@take-output`
- `design@worktree-pool@warnings-on-stderr`

### A saved workflow's agents write under the directory the run's `args` give it, not in the take's scratch directories `##workflow-scratch-root`

The workflows keep the directory their `args` give as the run's scratch root, the audits' `scratch`
argument and the record search's `search`, the directory `worklist --out` wrote, and the review's
invariants send an agent of a saved workflow's run to the directory under it that the run names,
since the script names every file under that root in its prompts. The scratch directories a take makes for a
run's agents stay unused, holding only the file the take writes, per
`design@worktree-pool@scratch-holds-a-workspace-of-its-own`, and leave with `prune`.

The rival, the take's per-agent scratch directories in place of the run's root, which no goal
ranks: the session ranked renaming every file the scripts name and the project-audit skill
documents above an unused scratch directory per agent of each run, left until `prune`.

### The dispatching session never enters a slot `##dispatcher-never-enters-a-slot`

The review's invariants tell the dispatching session never to enter a slot, by `cd` or by an edit
there, and a brief hands each agent its slot to work in. The dispatcher works in the project's
working copy, and its shell's working directory carries from one command to the next: once it
enters a slot, its later commands run there, so an edit or a commit it makes for the branch lands
in a detached checkout, on no branch, which every take then skips until a hand recovers the work,
per `design@worktree-pool@take-resets-slot`, and a new file it writes there is deleted at the next
take, per `design@worktree-pool@take-deletes-unignored-untracked-files`: the durable branch work `design@agent-skills@branch-work-takes-no-slot`
keeps out of every slot. While the slot is leased, the dispatcher also writes in the worktree of
the agent that holds it. Reading a report in a scratch directory, which lies outside every slot,
enters none.

The rule does not keep the harness from listing every skill a second time, once per slot its
agents worked in: `issue@agent-skills@a-session-whose-agents-work-in-slots-lists-every-skill-again`
holds that cost.

The nearest rival lets the dispatcher work in a slot as an agent does. Its cost is the branch's
edits and commits made off the branch, in a slot they take out of reuse, a new file lost at the next
take, and two writers in one leased slot.

**Relies on:**

- `design@worktree-pool@take-deletes-unignored-untracked-files`
- `design@worktree-pool@take-resets-slot`

### The installed text tells an agent that builds in a slot to set `CARGO_TARGET_DIR` to its slot's target, though the take prints it `##target-dir-sentence`

The review's invariants have the subagent set `CARGO_TARGET_DIR` to a directory inside its worktree
that the project's ignore rules cover, the target directory the take printed, beside
`CARGO_BUILD_JOBS`; each agent that builds or runs a command in its slot, and the prompts of the
three audit workflows, say the same, so the sentence has several sites. A take prints the path, so
the instruction is one `export` with nothing to decide.

The nearest rival drops the sentence, on the ground that a slot's own `target/` is where cargo
builds by default. A user-level `CARGO_TARGET_DIR` or `build.target-dir`, a setting Cargo documents,
then sends every slot's build to one directory. In a project whose targets are tied to their
checkout, as the setup skill shows and as this repository's are, per
`design@knowledge-architect@a-build-is-tied-to-its-checkout`, that costs a rebuild at each switch
between checkouts and a wait on the build lock, and gives up the reuse a slot exists for,
`design@worktree-pool@slot-persistence`. In a project whose targets are not tied, the live checkout
then runs a reviewer's build, a wrong verdict no check of an adopting project reports:
`design@check@a-foreign-build-is-refused` refuses a binary of the checker built from another
checkout, which guards the checker's own build, not a project's tests.

**Relies on:**

- `design@worktree-pool@slot-persistence`
