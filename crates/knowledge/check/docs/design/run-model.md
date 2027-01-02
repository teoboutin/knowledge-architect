# What a run checks and what its verdict means

A run first builds a model of the project's record and then applies a set of
checks to it. This area explains how those parts are separated, which rules a
project can set aside, what a finding should tell its reader and what a pass
allows someone to conclude. The order of the phases and the point at which a
report stops are explained in `design-area@check@run-phases`.

## How do we keep every check looking at the same project? `subject:model-then-checks`

Suppose each check opened the files it needed. One might read a document
before an editor saves it and another afterwards. One might skip an unreadable
file that another reports. Their findings would describe slightly different
projects, and no test of a single check would show it.

### Read once, then compute

One step gathers everything the checks will need from the tree. It reads the
documents, lists what exists and asks Git about ignored paths. A check receives
that material and returns findings. It opens no file and starts no process.

The same check can then judge the working tree, the staged tree or an old commit
without knowing which. A test can also hand it a small project assembled in
memory. If a new check needs a fact the model lacks, add the fact to what is
gathered.

### A check never repairs what it judges

A generated file could be verified by regenerating it in place and looking for a
difference. An interrupted run would leave the project changed, and replaying a
branch would need a clean-up after each commit. We render the expected text in
memory and compare. When `check --fix` writes, it does so between two complete
runs, per `design@check@fixes-after-a-full-check`.

### Extensions may depend on more than documents

A project's extension might verify that a downloaded corpus matches the version
it declares. No model of the documents contains that. The extension gathers such
state in a preparation step of its own, once per tree, and its checks then work
from what was gathered. See
`design@check@an-extension-plugs-in-through-phased-hooks`.

Preparation can be slow or need the network. It starts only once the first three
phases have found nothing. If a document cannot be read, the report stops there
in any case, and fetching a release first would delay the message without
changing it.

- `relies-on` `design@check@phases-gate-the-report`

## Why can't I run a single check? `subject:a-single-check-cannot-be-run-alone`

Someone repairing links may want to run only the link check. We offered this
once through an option named `--only` and removed it.

### A selection had to explain what it left out

A check is not confined to one phase. References, for instance, contribute
findings to two of them. A partial run that stopped early would have needed a
second account of which part of the selected check had been reached. Its pass
would also look like an ordinary pass to someone reading only the last line.

The people using the option were reviewers, on trees that had already passed.
The full run gave them the same answer. In Thaum it took 0.85 seconds, against
0.45 for references alone.

### The other benefit survived

Selecting a check that needed no external release avoided the network. Runs that
stop early now avoid it too, since extensions prepare late under
`design@check@model-then-checks`.

### What would bring it back

A full run that takes long enough to interrupt editing would reopen the
question. Measure first, since most of the time may go into building the model,
which a selection does not avoid.

## Why can't a project turn off a rule? `subject:no-switch-turns-off-a-rule`

A contributor blocked by a finding can often make it disappear cheaply if the
rule has a switch. They have one file in mind. The switch also silences the next
failure in an unrelated file. When the original file is deleted, nothing reminds
anyone to turn the rule back on.

### Leaving out a file differs from leaving out a rule

A manifest can exclude a file or a directory. The row says what is not checked,
and removing the file makes the row a finding under
`design@model@every-declared-path-is-checkable`. Setting aside a rule reaches
files that do not exist yet and never expires. A directory row reaches future
files too, which is a reason to keep it narrow.

There is therefore no general way to suppress a finding in a document that the
run reads. If a rule is wrong for a whole kind of document, change the rule or
the way that kind is recognised.

| What a project declares | Effect on the checks |
| --- | --- |
| An exclusion under `[walk]` | The files are not read, and the manifest shows it. |
| A register, a changelog table or a citation-free glob | New obligations on the documents read. A register can change which files are documents. |
| A list of worker harnesses, even an empty one | No check is relaxed. The handbook is still required under `design@check@handbook-must-match-its-sources-and-the-running-tool`. |

### Some exclusions belong to the layout

The walk skips plan material, archived discussion excerpts and material
directories at any depth in subject registers. Declaring such a register
can therefore take existing files out of the walk. A survey may preserve the
very mistake it reports, and correcting it would destroy the evidence. The plan
that uses the survey is checked. See `design@model@material-is-not-checked-and-defines-nothing`.

An exclusion can still remove more than its author intended. A row naming the
manifest or a component's README passes today, which
`issue@model@the-walk-may-exclude-a-file-the-model-requires` examines.

## What should a finding tell its reader? `subject:finding-names-the-repair`

A generated file is out of date. Someone may have edited it by hand. The checker
may have been upgraded, or a branch may have changed the generator. A finding
that says “this file was edited by hand” is wrong in two of these cases. It also
adds nothing, since the reader would run the same command in all three.

### Name the action

A finding exists so that someone can act on it. Say what to do. Name
a cause only when the right repair depends on it. A citation that
does not resolve is such a case. The kind may be misspelled, the component may be
unknown or the component may hold no such subject. Each calls for a different edit,
so the finding tells them apart.

To test a message, list the situations that can produce it and ask whether the
advice is right in every one.

### Warn where the action can destroy something

The three stale files above share a command, and the first could lose its only
copy of an edit. The advice for a handbook page therefore says to move direct
edits into the sources first. That warning holds whatever the cause, so it
needs no guess about what happened. See
`design@check@regeneration-discards-hand-edits`.

### A safe automatic repair is not the test

One could omit the cause only when `--fix` can do the repair. A file that is
stale in a commit already made shows why that is too narrow. The repair is an
edit of history, which `--fix` never performs, and it is the same whatever made
the file stale. How to rewrite history safely belongs to the project's own
instructions.

