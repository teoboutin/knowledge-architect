# Check design: Commit messages

Commit messages are part of what a later contributor reads to understand the
project. They cite designs, close issues and explain why something changed. A
document can be corrected when a citation breaks. A message usually cannot, once
others have built on the commit. This area explains what we check about messages
and about the trees they belong to, and when.

Two commands divide the work. `check` examines the project as it stands. `commits`
examines one or more commits, each as it was recorded. A project decides which
history it wants to hold to the checks. This repository's own choice is explained
in `design@xtask@checking-contribution-history`.

## Which version of the project does a commit message describe? `subject:a-commit-message-is-a-document`

A message written months ago says that a change follows a certain design. The
design has since been renamed. Checked against today's files, the message looks
wrong, although a reader who opens that commit finds exactly what it cites. In the
other direction, a message could cite something that was only added later and appear
to be correct.

### Read the tree the commit recorded

`commits` judges each message against the project stored in the same commit. The
manifest, the documents, the generated files and whatever an extension needs are
read from Git. Edits in the working directory have no influence.

A resolving citation tells a reader that its target existed when the message was
written. It does not show that the message is right about it. An extension can go
further where its subject allows. The practice began in Thaum, where such a check
can establish that a rule quoted in a message matched the rules of the time.

### What is checked in a message?

A message is parsed as Markdown, and references in it follow the same rules as in
documents. A path must name its anchor. Relative links are refused, since a message
has no place in the tree from which to follow them. A project can declare that some
files must hold no citations. That setting never applies to a message.

A message defines nothing. A heading written like a design subject is ordinary text
there, because readers look for subjects in the record.

The message is read exactly as Git stored it. Git may remove lines starting with
`#` while someone edits a message, and has finished by the time the commit exists.
A `#` line that survived is part of what readers see, so removing it again before
the check would hide text from it.

### Two answers still come from the present

The rules are those of the checker being run, as
`design@check@every-commit-judged-by-the-tip-checker` explains. Git's ignore rules
come from the working directory, because Git offers no way to ask which files an
earlier commit ignored. If those rules have changed, a path that was exempt can be
reported now, and one that was not can be passed over. Consider this first when an
old commit fails on a path to a build product.

## How can a message name what its commit removes? `subject:message-references-resolve-in-either-tree`

A commit repairs a defect, deletes the issue and says in its message which issue it
closes. In the tree it records, the issue no longer exists. Checking that tree alone
would reject the most useful citation in the message.

### Accept a target from before or after the change

A message describes a transition, so its citations may point to either side of it. A
reference is reported only if neither the commit nor its first parent can resolve
it. The two may fail for different reasons, such as an unknown component in one and a
missing subject in the other. The reader cannot follow it in either case, so the
comparison uses the place in the message and ignores the wording of the errors.

The allowance covers one step. A later commit that mentions the closed issue is
reported, because a reader at that point would no longer find it. Describe the issue
in words there.

A branch meets the same finding when main closed or renamed the entry first. Its
message was right when written, and after the rebase neither tree has the entry. This
happened on three branches in December 2026. Say in words what the entry was, and cite
what replaced it if something did. Citing the successor alone would claim that
the older commit had it in view. The finding could name the commit that removed the
entry. `commits` would have to read history before the branch for that, which
`design@knowledge-architect@no-history-beyond-the-branch` rules out.

Advice about how to write a reference works the other way around. A message can name
a deleted file by a bare path. The path means something in the parent, so the writer
is asked to use the full form. If either tree gives the words a meaning, the advice
applies.

### When there is no usable parent

The first commit of a repository has none, and one that adopts these tools has a parent
without a project. A parent whose manifest cannot be interpreted counts as none too,
because nothing after the manifest was read. The message is then judged against its own
tree, and may be reported for an issue it rightly closed.

If that happens, the line of the commit names the parent and why it could not be read. The
finding alone would send the author to correct a citation that may be right. The unread
parent is no finding of its own, because the first commit of a branch that upgrades the
checker usually has one. Every such branch would fail.

The parent is also named if Git refuses to say which of the paths its documents mention are
ignored. Git answers about the working tree, where a directory of the parent may have
become a symbolic link since. The parent may be sound, so this does not stop the run. See
`issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`.

If Git cannot list the parent's tree, the run stops with its reason, per
`design@git@failed-git-is-an-error`. A damaged repository that lost only the contents of a
file in the parent goes unnoticed here, and a citation of what that file defined is
reported.

### Crossing into the present form of records

