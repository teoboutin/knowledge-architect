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

## The first stage of the pilot

- **Ask who was sorry, and when.** That one question sorted most of the recorded
  arguments about losing work. Then ask where the protection stopped someone.
  A slot skipped for nothing and a backup nobody can delete are losses too.
- **"Measured" often means constructed.** The scripts beside our arguments were sound.
  They showed that Git behaves that way in a repository built for the purpose, and
  read like evidence that somebody had the problem. The behaviour went to grounding,
  and most of the arguments went away.
- **"The owner approved" often means a batch of defaults.** Look for a reason in
  their own words. The remarks that limit a rule can be missing from the record, since
  nobody writes a design for doing less.
- **Count what is there.** 156 backups that could not be deleted settled what several
  documents argued about.
- **Look at chains of repairs.** Three commits in a row that repair a guard suggest
  that the guard is too strict.
- **Follow a retired argument into the code.** Dropping one rule removed about 1,400
  lines, mostly tests. Two issues went with it.
- **Reopen a quotation before you shorten it.** We had cut the owner's sentence with an
  ellipsis and lost "under adversarial conditions". The short form would have
  excused a loss in ordinary use. The cut was already in the investigator's report.
- **Look at what the instructions still say.** The new design let an agent drop a
  backup, and the repository guide still forbade it two lines away.
- **Our own examples can depend on what you retire.** Two pages on how to organise a
  record used the retired subjects as their example.

## The second stage of the pilot

- **Ask who uses each thing before keeping its explanation.** Slot kinds had 28 uses
  in 837, the job count had been agreed away for another tool, and nobody had met the
  collision that a compatibility layer prevented. All three went. So did several
  guards and library functions copied from an earlier tool, with no caller here. We later learned that this question is not enough.
  For slot kinds the count was wrong as well. Agents were told about them until 17 December, and until then 19 of the 42 agents that built everything
  gave a kind. The 837 included all those whom no instruction mentioned them to.
  The option `--ci` had no use either, and the owner knew a purpose that no document gave. See
  `principle@non-use-is-not-uselessness`.
- **Code can exist to keep a text true.** A check on patch ids followed from a
  sentence that each commit keeps its change. The sentence sounded right, and the check
  stopped correct rebases. Try the tool beside plain Git on an ordinary case.
- **Look in every directory a project has lived in.** Harness transcripts are stored
  by directory. The project had been cloned under several names, and the first search
  missed most of the owner's words.
- **Group by what a reader asks.** Several subjects were one choice each, with a title nobody
  would look for. Tables of refusals say more than one subject per refusal.
- **Bulk edits reach places you did not think of.** A script that removed dangling reliances
  also removed one from a mock project that is broken on purpose. The full test suite
  found it. After such an edit, read the changes in tests and examples one by one.
- **Read what the owner asked to have recorded.** We searched for incidents and choices, and missed the
  sentence "these arguments should be recorded here". Search the exchanges for such requests first.
- **A redirected citation needs a reader.** The script moved 27 files' citations and all resolved. A reviewer
  found six that supported something the new text does not say.
- **A guard that is too strict can still hide a real case.** We removed several from `take` for good reasons. Two of them
  had also covered something nobody had written down.
- **Check the exit code of the test run.** We once counted lines that said
  `ok` and reported success while one test failed.

## The root, first stage

- **A test can protect a copy.** Six tests compared a workflow with a copy of itself. Leaving a crate out of both
  passed. Ask what has to agree with what, and compare those two.
- **Ask when an automatic step last did something.** The clean-up of caches had run 29 times, always green, and had
  missed every cache that mattered. Its result said nothing about its purpose.
- **An argument can grow around one incident.** One refused push had become a page. Looking at what happened
  the next two times shortened it to a paragraph.
- **Look for what the owner said against a choice.** The record defended our version scheme and our merge. The owner
  had doubts about the first and would prefer something else to the second. Neither was written down.
- **A shorter quotation can revive an old mistake.** We cut a policy to its strictest words. That very reading had misled an
  approval in November. Compare a shortened quotation with the full text and with why it was quoted.
- **Try the advice you write.** "Look at `git diff` first" sounded safe. Two readers staged a file, looked, saw nothing and lost it.
- **Keep an open question open.** Several texts closed with a ranking that nobody had made. "Nobody has weighed this"
  is shorter and true.

## All parts at once

- **Ask who does it differently before writing "we do".** The page on closed pipes said what all our commands do. Two of them do
  something else on purpose, and the old text knew it.
- **Quote the next sentence too.** The owner's remark against a criterion was followed by "is not wrong though". An investigator had
  copied both, and the first draft kept one.

- **Compare the record with the owner's exact sentence.** "The owner ranked" a name, said our record. The owner had written only which
  name to use, and the agent had answered with a reason of its own. The transcript showed all three within a minute.
- **Try advice about doubt on real entries.** Our first page on invented arguments made a reader call a choice unweighed that the
  owner had argued for.
- **When the work removes a cost, look for the new one.** We asked the owner about the removal of a setting with one cost in mind.
  The work avoided that one and brought another, and only a reviewer noticed that nobody had told them.
- **Follow a printed instruction in its order.** The first steps for a new project had the gates before the first commit, and
  the gates need one. Only running it showed that.

- **A trial must stop if it is not where it thinks.** Three agents had a script whose `klarch init` refused a scratch directory.
  The next Git commands then ran in the project around it. One made two branches and two worktrees there, and removed them. Start such a
  script with `set -e`, and give Git the directory with `-C`.
- **"No use" is not "no purpose".** Two investigators found no use of an option, and we proposed to drop it. The owner knew what it was for.

## Costs so far

| Work | Time and size |
| --- | --- |
| Two investigators for the first stage of the pilot | 8 to 10 minutes each, about 400,000 tokens each |
| Two readers of the first stage | 4 and 12 minutes, 240,000 and 210,000 tokens |
| Two reviews of the move and this plan | About four minutes each, 200,000 to 230,000 tokens each |

## The knowledge components, before this plan

What migration-report.md in `plan@plans@engineering-knowledge` already says, in
short:

- After redirecting a citation, read the argument at the place that cites.
  Several still resolved when the conclusion behind them had been reversed.
- Our question numbers and saved sessions located decisions. A project without
  them could try review discussions and commit messages.
- Trying the tools on a real old tree showed what a made-up sample did not.

## Putting the last parts together

- **A branch moved with `git reset` can undo what others merged.** An agent moved its branch to our new tip and kept its files from before. Its commit then
  removed three repairs that had just landed. The merge showed no conflict and every test passed, since the tests of those repairs went too. The number of tests
  had dropped from 1823 to 1813, which gave it away. Compare what a branch changes with the point where its files come from, and tell writers to
  rebase.
- **Two repairs of one problem.** One branch made the gates follow a setting of the manifest, and another wrote the branch name into the
  project's own code. Each was right alone. The conflict in one line showed it.
- **Run the whole suite in the situation you repair.** Git's documentation did not list every variable that a rebase passes on. Only the whole suite, run by a real
  rebase, showed the missing one.
