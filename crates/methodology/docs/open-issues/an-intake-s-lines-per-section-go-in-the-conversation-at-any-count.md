---
kind: design
---
# An intake's lines per section go in the conversation at any count

## Summary

Reconsider owner delivery at high volume using the observed 438 lines and current pending-outcomes list.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The intake skill gives the owner one line per section of its analyses in the conversation. At the
intake of forty files that made 438 lines, and the session wrote them to a file and gave its path
with a summary by outcome kind. Whether the conversation still serves the instruction's reason at
hundreds of lines is not measured, and every rival changes the words of a head.

## Details

### What

The instruction, skill “knowledge-architect-retrospective-intake / analysis-and-ruling”: "Then give
the owner the full path of each file, and in the conversation one line per section: its ids, its
kind of item d, the proposal in a few words, and who holds the outcome". Its reason is
decision “intake-outcome-authority”: "the summary in the conversation says of each line
who holds it, so that the owner sees every finding and its kind and can bring a fact, an argument
or an intent to any of them before the merge". The source holds no `%%` comment at that sentence.

Instances:

- the intake of forty files, 2026-11-07, W2 of its workflow file: 237 sections, 132 with an
  outcome and 105 pointers, 438 lines; the session wrote the lines to a file, gave its path, and
  gave a summary by outcome kind in the conversation. The file proposes the lines in the
  conversation, or in a file the session names where they exceed what a message holds, with a
  count per outcome kind in the message;
- the intake of forty-seven files, 2026-11-14, meets the same case: 307 sections, 172 with an
  outcome. The session generated the lines, about 400, into a file by a script; the harness could
  not deliver the file to the owner, since the session was on no project thread, so the lines were
  never shown (W4 of 2026-11-15-knowledge-architect-intake-forty-seven-files-klarch-workflow);
- the intake of twenty files, 2026-11-26, meets it again: 199 sections. The session wrote the lines
  to a file, gave its path, said it departed from the letter, and put only the nine owner items in
  the conversation; asked about the take-in items, the owner asked only for what functionality each
  would bring, less than the longer list held (W1 of
  2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow);
- the intake of seventy-nine files, 2026-12-07, meets it again: 830 sections, 197 with an outcome.
  The session put the 19 owner items in the conversation and kept the lines in the analyses; the
  owner reported not reading a file of that many outcome lines, and asked only for the count and
  the list of the items whose outcome is an action in the project, a record or a fix.

The suspected mechanism, in one sentence: a fixed place for the lines, chosen for a batch of a few
files, does not scale with the count of sections.

The rivals:

- the lines in a file the session names past a threshold, with a count per outcome kind in the
  conversation;
- the lines always in a file whose path the conversation gives, with the counts;
- no change: one long message.

A summary in place of the lines, with no file, is ruled out: the owner loses the path to each
section, which the head's reason needs. Not measured: whether a message of 438 lines reaches the
owner whole and readable in the harness.

Re-entry point: the branch of `issue@methodology@the-intake-analysis-s-sections-on-one-branch`,
which changes the same section of the skill and the intake heads; its design discussion under
skill “knowledge-architect-design”, since a file in place of the conversation contradicts the words
of decision “intake-outcome-authority”, per the backstop of skill “knowledge-architect-decision-recording / what-earns-a-head”.

### Why it matters

The head's reason is that the owner sees every finding before the merge, per
`goal@owner-direction-and-authority`. A message the owner cannot read whole defeats it as surely as a summary
does; a session that moves the lines to a file meanwhile acts against the skill's words. Until the
entry closes, an intake gives the lines in the conversation, as the sentence says.

### What would close it

The measurement of whether a message of several hundred lines reaches the owner whole and readable
in the harness, then a decision among the rivals, recorded in
decision “intake-outcome-authority” and the skill's sentence, or a ruling that the
sentence stands.