The commit that upgrades a project replaces the records its parent held in older forms. The
parent is read by today's rules, so an old entry defines nothing there. A message that
cites one is reported, as is a citation of a decision written in the old layout.
If the parent's manifest is not valid today, the parent counts as none. The changelog therefore
asks for a message in plain words. `design@model@record-migration-window` tells what we tried.

- `relies-on` `design@check@a-commit-message-is-a-document`

## When should a message be checked? `subject:one-command-judges-messages-after-the-commit`

A message is cheapest to repair while its commit is the newest one and nobody else
has it. Checking before the commit exists sounds better still. We built that as a Git
hook and removed it.

### What went wrong before the commit existed

The hook had to guess which commit the message would follow. It compared the draft
with HEAD, which is right for a new commit. When someone amends or rewords, HEAD is
the commit being replaced. During a rebase the hook twice refused messages that were
correct, and the author had to bypass it.

It also had to be installed in every clone, and a clone without it gave no sign of
that. A check over the finished commits was needed anyway. Speed did not decide the
matter. The hook was the faster of the two when we compared them.

A command that checks and then commits would face the same guess about the parent, and
anyone could still run `git commit` directly.

### After each commit, look at that commit

Run `commits` with no range after committing. It judges HEAD. A finding can be
repaired by amending or, if the working directory holds other edits, with
`klarch history reword`, as
`design@knowledge-architect@git-typed-by-hand` explains.

Judging the whole branch by default would repeat work on every commit, with a cost
that grows with the branch. Judging only what has not been pushed needs an upstream
branch, which a new branch does not have. HEAD exists after any commit, and stands
for a single commit even after a merge. If examining a long branch became about as
fast as examining one commit, checking the branch each time would be the safer default.

### After rewriting, look at everything that changed

Rebasing can break a message nobody edited. The new base may already have closed the
issue it cites. Checking HEAD alone would miss an earlier message in the rewritten
part. Give `commits` a range for that, and before integrating if the project asks for
it. The gates we recommend to Rust projects include the range from the base.

`commits HEAD` keeps Git's meaning and examines every ancestor. It differs from giving
no range.

A shallow clone can contain only part of the range, and Git lists that part without an error. The run is
refused if the range reaches the end of the clone, per `grounding@version-control@shallow-clones`. A range without a start, as an empty variable in a script gives, is
refused too. Both used to pass on commits that nobody judged. An empty range such as `main..HEAD` on main is ordinary and passes.

### Keep the verdict connected to the next command

`cargo klarch check | tail && git commit` can commit after a failed check. In a shell
without `pipefail` the result of a pipeline is the result of its last command, here
`tail`. We tried refusing to write into a pipe and found that it could not help. The
refusal was displayed, `tail` succeeded and the commit still ran. Preserve the exit
status in the shell, or run the commands separately.

## Which rules should an old commit satisfy? `subject:every-commit-judged-by-the-tip-checker`

An adopting project pins one version of the checker and changes it occasionally.
Between two such changes, every commit was written under the same rules. Judging a
branch with the checker in use now therefore asks whether each commit was sound when
it was made. That is what makes checking a range useful, and it costs only one build.

### Report each commit on its own terms

Every commit in the range is judged in the same way, whatever is checked out. The last
one gets no exemption. A pre-push hook may examine a branch that nobody has checked
out, so no earlier `check` can be assumed to have covered its tip.

A commit fails if anything is reported about its tree, its message or a citation of a
commit that will not last, and the summary says which. If the record in its tree cannot be read far enough to know
what it defines, the message is left unjudged and the report says so. Refusing its
citations would blame the message for a problem in the documents.

Stopping at the first failure would point the author to the commit that introduced a
defect, before its consequences in later ones. We have not settled that question. See
`issue@check@commits-stops-at-the-first-failing-commit`.

### When the rules change within the branch

An upgrade breaks the premise. Earlier commits may contain something that was allowed
when they were written. They fail now if they contradict a new rule, and not merely
because there is one.

| A project could | What it costs |
| --- | --- |
| Put the upgrade and its repairs first on the branch | The history is rearranged, which is easy when upgrades are rare |
| Examine the ranges before and after the change separately, each with its own checker | Two runs, and someone has to know where the change happened |
| Build the checker of each commit | A build for every version involved |
| Leave the range unchecked and examine each commit when it is made | Nobody notices if that step was skipped |

The first suits most adopting projects. The checker's own repository changes the rules
together with its records and uses the last. Reordering sound commits there to satisfy
later rules could hide how a change developed. Whether every project should
check its intermediate commits by default is still open in
`issue@check@which-historical-checks-justify-their-cost`.

### Do not compare the version an old commit asked for

Each manifest names the checker version it expects, and a command normally refuses to
run with another. Applying this to old commits would make every upgrade fail the
commits before it, even when they satisfy the new rules. `commits` requires the setting
to be present and ignores its value. See
`design@check@installed-binary-version-check` for the current tree.