A finding is often the first thing a project adopting these tools reads from them,
which is why the wording matters for `goal@accessible-adoption`.

## Which changes can the checker determine without a judgement call? `subject:safe-fix-definition`

A citation points to a subject that no longer exists. The checker could replace
it with the closest name and the project would pass. The sentence might then
rest on an argument its author never read. Knowing that a text is wrong does not
settle what it should say.

### Both the place and the text must be settled

A repair is safe to make unasked when two questions have an answer already. May
the tool write there, and what exactly should it write? The declaration of a
generated file answers the first. The project's sources and the version of the
tool answer the second, down to the byte.

Giving a whole directory to the handbook generator also settles which pages to
remove, namely those that the current edition does not contain. A plausible file
name settles neither question, and an extension's request does not either.
`design@check@fix-scope` lists the repairs that are admitted and how a request
is compared with them.

Outside generated destinations a finding leaves the edit to the contributor,
however obvious the repair. Git's index and history are left alone too, since a fix cannot
know what someone means to commit. The separate command described in
`design@check@generate-staged-writes-only-the-index` writes to the index because its caller asked.
Doing the mechanical part for people serves
`goal@coherence-across-contributions` only while it stays mechanical.

### Safe does not mean that nothing can be lost

A contributor can edit a generated page directly, and those words may exist
nowhere else. Its replacement is fully determined and still destroys them. See
`design@check@regeneration-discards-hand-edits` for the warning given beforehand and
`issue@check@regeneration-can-delete-handbook-edits` for the open question.

Taking over a file that a project already wrote, such as its introduction, needs
a decision about who owns the text. Adoption handles that separately under
`design@cli@adoption-keeps-what-the-project-wrote`.

- `relies-on` `design@check@generated-files-are-pure`

## What if Git or Cargo fails during a check? `subject:failed-git-or-cargo-is-an-error`

A check asks Git which files the project contains. Git fails, perhaps because
the directory belongs to another user, and prints nothing on its standard
output. Read as a list, that output says that the project is empty. An empty
project has no broken citation, so the check would pass.

### Stop with the tool's own reason

A failed call stops the run whenever the verdict depends on its answer. So does
output that we cannot interpret. The message carries what Git or Cargo said,
which is usually what the reader needs to repair the cause. This is a different
outcome from a finding, since nothing has been learnt about the documents.

Cargo raises the same question. If a workspace cannot be read, its crates are
unknown. Treating them as absent would skip the changelog checks without a word.

### A caller may tolerate failure where no verdict rests on it

A command could use Git to improve a message and manage without it. Each reader
decides by asking what someone would conclude from the missing answer, and
says so in a comment beside the call. For example, `git_tracks` in
`path@check@src/commands/mod.rs` answers no when Git fails, and the project's
pin stays refused.

- `relies-on` `design@check@meaning-of-a-pass`

## What may the content of a generated file depend on? `subject:generated-files-are-pure`

A colleague clones the project and runs the checker. It recomputes each generated
file and compares. If the generator had included today's date or the name of the
machine, the file would be out of date for everyone but its author, and every
regeneration would create a change to commit.

### The project's files and the version of the tool

The same tree and the same version of the tool must give the same text on any
machine. The version matters because the tool carries part of the content. A
handbook page combines the project's additions with methods shipped in the
binary, so an upgrade can change it while the project's own sources stay the
same. Everyone working on a commit has to use the version that the project pins,
per `design@check@installed-binary-version-check`.

This also explains a puzzling result during development of the tool itself. Two
builds can declare one version and carry different methods. A page generated by
the first is then stale for the second.

### What this lets others rely on

The check can verify a file without writing it. A history rewrite can compute the
assembled changelog and the collections of principles for each new commit instead
of merging them. It leaves handbook pages as they were, because regenerating them
would put today's methods into an old commit, per
`design@check@history-gets-generated-files-from-the-checker`. Before adding an input to a
generator, ask whether both would still find it. A value taken from the clock,
the environment or the network would not be there.

Line endings are the one difference the comparison forgives, per
`design@check@generated-text-compared-without-line-endings`.

## What does a pass tell me? `subject:meaning-of-a-pass`

It tells you that the files the run read satisfy the rules that apply to them. The rules concern the structure of the project and its record, and
the verdict says so, since a bare `PASSED` can be read as a judgement of what the texts say. That of `commits` names the messages and the files of the newest commit, and says so if no commit was in range. If `commits` could not tell which commits belong to
the branch, its verdict also names what it left out, per `design@check@branch-shas-are-refused`. The words stand in the verdict
because whoever reads only the last line, or copies it into a commit message, still gets them. A line of its own above the verdict could be skipped.
Before relying on a pass, ask which files and which rules.

### Which files?

The run read the tree you selected, minus the exclusions. A file outside the walk
can still contain a broken citation, and an unusual suffix is enough to put it
there. If a file that belongs to the walk cannot be read, the run does not
pass, per `design@model@a-failed-parse-is-loud`. The summary gives the number of
files, and `design@model@git-supplies-the-walk` explains how they are selected.

### Which rules?

Those of the version you ran, with the options of the manifest. The summary
names the checks. Changelog rules apply only if the project declares its
changelogs, and an extension adds its own.

### What the checker cannot judge

A citation can resolve and support a false conclusion. A subject can have every
required heading and miss the reason a reader came for. A contributor may never
have written down the dependence that matters most. These need a reader who
examines the explanation and its evidence. A passing check clears away the
mechanical problems so that a reviewer can give attention to the others.
