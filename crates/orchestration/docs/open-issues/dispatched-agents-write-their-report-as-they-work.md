---
kind: deferred
---
# A dispatched agent writes its report once, at the end, where a file written as it works and annotated by its verifier could fill the gaps

## Summary

Persisted responses preserve delivered content. Interrupted workers may still lose unpublished work before their final reply.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

A dispatched agent's report is written in one pass, in its last messages, and the session that
dispatched it acts on that report after an independent verification, per
decision “at-least-one-independent-verification”. The owner reported a proposal of report
files that agents write and that a verifier can edit, which might reduce that gap; the session
refined it into a file written as the agent works and annotated by the verifier finding by finding,
rather than rewritten. The proposal waits for a real session whose returned report could not be
acted on without redoing the work.

## Details

### What

The owner's report: the weak point of dispatched work is less the judgement of the agent or of its
verifier than the completeness of the report, since it is often written in one pass at the end; a
session that verifies the report itself has a good chance to fill a gap in it, and a report file
an agent writes, which a verifier can edit, might narrow that gap. The owner has not read such
reports and cannot say for sure. The shape the session refined from it:

- the agent writes its report file as it works, not once at the end;
- a verifier annotates each finding in that file, rather than rewriting the report;
- the verifier's brief carries the original brief, so it can see what was asked and is not
  answered.

What exists: a reviewer already writes its report whole to a path its brief names, through the
shell, per decision “reviewer-writes-its-report” and
decision “report-written-through-the-shell”, since the harness can refuse a subagent's
`Write` of a file named `report.md`; an audit's report step returns its report as text only where
the harness refuses that write, per decision “refused-report-returned-as-text”. Any
report file written as the agent works meets the same refusal, so it is written through the shell
or with `Edit`.

How it differs from the two entries on reports:

- `issue@orchestration@a-review-run-by-a-workflow-keeps-no-report-in-the-transcript` is about where
  a report reaches, the script of a workflow rather than the session's transcript; this entry is
  about when the report is written and who completes it.
- `issue@query@a-searcher-fills-its-report-by-a-script-of-its-own` is about how a searcher fills
  the lines `klarch worklist --out` wrote for it, a mechanical task; this entry is about a report
  whose content the agent decides.

A case near the trigger, which does not meet it: in the branch on committed transcripts,
2026-11-16, the repairer of a re-review returned one item in part, and its report was lost to a
container restart before the session read it; the session checked the tree, not a report, and
missed the gap. No returned report was shown incomplete, so the trigger's report is not named; a
report file written as the agent works would have survived the restart, a property of the shape
this entry holds that its summary does not name.

Three cases near the trigger, which do not meet its mechanism, a report that omits what its agent
established. Each is work claimed whose result the session or a verifier did not find, caught by a
verification decision “at-least-one-independent-verification” counts:

- in 2026-12-06-knowledge-architect-history-slice-1-klarch-workflow, a repairer claimed two mutations caught and kept no recorded check, which
  skill “knowledge-architect-development / discriminating-tests” asks of every claim; a re-reviewer's
  question caught it, and the session ran both again before pushing. The file counts it as a caught
  slip: the evidence missing was the recorded check, which a report file holds only where the agent
  records one;
- in 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow, the first
  repairer of the plan reviews returned an account its verifier found incomplete, two repairs
  incomplete and one false premise added, and was sent 11 items for a second round;
- in 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow, an implementer reported a
  quotation updated that it had not updated, and the next review found it.

The shape does not bring back `rejected@methodology@ledger-written-during-discussion`: that entry
refused a file of the whole discussion's state, which an agent must update every round and whose
only corroborant is the conversation. A report file here is written by one agent for its own piece,
and the verifier's annotation corroborates it from outside the writing agent. That is less than the
entry's survey found in the agent systems it read, a state corroborated against something outside
the model, such as git: a verifier is another instance of the model.

### Why it matters

A report that omits what its agent established makes the session redo the work, or act on a
conclusion whose evidence it does not hold, which costs the session the reading the dispatch was to
spare it. No real session has shown such a report yet, so an instruction now would predict a
behaviour, which decision “behaviour-additions-need-real-use” refuses.

### Trigger

An intake of a retrospective file that names a dispatched agent's report the session could not act
on without redoing the work, because the report omits something its agent established; a report
whose claim lacks evidence the agent never took, such as a mutation claimed caught with no check
recorded, is not one, since no report file holds what was never taken: that intake is the occasion that designs the report file, from the
brief and the report it names.