### Moving the checker's own source

A checker recognises the test data in its own source by the directories it was built
from. After those move, earlier commits have the same tests elsewhere, and their
examples are taken for real records. This affects projects that contain the checker or
an extension. See `issue@check@moved-checker-sources-in-history`.

## Which extension checks make sense for an earlier commit? `subject:extension-leaves-out-checks-not-about-the-tree`

An extension may verify that a directory of downloaded source material is complete on
this machine. Running that check for each commit of a branch would examine the same
directory every time. The answers would say nothing about the commits, and an old
commit could fail because of a file deleted this morning.

### Separate facts about the revision from facts about this machine

An extension is told why a tree is being examined. For a commit it should leave out any
check whose answer comes from the state of the machine, and keep those that depend on
the recorded files or the message. An archive that could be read from every commit
raises a similar question. If its contents bear on neither the tree nor the message,
reading it again for each commit is wasted work. The ordinary `check` remains the place
for both.

The checker cannot enforce this distinction. It does not know what an extension reads.
Someone adding a check can try it on an old commit after changing an untracked file. If
the verdict changes, the check belongs to `check` alone.

- `relies-on` `design@check@a-commit-message-is-a-document`

## Why does `check` never look at commits? `subject:check-reads-no-range-of-history`

Someone runs `check`, commits and runs it again. The files are the same, so the answer
should be too. If `check` also judged the last message or the branch, amending a message
could change the verdict on the project. Two people with identical files could get
different answers because their branches began in different places.

### Ask explicitly about the range

`check` therefore judges files. With `--staged` it judges the files Git is about to
record, as `design@check@staged-tree-source` explains. Questions about history have to be
asked through `commits`, which prints the range it examined.

A pass from `check` therefore says nothing about any message, nor about a citation of a
commit whose identifier is going to change. Only `commits` looks for those.

This separation also keeps the cost of an everyday check independent of the age of the
project. See `design@knowledge-architect@no-history-beyond-the-branch` for how far
`commits` may look.

- `relies-on` `design@knowledge-architect@no-history-beyond-the-branch`

## Why refuse a commit identifier that works today? `subject:branch-shas-are-refused`

An author cites an earlier commit of the same branch by its identifier. A reviewer
follows it and finds the evidence. Then the hosting service integrates the branch by
rebasing, and every commit receives a new identifier. The citation now leads to a commit
that a fresh clone does not contain. Nobody did anything wrong at the moment it could
still have been noticed.

The loss can be predicted. While the branch exists, Git can say which commits belong to
it. A project whose integration replaces commits turns on
`[commits] refuse-branch-shas`, and `commits` reports such citations in messages and in
the documents of each commit. Name the commit by its subject. Identifiers of commits
already on the main branch remain valid.

A project that integrates by fast-forward or with a merge commit keeps its identifiers
and does not need this. Rebasing the branch before integration still replaces them.

### Compare with the whole branch even when checking one commit

The author normally checks one commit at a time. Looking only for identifiers within the
range under examination would then find nothing, and the citation would surface when the
whole branch is examined, perhaps after others have built on it. An earlier version had
that hole. The comparison now covers every commit up to the newest one examined that
the base does not have.

The project names that base in its manifest. See
`design@knowledge-architect@the-branch-base-is-one-project-key`. Without a base we
cannot tell which commits are temporary, so turning on the option without one is
reported. A clone too shallow to contain the starting point is refused as well. An empty
list of branch commits would have approved every citation.

If the local copy of the base is out of date, commits that were already integrated still
look like part of the branch. The finding names the base and suggests fetching it.

### What counts as a citation?

Any word of 7 to 64 lowercase hexadecimal digits that begins the identifier of a branch
commit is reported, wherever it appears in the text, including Rust code. This is the
form in which Git prints identifiers. A word from another context can match by
coincidence, which is unlikely at seven digits.

The search needs only the manifest and the text. It still runs when problems in the
documents prevent the message from being judged, so the author learns of both at once.

### What it cannot find

- A commit that was rewritten earlier is no longer on the branch. No clone can be relied
  on to remember it.
- A file outside the walk is not read. Saved transcripts and reports in a plan's
  material may legitimately quote identifiers as they were.
- A project that skips `commits` gets no warning from `check`.

- `relies-on` `design@check@a-commit-message-is-a-document`
- `relies-on` `design@history@range-and-base`
- `relies-on` `design@knowledge-architect@the-branch-base-is-one-project-key`
- `relies-on` `design@knowledge-architect@no-history-beyond-the-branch`
