---
kind: design
---
# Tripwires are one activity whose text is spread over the decision-recording and issue-tracking skills, with the admission test copied into five skills

## Summary

What a tripwire is, when a cause becomes one, how its entry is shaped, how it leaves its home, and
who may reword or remove it, are stated across two skills whose own activities are other: recording
a decision and tracking an issue. The admission test is a fragment that five skills and two agents
ship whole. Tripwires may be an activity of their own, whose text would be one skill loaded at the
moments that apply it: a premortem judged, a tripwire fired or met, a tripwire audited.

## Details

### What

Measured in the installed copies on the branch that added the shape of a change, with
`awk '/^## /{p=index($0,s)>0} p' s=<slug> <file> | wc -l`:

- `skill@knowledge-architect-decision-recording@ruled-tripwires`, 74 lines: who judges a
  premortem's causes and when, the admission test, the entry's shape and its horizon;
- `skill@knowledge-architect-issue-tracking@tripwire-entry`, 53 lines: the admission test again,
  the entry's shape, the decision it guards, its slug and its re-entry point;
- `skill@knowledge-architect-issue-tracking@movement-instruction`, 70 lines, whose first 32 are a
  tripwire's exits and the rest an issue's moves.

`grep -l "A cause becomes a tripwire only when all four conditions hold"` over `.claude/` lists the
admission test, `path@agent-skills@fragments/tripwire-admission.md`, in the decision-recording,
design, issue-tracking, planning and plan-execution skills, the decision-record reviewer and the
tripwire auditor. A session that records a decision with no premortem loads the decision-recording
skill's 74 lines it does not apply; a session that opens an issue loads the tripwire sections of
issue tracking.

Heads that place this text, each read against a move: `design@agent-skills@tripwire-recording-authority`,
`design@agent-skills@tripwire-stands-on-the-standard`, `design@agent-skills@tripwire-admission-test`,
`design@agent-skills@tripwire-horizon`, `design@agent-skills@doubt-keeps-the-cause` and
`design@agent-skills@session-removes-an-excluded-tripwire`; a new skill is decided under
`design@agent-skills@one-skill-per-activity`.

Suspected mechanism: the tripwire register was added beside issues, and its standard beside the
premortem, so each part landed in the skill whose act first met it.

The owner reported that tripwires are now rarely written, since the tripwire standard was defined,
while recording a decision and tracking an issue are frequent acts, so most sessions that load those
two skills never apply the tripwire text they carry.

### Why it matters

An instruction delivered in a skill whose act does not apply it costs every session that loads that
skill without the occasion, and a group split over two skills is a chance that a session applies one
part without the other, two kinds of cause of `design@agent-skills@root-cause-repair`. A move of text
between the skills of two activities, or a new skill, is a design decision, which the audit sends
to the owner.

### What would close it

A design discussion, under `skill@knowledge-architect-design`, that decides whether tripwires are an
activity of their own under `design@agent-skills@one-skill-per-activity`: either a skill is written,
the tripwire text moves into it and the heads above are rewritten, or the discussion records why the
text stays where it is, and this entry closes.

### Re-entry point

The design discussion of
`issue@agent-skills@bounded-work-has-no-skill-that-orders-its-activities`, which decides where a
premortem's outcomes are ruled, or the next pass of the agentic-workflow axis, whose lens L10 walks
the subject of tripwires across every text.
