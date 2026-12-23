# What migrating our own record teaches

The owner wants better advice for projects that migrate, in particular on
recovering knowledge from history and on not trusting the current record.
Write here while it is fresh what helped, what misled us and what it cost.
Say how you noticed a mistake. The changelog of 0.13 draws its advice from this page.

A note is an observation from one project. Before turning it into advice, ask
whether another project has the same material. Ours has long design exchanges
and numbered questions, and most do not.

## Before starting

- **Ask what the migrated record is for before choosing how deep to go.** We first
  proposed to add headings and merge short subjects. That changed when the owner
  said they would test real work on it.
- **A passing check proves nothing here.** With "Placeholder" as the heading of
  all 294 subjects, everything passed.
- **Ask the people who lived with the old rules what those distorted.** The owner
  raised it. Our own first proposal took the recorded arguments as given.
- **Then find out what the old rules asked for.** One search at the tag of the
  release found the sentence in the recording skill that explains it. It
  changed how we read every argument written under it.
- **Look for the cause behind the examples.** We had found two rules that
  produced inventions. The owner named what they share, "the rigidity and
  overly procedural shape of our instructions", and added that agents generalise
  rigid rules to other parts of the project. That widens the search. A
  practice no rule ever asked for can come from the same source. It is now
  `principle@rules-serve-quality`.
- **Try the tools on the unfinished state, not only on the finished one.** We
  had checked that everything passes once all headings exist. Two readers
  tried it with the headings missing, and found that citations go unchecked and
  subjects cannot be opened until late.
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

- **Turning off a compatibility setting can empty a test as well.** When our mock
  projects left `legacy-records`, a test of old pointers still passed and checked
  nothing. A reader who broke the code on purpose found it.

## Costs so far

| Work | Time and size |
| --- | --- |
| Two reviews of the move and this plan | About four minutes each, 200,000 to 230,000 tokens each |

## The knowledge components, before this plan

What migration-report.md in `plan@plans@engineering-knowledge` already says, in
short:

- After redirecting a citation, read the argument at the place that cites.
  Several still resolved when the conclusion behind them had been reversed.
- Our question numbers and saved sessions located decisions. A project without
  them could try review discussions and commit messages.
- Trying the tools on a real old tree showed what a made-up sample did not.
