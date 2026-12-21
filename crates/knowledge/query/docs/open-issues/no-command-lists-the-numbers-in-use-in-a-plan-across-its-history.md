---
kind: opportunity
---
# No command lists the item and label numbers in use in a plan

Numbered questions help a contributor find the exchange behind a
choice. Reusing a number can make that search ambiguous. The older
workflow also required sequences for plan items and labels.

## Earlier observations

- The instance, from before slices were kept under harvested/: a session in rootpoint found the
  next argument number, the next criterion id and the next numbers of five label prefixes by
  searching `git log -p` over the milestone's directory.
  Reported in that session's retrospective, analysed at the intake of 2026-10-24. `cargo klarch
  --help` lists no such command.
- A further instance, in this repository's port of the gates to Windows and macOS: the session's
  questions to the owner took `Q1` and `Q2` more than once, for different items, across messages
  of the design discussion that all reached the plan's record, per the standing answers of the
  retrospective file 2026-11-25-knowledge-architect-windows-and-macos-gates-klarch-workflow. The
  labels were given in the conversation before the plan document existed, so a command over the
  plan's files would list them only once its transcript is committed.
- A further instance: 2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow,
  v0.10.0-424-g863ad964, names under session guidance Q1 to Q3 reused beside D15 to D17 in a
  milestone whose record already held Q1 and Q2; the self-consistency review caught it before the
  merge.
- A further instance, in ventus: 2026-12-04-ventus-shared-service-rescope-klarch-workflow, version
  0.11.0, names under session guidance a label number reused, caught before the merge.

## Why it matters

When a discussion reuses the same label for two questions, a later
reader can attribute the owner's answer to the wrong one. Looking only
at the active plan can miss a number used in material since removed.
A list of earlier uses would help a contributor choose a fresh number.

## Leads

Compare searching by hand with listing the highest number used for
each prefix. A check for duplicates in the current plan answers a
different question. Neither operation over the current files can see
questions that exist only in the conversation. Establish which record
would need to be available before deciding whether a tool would help.
