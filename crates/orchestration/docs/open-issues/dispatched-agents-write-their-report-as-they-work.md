---
kind: opportunity
---
# Could drafting a report during investigation reduce omissions?

A worker composing a single answer at the end of a long investigation
can omit evidence the caller would need to act on a conclusion.
The owner suggested developing a report in a file as work proceeds.
Consider what a second reader could add to it. Keep the evidence
distinct from that reader's assessment. See
`design@methodology@weighing-investigation-results`.

Native agents now write `report.md` themselves. Claude Code no longer refuses
that name, per `grounding@methodology@native-agent-definitions`. They still
write it at the end.

The proposal waits for a real session whose returned report could not be
acted on without redoing the work.

## Context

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

Managed operations now retain reports independently of scratch and
can collect supplements. This leaves a separate question about
information lost before the worker produces its report. An incremental
file could preserve details of a long investigation. It could also
duplicate what a transcript already supplies. Look for actual omissions
before recommending more writing.
