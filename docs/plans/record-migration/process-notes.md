# What migrating our own record teaches

The owner wants better advice for projects that migrate, in particular on
recovering knowledge from history and on not trusting the current record.
Write here while it is fresh what helped, what misled us and what it cost.
Say how you noticed a mistake. The changelog of 0.13 draws its advice from this page.

A note is an observation from one project. Before turning it into advice, ask
whether another project has the same material. Ours has long design exchanges
and numbered questions, and most do not.

## Before starting

- **Find out what the old rules asked for.** Version 0.12 told agents to look
  for arguments when a decision had none, and to record what they found.
  Reading that sentence in the old recording skill changed how we read every
  argument written under it. We found it in one search, at the tag
  of the release.
- **Old rules shape tests as well as text.** The same release
  asked for a test of every claim, often with a recorded mutation. The three Git crates have 252 tests and 168
  comments that mention one. A test is then weak evidence that anyone ever had
  the problem.
- **Agreement between old documents can be one agent copying another.** A
  record, its commit message and its plan often share an author. We expect this
  to matter most when an investigator reports that history confirms a record.
- **Count what is left with the tool, not from an earlier document.** An issue
  of ours said 562 subjects. The command listed 294.

## Grouping components first

- **Ask what several components each learned alone.** Two of ours kept a page
  with the same title, drawn from the same manuals. A third had measured things
  and put the results inside design arguments. That overlap was easier to see
  than any shared design.
- **Moving the directories first was cheap.** Citations use component names, so
  none changed. What broke was paths in build files and three lists of paths in
  our tests. One of the lists built its paths from parts, so a search for the old
  path missed it and a test caught it.
- **A move can empty a test without failing it.** Two of ours had to be found by
  reading. One listed the crates directly under a directory, and had skipped
  the crates below `knowledge` since they moved. The other returned early
  when a file it compares with was absent. After a move, search for relative paths
  and directory listings in tests, and ask what each does when it finds nothing.

## The knowledge components, before this plan

What migration-report.md in `plan@plans@engineering-knowledge` already says, in
short:

- After redirecting a citation, read the argument at the place that cites.
  Several still resolved when the conclusion behind them had been reversed.
- Our question numbers and saved sessions located decisions. A project without
  them could try review discussions and commit messages.
- Trying the tools on a real old tree showed what a made-up sample did not.
