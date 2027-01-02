# Check design: Commit messages

Commit messages are part of what a later contributor reads to understand the
project. They cite designs, close issues and explain why something changed. A
document can be corrected when a citation breaks. A message usually cannot, once
others have built on the commit. This area explains what we check about messages
and about the files they come with, and when.

Two commands divide the work. `check` examines the project as it stands. `commits`
examines the messages of one or more commits, and the files of the newest. A project decides which
history it wants to hold to the checks. This repository's own choice is explained
in `design@xtask@checking-contribution-history`.

## Which version of the project does a commit message describe? `subject:a-commit-message-is-a-document`

A message written months ago says that a change follows a certain design. The
design has since been renamed. Checked against today's files, the message looks
wrong, although a reader who opens that commit finds exactly what it cites. In the
other direction, a message could cite something that was only added months later and appear
to be correct.

### Read the tree the commit recorded

`commits` judges each message against the project stored in the same commit. Two other
trees can resolve a citation, `design@check@a-message-may-cite-what-its-commit-removes-or-a-later-one-adds`. The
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
`design@check@only-the-newest-files-are-judged` explains. Git's ignore rules
come from the working directory, because Git offers no way to ask which files an
earlier commit ignored. If those rules have changed, a path that was exempt can be
reported now, and one that was not can be passed over. Consider this first when an
old commit fails on a path to a build product.

## How can a message name what its commit removes? `subject:a-message-may-cite-what-its-commit-removes-or-a-later-one-adds`

A commit repairs a defect, deletes the issue and says in its message which issue it
closes. In the tree it records, the issue no longer exists. Checking that tree alone
would reject the most useful citation in the message.

### Accept a target from before or after the change

A message describes a transition, so its citations may point to either side of it. A
reference is reported only if neither the commit nor its first parent nor the newest commit
judged can resolve it. They may fail for different reasons, such as an unknown component in one and a
missing subject in another. The reader cannot follow it in any case, so the
comparison uses the place in the message and ignores the wording of the errors.

The newest commit counts because a branch can bring its code first and the design that explains it
afterwards, `design@methodology@one-commit-for-the-records`. The message of the code may then name a design that
arrives a few commits later. Whoever reads main finds both.

The allowance for what is gone covers one step. A later commit that mentions the closed issue is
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
is asked to use the full form. If the tree of the commit or its parent's gives the words a meaning, the advice
applies. The newest commit does not count here, since the author may not have known the entry yet.

### When there is no usable parent

The first commit of a repository has none, and one that adopts these tools has a parent
without a project. A parent whose manifest cannot be interpreted counts as none too,
because nothing after the manifest was read. The message is then judged against the other
trees, and may be reported for an issue it rightly closed. The same happens to the commit's own
tree, for which the newest one stands in.

A tree with another defect, such as one document that is not UTF-8, still resolves what the rest of it defines. That can only make more
citations resolve. The first version of December 2026 dropped such a tree, and one message then failed or passed depending on where the range
began. An extension is not asked to work on such a tree, so it judges the message against the newest files.

If a tree could not be read in full, and a citation does not resolve or an extension refuses the message, the line of the commit names that tree, and why. The
finding alone would send the author to correct a message that may be right. The unread
tree is no finding of its own, because the first commit of a branch that upgrades the
checker usually has such a parent. Every such branch would fail.

If Git cannot list the parent's tree or say which of its paths are ignored, the run stops with its reason, per
`design@git@failed-git-is-an-error`. A damaged repository that lost only the contents of a
file in the parent goes unnoticed here, and a citation of what that file defined is
reported.

### Crossing into the present form of records

The commit that upgrades a project replaces the records its parent held in older forms. The
parent is read by today's rules, so an old entry defines nothing there. A message that
cites one is reported, as is a citation of a decision written in the old layout.
If the parent's manifest is not valid today, the parent counts as none. The changelog therefore
asks for a message in plain words. `design@model@no-mode-lets-old-records-pass` tells what we tried.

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

## Which files does a check of a branch look at? `subject:only-the-newest-files-are-judged`

A branch brings a program in two commits and then, in a third, the design that explains it. A comment in the first cites that
design. Until December 2026 `commits` judged the files of every commit and refused the first one, although whoever reads main
finds the comment and the design together. Projects had to rearrange such a branch or squash it.

### Judge every message, and the files at the end

| | Which commits | Why |
| --- | --- | --- |
| Messages | All of the range | Nobody can correct one once it is on main. In a project whose messages quote an external source, an extension checks the quotation. |
| Files | The newest | They are what the branch brings. The files in between are gone from main, and a later commit can correct them. |
| Files that belong to one machine | All | Every clone receives them with the history, even if the next commit removes them. See `design@check@files-of-one-machine-stay-out-of-commits`. |

On 25 December 2026 we split each of nine merges of a project into code and records. Eight or seven of them failed at the first of the two commits,
depending on the order, and all nine passed as a whole. See `design@methodology@one-commit-for-the-records`.

