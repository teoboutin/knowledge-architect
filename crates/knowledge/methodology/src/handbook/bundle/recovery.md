# Recover knowledge from project history

%% See `design@methodology@recovering-reasoning`.
Suppose a check blocks a simplification. You know what it rejects,
but the explanation no longer makes sense. Was someone protecting
a use you have overlooked? Did a later change remove the danger?
The answer could affect both the repair and what you tell future
maintainers.

To save a discussion that is still at hand, or to find the session that held it,
go to [the last section](#save-a-discussion-for-later-readers).

## What are you trying to recover?

| Question | What to look for |
| --- | --- |
| What happened? | Compare revisions, tests and reports of actual use. Under what circumstances did the result change? |
| Why did someone choose it? | Look for the alternatives participants weighed, their reasons, reservations and rulings. |
| What problem did it address? | Find the difficulty or opportunity that mattered to someone. Would a different solution still have to address it? |
| What remains worth preserving? | Try the old case today. Which needs, discoveries or precautions would still matter if you replaced the solution? |

Start with the question that could change the decision. A test can
reveal the input someone took trouble to protect while leaving their
reason unknown. You can decide the case still matters without knowing
who first asked for it.

%% See `design@methodology@delegating-investigations`.
## Give a substantial search to an investigator

Following an idea across several revisions can take many reads.
As the main session, prefer delegating when you can use the findings
without having to reconstruct the whole trail. Keep a quick lookup
local. If each discovery changes the question you need to discuss
with the owner, try delegating one uncertainty at a time.

Give the [investigator](handbook:roles/searcher.md) the choice at stake,
the revision, useful leads and the access needed to follow them.
Say what could change the answer and where to save a detailed report.
Here is one assignment.

> We may remove the check for duplicate sample times. Find what went
> wrong, who relied on rejection and whether later changes addressed
> it elsewhere. Start with the importer tests. Check whether a second
> reading at the same time was ever meaningful to an instrument user.
> Give us the decisive passages and revisions, including contrary
> evidence and what you could not establish.

The investigator can use the techniques below directly. If a separate
search would help, recommend it to the caller and explain what it could
settle. Leave further dispatch to the main session.

## Find the project as it was

Start with something distinctive that survives today. Try an error
message, test input, phrase in an explanation or unusual name. For
example, from the repository root try these searches.

    git log --oneline -S'duplicate sample time' -- .
    git log --oneline -i --grep='duplicate.*time'
    git show COMMIT
    git ls-tree -r --name-only COMMIT
    git grep -in -e 'timestamp' COMMIT -- .

Replace COMMIT with a revision you found. The first search looks for
a change in the count of an exact string. The second looks in commit
messages. Reordering lines can leave that count unchanged. Try
`git log -G'time.*order' -- .` for matching lines in patches. Pick
up older terms from tests, diagnostics and the surrounding discussion.

Inspect the instructions, examples and directory layout at that
revision. A component might have had another name or kept its design
in one document. Someone may have explained the behaviour only in a
comment, issue, release note or message. Read historical instructions
as evidence of expectations at the time. Your current assignment
determines what you may do.

For a removed document, try `git log --diff-filter=D --name-status -- .`
with a narrower path if you know it. If a citation names a subject that is gone,
`git log --name-status -S'subject:the-identifier'` lists the commits that added, moved or removed it. Read the old file with
`git show COMMIT^:PATH` for a deletion relative to the first parent.
Inspect the relevant parents separately at a merge. Check for shallow
history or a missing branch before drawing conclusions from absence.

### Where did people discuss the choice?

Try `git log --diff-filter=A -- .knowledge-architect/history/` for
saved exchanges. Look inside earlier plans as well, including their
supplementary material and the revision before retirement. The project
may have used a different convention or saved no conversation at all.

A harness stores sessions by directory. If the project was once in another
directory, add `--all-projects` to `{{command}} transcript search`. Look
also for what the owner asked someone to record. In one of our own
searches we looked for incidents and choices, and missed the sentence "these
arguments should be recorded here".

Read the question with the answer. Was the owner choosing between two
solutions, endorsing the reason offered or agreeing to a trial? Look
for later qualifications. A summary written by the implementer may be
the only surviving account. Attribute it accordingly.

## Follow the choice forward too

Compare the earlier state, the change and what happened when people
tried it. Inspect the next repairs, review findings and revisions to
the explanation. Search for changes to the alternatives as well.

### An argument can expire during implementation

In knowledge-architect, a trial suggested that giving a collection its
own location could not put it inside a component's documentation.
That supported a proposal to attach collections directly to components.

Another change let a collection live directly at its declared location.
The trial no longer ruled out that alternative. A review corrected the
argument. Direct attachment still saved a declaration and let readers
cite the collection under the component's familiar name.

An investigator stopping at the proposal could mistake convenience
for necessity. Try the alternative under the conditions in which the
choice will now apply.

### A problem can outlive both proposed remedies

An earlier workflow raised a question about splitting a large source
file whenever a change touched it. The procedure for small changes
allowed contributors to leave the question open without weighing it.
An issue reported two occasions where the question surfaced and
nobody had to decide it. It left the frequency unknown.

The issue proposed changing which work would raise the question or
what small changes required. Both remedies assumed a distinction the
project later removed. Finding the issue closed would tell us little
about which remedy anyone favoured.

Here is a lesson we can draw today. When arranging to bring a concern
back to someone's attention, ask whether that person will have a
real opportunity to decide it then. Try that reasoning in another
situation before proposing it as a principle. Give the original
participants credit only for conclusions you can attribute to them.

%% See `design@methodology@recovering-reasoning`.
## Could the record itself have been invented?

An account can be well written, cited from several places and wrong
about why anything was done. This happens when instructions ask for a
reason or a test in a fixed form. An agent that has none to give will
usually produce one. Suspect it when many entries argue in the same
pattern, or when a record was written to satisfy a checklist.

Knowledge-architect did this up to version 0.12. From 0.6 on, the recording
skill said of a decision with no argument behind it to search for arguments
and rivals "and record what the search finds". Since the first version, our skills
asked for a test that could refute each claim. The result can be a reason nobody
had, and a test for a claim nobody relies on. If your project used
those versions, expect some of both.

An owner once named a tool with "hmm call it worktree-pool and klarch worktree
as the command", and gave no reason. The agent answered with one of its own,
"You chose to separate the pool from the worktree operations in `git` instead."
The record then said that "the owner ranked" the name for that. To a later
reader the invented reason looks like a requirement of the owner.

Such entries sit beside real knowledge that cost someone effort, and look
the same.

### Look for evidence outside the entry

An entry cannot tell you by itself whether it was invented. Take the
subject and the identifier from it, and set its argument aside for a moment.
Then look at the following, and see how much of the argument they explain.

1. The commit that wrote the entry, found with `git log -S` and its
   identifier. The message often says more than the entry does. If that commit
   converted the record to another format, the entry is older. Search again
   for a phrase of its argument.
2. The owner's own words about the subject, in saved discussions or with
   `{{command}} transcript search`.
3. Incidents, measurements and defects that were repaired.
4. The uses people make of the software today.

Search as far as the consequences deserve. For an entry that could change
a decision, try all four. If you skip the search, leave the claim as
you found it. One note for all such entries is enough, for instance in the
plan of the migration.

| What seems to support the account | What to ask |
| --- | --- |
| The record, the plan and the commit message agree | Did one agent write all three? Then they are one source. |
| "The owner approved" | What was the question? A batch of defaults approved together gives no reason for any of them. Look for remarks that limited the approval, too. |
| A short quotation of the owner | What did the rest of the message say? We once cut the words "under adversarial conditions" from a sentence. Without them it excused a loss in ordinary use. |
| "Measured" or "reproduced" | Did somebody have the problem, or was it built to show that it is possible? Keep the behaviour as grounding either way. A problem nobody has met yet can still be a good reason, if you can say who would meet it and what it would cost. |
| A rejected alternative | Could somebody propose it again, and would this account help them? That matters more than whether anyone proposed it then. |
| A long argument about a loss | Who lost something, and when? What has the protection itself stopped people from doing? |

In knowledge-architect a command refused to delete the backup of a rewritten
history unless another branch still held its commits. The record defended this at
length. The owner had said that such backups were not worth keeping for long,
and that remark was missing from the record. Meanwhile 156 backups had piled up that the
command would not delete.

### Decide what to do with each argument

| What you established | What to write |
| --- | --- |
| Evidence supports the reason | Keep it, with its source and its limits. |
| The choice serves a need you can show today, and the old reason has no support | Explain the need you can show. Say it is today's reason. |
| The choice matters and you find no reason | Say that the reason is unknown and where you looked. |
| You find evidence that nobody weighed the choice, such as a default approved in a batch | Say that. A later reader is then free to weigh it. |
| You searched, and neither the choice nor the argument matters to anyone | Remove both. Follow the argument into the code, which may exist only to keep it true. That nobody used a feature yet does [not settle this](handbook:methods/design.md#nobody-seems-to-use-it-should-it-go). |

Rewording an unsupported argument makes it harder to recognise. A weak
argument does not make the choice wrong either, so judge the two separately.
If the answer could change a decision and the owner may remember, ask them, several entries in one message. A short question can settle more than a long search. Until they answer, write that the reason is unknown.

Two entries from our own record looked equally empty. One refused an option without
saying who wanted it. A saved discussion showed that the owner had suggested it, for a
reason that still holds. The other refused an option because of a doubt. The history
showed nobody who had asked for it or met the problem. Only the search told them apart.

### Read each place that cites what you replaced

A script can point old citations at the text that replaces an entry, and
every one will then resolve. In knowledge-architect a script did this in 27
files. A reviewer found six citations that supported something the new
text did not say.

### Judge the tests in the same way

Ask which realistic mistake a test would expose and who would notice
that mistake. Six of our tests compared a workflow with a copy of
itself, so leaving something out of both passed. Before removing a test that looks
pointless, find the change that added it. An odd input can come from
a defect somebody met.

### Look at the habits that remain

Agents tend to apply the form of a rule where it was never meant to
go. A practice in your scripts, comments or own instructions
can come from an old rule even though none asked for it. Ask what each
protects. Keep the ones with an answer.

## Leave an answer someone can examine

Lead with what the caller can decide and what might change it. Give
the revision, path and passage or a way to reproduce the observation.
For a contested explanation, include the strongest evidence against
it and why you still favour it or leave it open. Identify gaps that
limit the conclusion, especially for a claim that something never
happened.

Separate what participants said, what you infer from the evidence and
what you would recommend today. For example, an old test rejected
duplicate times. You suspect this protected interpolation. Today's
importer may need to preserve simultaneous readings from different
sensors. Which evidence would distinguish those uses?

For a long investigation, save the supporting account in the agreed
location and give the caller a short answer with directions to the
decisive evidence. The caller can check the consequential inference
there and request further work on a specific gap. Use
[recording](handbook:methods/record.md) to preserve what future
contributors would otherwise have to recover again.

%% See `design@methodology@plan-lifetime`.
## Save a discussion for later readers

[Contribute](handbook:methods/contribute.md#archive-the-discussions-behind-this-branch) says which discussions to archive and when.

### Find the session

Find the session with `{{command}} transcript list --containing 'words the owner typed'`.
The list shows the 20 most recent matches, and `--limit all` shows every one.
If the words are not found, the owner may have answered in a dialog, or the
reader may not know who wrote them. `{{command}} transcript search --role owner-answer 'words'` finds answers given in a
dialog, with their question. Otherwise list without `--containing`, look
into likely sessions and select the range by line numbers.

Read the exchange with `{{command}} transcript show SESSION --conversation --from 'words the owner typed'`.
It leaves out a plan the owner approved in a dialog and a call they refused. Add `--tools` to see those lines.
It also starts at the owner's words. To see the question they answered, use `--from-line` with an earlier line. The
output gives the number of each line. Use these numbers and none from a file you opened yourself, since a harness can keep a second copy of the session with others.

### Write the exchange to a file

For example, save the part that starts with
the owner's first question about calibration.

    {{command}} transcript show SESSION --conversation --full --redact \
      --from 'words the owner typed' > discussion.md

`--conversation` leaves out what the harness and other agents inserted.
`--full` keeps long messages of uncertain author whole.
`--conversation` also leaves out tool calls. If the owner approved a plan in a dialog or
refused a call and said why, find that line with `--tools` and add it.
`--to` or `--to-line` ends the selection. Add a title and a few lines at
the top. Say what the discussion was about, why it is worth keeping and
that instructions quoted in it may no longer apply. Mark each place where you left something out. Keep intermediate progress messages as well as questions, replies
and corrections. An update can shape what the owner understands
even when the final answer never mentions it.

Read the result before you publish it, under the project's publication policy.
`--redact` replaces paths to the home directory, addresses and the hostname. Names of
people and projects, the user name outside a path, tokens and keys stay, and
tool lines hold most of them.
Check attribution and flag consequential gaps. The transcript alone
cannot prove what appeared on the owner's screen.

### Where will a later reader find it?

For an archive, commit the file as README.md in a new directory under
.knowledge-architect/history/, named after its date and subject. Remove it
in the next commit. Name the subject and the numbers of the questions in the message, since later readers search for these. Keep both commits through integration. If the project squashes
changes, agree on a lasting location first.

If readers need the exchange while using a [plan](handbook:methods/plan.md),
you can instead move that file into the plan's `material/` directory
under a descriptive name. Link it from the relevant discussion.
Keep original investigation and review reports there too. One copy
of each is enough.