The owner had doubted the check of old files before. It came from Thaum, where they found it "much more useful, as there it was also checking that verbatim
citations were correct". That holds for its messages still, and for the files at the end of the branch. Elsewhere they found on 17 December 2026 that passing it "is never very valuable, it is not a very good ground of
"correctness"", and on 25 December that it "might be one rigid requirement that prevents producing a better shape".

### What we give up

A broken citation in the middle of a branch goes unnoticed if the end repairs it. Someone who opens the old commit can meet
it. So can a lookup run in a checkout of that commit, which then warns. A quotation that an extension checks in documents is
checked at the end alone, and so is a commit identifier that a document cites.

An extension that meets something it cannot read has to refuse to prepare, or complain about the message. If it leaves the complaint to its check of the files, nobody hears
it for an earlier commit, and the message passes unexamined.

We keep no option for judging the files of each commit. We know of no project that would still need it, and `git rebase -x 'klarch check' <base>` does it for
someone who does. It stops at the first commit that fails, with the rebase under way. Commits from before an upgrade fail it too, since `check`
compares the version a manifest names and the installed handbook.

### The newest commit is the last of the range

Every range is treated in the same way, whatever is checked out. A pre-push hook may examine a branch that nobody has
checked out, so no earlier `check` can be assumed to have covered its files. Without a range the newest commit is HEAD. The report
says beside the newest commit that its files passed, since a bare "passed" would mean two different things in one list.

A range can end at several commits. `git diff main...HEAD` has made three dots familiar, and as a range of commits they also list what main gained since the
branch left it. The last one can then be main's, and the files of the branch would pass unread. We refuse such a range. Judging each of its ends
would be possible, and nobody has asked for it.

If its record cannot be read far enough to know what it defines, no message is judged, and the report says so for each commit. Refusing
their citations would blame the messages for a problem in the documents.

### An upgrade no longer has to come first

The checker you run judges the whole branch. A branch that upgrades it holds older files that the new one may refuse, and even a
manifest it cannot read. Earlier files are not judged, so these fail nothing. The messages are held to today's rules for messages, which
change seldom.

A manifest names the checker version it expects, and a command normally refuses to
run with another. `commits` requires the setting to be present and ignores its value, or a branch that moves the pin could not be judged before the
move is checked out. See `design@check@installed-binary-version-check` for the current tree.

## Which extension checks make sense for an earlier commit? `subject:extension-leaves-out-checks-not-about-the-tree`

An extension may verify that a directory of downloaded source material is complete on
this machine. The answer says nothing about a commit, and an old one could fail because of a file deleted this
morning.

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
follows it and finds the evidence. Then the branch is rebased, by its author or by the
hosting service that merges it, and every commit receives a new identifier. The citation
now leads to a commit that a fresh clone does not contain. Nobody did anything wrong at the
moment it could still have been noticed.

The loss can be predicted. While the branch exists, Git can say which commits belong to
it. `commits` reports such citations in every message and in the documents of the newest
commit. Name the commit by its subject. Identifiers of commits already on the main branch
remain valid.

`git revert` writes the identifier of the reverted commit into the message. If that commit
belongs to the branch, take the line out. The subject of the revert names it already.

### No option turns it off

Whoever writes such a citation cannot know whether the identifier will last. Until the merge
an author may still amend a commit, gather the commits of records or move the branch onto a
base that has moved. Each of these replaces commits, even where the host would keep them. The
owner reports that agents always forget this.

An option that is on unless a project turns it off looks kinder, since nobody would have
to change anything. Its only use would be to allow this mistake, and everyone who reads the
manifest would have to learn what it does. If it were off unless asked for, the projects
that need it would not know of it.

### What that costs

- **A branch that is in shape and up to date keeps its identifiers** if it is integrated by
  fast-forward, as our methods propose to a project without a host, or with a merge commit. Its
  author has to name the commit by subject all the same.
- **Some branches are kept for good**, such as a trial that nobody will merge or rebase. An
  identifier in its documents would last there, and the reason in the finding does not hold. Name
  the branch with the subject of the commit, or a tag.
- **A project that never rewrites any branch** would pay this every time. We know of none, and
  design for `assumption@linear-development-history`. If one turns up, reconsider this.

### Compare with the whole branch even when checking one commit

The author normally checks one commit at a time. Looking only for identifiers within the
range under examination would then find nothing, and the citation would surface when the
whole branch is examined, perhaps after others have built on it. So the comparison covers
every commit up to the newest one examined that the base does not have.

The project names that base in its manifest. See
`design@knowledge-architect@the-branch-base-is-one-project-key`. On the main branch itself
the base has every commit, and nothing is refused.

If the local copy of the base is out of date, commits that were already integrated still
look like part of the branch. The finding names the base and suggests fetching it.

### If the branch is unknown, go on and say so

| Situation | What `commits` does |
| --- | --- |
| The manifest declares no base | It judges the rest, and says that this was not checked |
| This clone has no commit that the declared base names, as in a CI checkout of one commit | The same |
| The clone is shallow and may lack commits of the branch | The same |
| The base and the commit share no history | The same |
| One of the last three, with a base given by `--base` | It refuses the run |

An empty list of branch commits would approve every citation without a word. Refusing the
run is the safer way to avoid that, and it would take all the other findings with it. Someone who
checks the commit they just made would be stopped by the state of their clone. Whoever
passes `--base` asks for this comparison, so a name that is mistyped there should not pass.

The output gives the reason with its repair, and the last line of a pass names what was
left out, per `design@check@meaning-of-a-pass`. A gate that shows nothing of a check that passed hides both.
So the gate that we recommend passes the base that it compares with as `--base`, per
`design@gates@a-project-holds-its-gate-list`. It works without a declared base then, and it fails if it
cannot tell which commits belong to the branch.

In a shallow clone a common commit is not enough to know the branch. If the branch merged its
base, the clone can hold that commit and lack those from before the merge, per `grounding@version-control@shallow-clones`.

### What counts as a citation?

Any word of 7 to 64 lowercase hexadecimal digits that begins the identifier of a branch
commit is reported, wherever it appears in the text, including Rust code. This is the
form in which Git prints identifiers. A word from another context can match by
coincidence, which is unlikely at seven digits.

The search needs only the manifest and the text. It still runs when problems in the
documents prevent the message from being judged, so the author learns of both at once. The newest
manifest names the base, since the merge rewrites the whole branch.

### What it cannot find

- **A commit that was replaced before it was cited.** It is no longer on the branch. In a message,
  `design@check@lost-commits-in-messages` can still notice it.
- A file outside the walk is not read. Archived discussions and the reports in a plan's
  material may legitimately quote identifiers as they were. Changelogs are read like any document.
- A project that skips `commits` gets no warning from `check`.

- `relies-on` `assumption@linear-development-history`
  A project that never rewrites a branch would be refused citations that last.
- `relies-on` `design@check@a-commit-message-is-a-document`
- `relies-on` `design@history@range-and-base`
- `relies-on` `design@knowledge-architect@the-branch-base-is-one-project-key`
- `relies-on` `design@knowledge-architect@no-history-beyond-the-branch`

## Can we notice a commit that is already gone? `subject:lost-commits-in-messages`

Someone amends the newest commit after a review. The next message says which range was reviewed, and
gives the old identifier as its end. Two messages on the main branches of projects that use our tools, of
October and December 2026, name such a commit. In one of these projects the search for commits of the branch was on, and it passed,
since the old commit was no longer on the branch.

### Sometimes, and that is all we ask of it

The clone where the commit was replaced still holds it for a while, per `grounding@version-control@when-an-unreferenced-commit-goes`. So `commits` looks up
each word in a message that could be an identifier. If it names a commit that no branch, no remote-tracking branch, no
tag and not the newest commit judged leads to, that is a finding. Other refs do not count, such as a stash or the backup that
`klarch history` keeps, since nobody else receives them.

It guarantees nothing. It helps to find some identifiers that will soon name nothing, on the
machine of whoever wrote them, while an amend still repairs the message. A pass does not mention this search. By `principle@answers-show-their-limits` it names what was left out, and here that would be
a warning under every pass, about a search that is never complete. The help of the command says it once.

A message that names a lost commit on purpose is refused too. Say in words what the commit was, since nobody else could look it up.

| What escapes it | Why |
| --- | --- |
| Any lost commit, in a fresh clone such as the one of CI | The clone never had it |
| One that Git has deleted | The word looks like that of another project, which a message may cite |
| One that you amended or rebased after pushing it, until you push again | The remote-tracking branch still leads to the old commit. This is the commonest miss, since our guide asks to push early and to run `commits` before the push |
| One that another branch still holds | It is lost only when that branch moves or goes |
| Any lost commit, in a shallow clone | The clone may keep a commit of the main branch and not see that the branch leads to it. So we do not search there |
| One that a document cites | See below |

It can also be wrong. If you fetch another project by its URL, as `git subtree` does, no branch of your clone leads to its commits, and a message that
rightly names one is refused. The finding says to add that project as a remote and fetch it, so that a remote-tracking branch leads there. We know of nobody who met this, and trying to recognise the
case would be the growth described below.

So two clones can disagree about the same message, and a finding can disappear by itself. That is acceptable here,
because each finding helps whoever gets it, and nobody is told that the others have been found.

### Do not try to make it reliable

No clone can tell which commits a branch once held. The owner reports that an earlier attempt at such a check was dropped, because it was
growing into trying to enforce more than it could. They want this one only with its limits stated. Before you close one of the gaps above, for example by reading the reflog or asking
the remote, consider that the next gap remains.

### Why not in documents?

A message is judged until the merge, while its author can still repair it. A document is judged again with every
newest commit, so one old identifier would stop whoever works next, and only in some clones.

### What does it cost?

A message without such a word costs nothing. For the others, Git looks up the words, and asks for each commit found
whether the newest one descends from it, and if not, which branch or tag leads to it. The Git calls took about 15 ms together for a message with one on
1 January 2027, in this repository. This looks further back than the branch, which `design@knowledge-architect@no-history-beyond-the-branch` allows for this case.

- `relies-on` `grounding@version-control@when-an-unreferenced-commit-goes`
- `relies-on` `design@check@a-commit-message-is-a-document`
- `relies-on` `design@knowledge-architect@no-history-beyond-the-branch`
