# Model design: the crate and its interface

Model reads a project's record so that several tools can work from one
interpretation of it. These subjects explain what a caller can conclude
from what Model returns, which decisions stay with the caller and how
facts particular to one project get in. For why the reader lives apart
from the checker, see `design@knowledge-architect@model-crate`. The files
that Model reads as sources are called the **walk**.

## Represent what the sources establish and preserve gaps `subject:what-the-model-represents`

A contributor lists the open issues of a component before planning work.
One of the files cannot be decoded. If the reader turns that file into an
empty document, the list looks shorter and nothing in it is wrong. The
contributor concludes that no issue stands in the way. The failed read has
become a statement about the project.

### Keep the gap beside whatever could be read

Record what went wrong next to the part it affects, so that a caller can
still find it. A file that cannot be read stays in the model as a document
without text that carries the reason. A row of the manifest that we refuse
is left out of the configuration and kept as a complaint. An id defined
twice keeps both definitions, since choosing one would depend on the order
in which files were read.

Two simpler treatments would lose something. Refusing to load a manifest
with one bad row would leave the contributor with a single failure and no
view of the others. Skipping the row in silence would look like
conformance.

An empty string beside a recorded failure is still easy to misuse. A
caller that prints the text without looking at the failure repeats the
original mistake. `issue@query@unreadable-input-disappears-from-lookup`
shows a lookup doing exactly that.

### Reading, judging and believing are separate steps

Model says what the documents declare and how the parts relate. Check says
whether that arrangement follows the rules. Whether a recorded claim is
true remains for people to examine. A stale generated page breaks a rule
while the sources behind it stay perfectly readable. Mixing the steps
would make a tool that only needs to read refuse a record for reasons that
have no effect on its answer.

The same spelling must identify the same thing in every project that uses
these tools, within the context its author declared. A reader who has
learned the citation form in one project can then use it in the next.

### One verdict should cover every exploration

A caller needs to know whether the record as a whole can support an answer
before relying on any part of it. `foundation` runs the first three phases
of `design@check@phases-gate-the-report` and either returns the structure
it accepted or names the phase that stopped. We want one function in this
crate to establish every condition for exploring the documentation,
without being told what the caller intends to look up. The reasoning is in
`design@knowledge@validity-for-exploration`.

- `relies-on` `principle@validate-before-exploration`

#### Passing the three phases leaves a missing target unnoticed `tag:implementation-gap`

After `foundation` succeeds, a caller can rely on readable sources, the
homes the project must have and unambiguous definitions, including those
of project-wide principles. A design can still declare that it relies on a
subject that does not exist. Check reports that in its last phase, and a
tool that uses Model alone learns nothing of it.

Some queries do not call `foundation` at all, so even a duplicate or
unreadable definition can go unmentioned. Run the checker before drawing a
conclusion from what a query leaves out. The work is described in
`issue@knowledge@validate-record-for-exploration`.

## What should Model expose to the other crates? `subject:model-facade`

Someone moves a type into a smaller file and every crate that named its
old module stops compiling. Nothing about the type changed. When the
module tree is the interface, each internal rearrangement reaches the
callers.

This happened to the checker before its interface was designed. The first
extension written against it named 13 of the 16 modules that were public,
and nothing said which of them were meant for use.

### Publish by use, in one file

`path@model@src/lib.rs` names every public item, either at its root or in
a module named for what a caller is doing, such as resolving a reference
or reading a changelog. Every module that holds an implementation is
private. A maintainer can move code freely, and someone reviewing a change
to the interface has one file to read.

Methods need separate attention. Exposing a type also exposes its public
methods, and the facade does not list them. Adding a method to `Manifest`
or `Model` can extend what an adopter's extension may call, since
`knowledge-architect` re-exports both.

The compiler warns about a public item that nobody outside can reach. It
stays silent when a module of the tree or everything in it is published
wholesale, because that makes every item reachable. A test in the same
file refuses those two forms.

### Expose an item when another crate needs it

Check, Query and the other tools each need parts of the model. Making a
helper public only so that an integration test can call it gives those
tools one more way to depend on the internal representation. Test an
internal distinction with a unit test inside Model. When it matters to a
caller, exercise it through the interface that caller uses. Small test
helpers are copied between crates for this reason.

The crate that moved out of the checker first published several constants
and functions that no other crate used, and one for the sake of a single
test. A review made them private again. The policy for the whole workspace
is in `design@knowledge-architect@this-repository-s-consumer-interface`.

## Model must stay usable without the checks `subject:no-check-below-the-model`

A tool that prints a design subject has no use for the rules on commit
messages or changelogs. If Model depended on code that judges documents,
every such tool would build all the rules and wait for them to compile. A
change to one rule could then break a reader that never applies it.

### What the dependency rule covers

Model depends on no crate that judges content, even indirectly. A test in
`path@testing@tests/dependency_rules.rs` inspects the dependencies of
Model and Query and fails when the checker appears among them. Development
dependencies are left out because they reach nobody who builds the tool.

The text of the shared methods stays outside for a related reason. The
first three phases read what the project wrote. Comparing generated pages
with the methods bundled in the executable is a judgement, so Check
depends on Methodology and Model does not.

### The rule says nothing about where validity belongs

A condition that every reader needs before trusting the record belongs in
Model even though it can fail and produce a finding. The rule keeps out
policies over a record that can already be understood. Someone moving a
check between the two crates should ask which readers would be misled
without it.

- `relies-on` `design@knowledge-architect@model-crate`

## Resolve a citation without deciding what its failure means `subject:resolver-outcome`

The checker, a lookup and a renderer can all meet a citation whose target
is missing. The checker reports a violation at a line. The lookup explains
to the person who typed the citation why it found nothing. A tool
producing a website might show the text without a link. If resolution
produced the checker's finding, the other two would have to take that
finding apart to learn what happened.

### Return the target or the cause

Each resolving function returns the thing named or the reason nothing is
named. The reason is a typed value. An unknown component differs from a
known component that holds no such entry, and each keeps the facts needed
to explain it. The caller decides whether that amounts to an error.

Use these functions wherever a tool follows a citation. Callers can then
apply different policies without quietly developing different ideas of
what a citation names.
`issue@query@show-answers-otherwise-than-the-check-on-some-references`
records where a lookup still differs.

### The caller supplies what was seen of the tree

Resolving a path takes knowledge of which files exist and which are
ignored. The functions receive those observations as arguments and read
nothing themselves. The answer is therefore about the tree the
observations came from. Combining documents from the index with a listing
of the working directory would give plausible answers about a tree that
never existed.

## A refusal needs its explanation even when no check ran `subject:cause-words-in-the-resolver`

Someone runs `generate` and is told to repair a changelog line “as the
check reports it”. They have not run the check. The message sends them to
a second command to learn what the first one already knew. An earlier
version of our writers did this.

### Keep the explanation with the condition it explains

A condition detected in Model comes with two texts, one for what is wrong
and one for what would repair it. Check places them in a finding, `show`
prints them after a failed lookup and a writer uses them when it refuses.
None of these has to depend on the checks for a sentence, which preserves
the separation in `design@knowledge-architect@model-crate`.

This reaches well beyond citations. It covers findings from the first
three phases, a changelog entry that has no place in the assembled file, a
line the changelog reader cannot interpret and a Cargo.toml it cannot use.
When adding a condition that both a check and a writer can meet, look here
before writing its message.

### Two copies drifted in what they knew

For a while the changelog check and the writer each held their own words
for an omitted entry. The writer also worked out the cause a second time,
separately from the rule that had omitted it. Two such computations can
disagree, and a contributor following the wrong explanation repairs
something that was never broken. Now the rule returns the cause and both
callers render the same value.

### Some wording depends on who is reading

A repair can be valid only in the document that contains the citation. For
example, a relative link serves inside a plan and nowhere else. Callers
that know the document pass it along and may receive a more precise
repair. A caller may also add what only it knows. The writers append an
instruction to run the command again, which would make no sense in a
report. For the repair a message should offer, see
`design@check@finding-names-the-repair`.

- `relies-on` `design@knowledge-architect@model-crate`
- `relies-on` `design@knowledge-architect@a-finding-is-an-enum-of-kinds`

## Say where a problem is without hiding facts in the path `subject:finding-source-is-data`

`commits` examines the same file at several revisions. A path and a line
cannot tell the reader which revision is wrong. The checker used to write
the commit into the field meant for the path. That read well on a
terminal, and any program using the result had to parse the label to
recover the file.

### A place is a file or a message, possibly in a commit

A source identifies a file or a commit message. It can carry the full
commit id and a region with a start and an end. A comment that never
closes spans many lines, and a commit message has no path at all. Both can
now be described directly. The path may name a file that does not exist,
because a missing file is often the problem.

No commit id means that the finding concerns the tree under examination.
Whoever judges several commits adds the id, so an extension's check can be
written once and used for the working tree and for history.

### Two details that affect comparison

- A column counts bytes from the start of the line and is present only when
  the producer knew it. An editor that counts characters must convert it.
- A path normally uses forward slashes on every system. When the file name
  itself is the problem, it is kept as Git listed it, which on Windows can
  include a backslash.

### A finding may have no place

Git can fail before any file is known. Such a finding has no source. If an
extension returns one while judging a commit message, `commits` attributes
it to the whole message. The same finding raised over the files of a
commit still loses its commit. An extension author can avoid that by
naming a file. See
`issue@check@a-placeless-finding-of-a-commit-s-tree-names-no-commit`.

- `relies-on` `design@knowledge-architect@a-finding-is-an-enum-of-kinds`

## Which observations must every reader of a working tree share? `subject:tree-inputs-gathered-here`

A citation names a build output that is absent from a clean checkout. The
checker accepts it because Git ignores that location. A query that never
asked Git about ignored paths would call the same citation broken. Both
tools read the same documents and still disagree.

### Gather once, then compute without further reads

`Gathered` surveys the tree and asks Git about ignored files on behalf of
every caller. The phases and the resolver work from those observations and
start no process of their own. Leaving the question about ignored files to
Check would have deprived Query of the answer, since Query does not link
Check. See `design@model@ignored-targets-are-not-asserted` for why absence
is accepted there.

Git answers for all candidate paths in one batch. Asking separately would
start a process for every citation in the project.

### Another tree needs its own observations

The index and a past commit have no working directory. Check builds the
equivalent observations from Git objects for them, as described in
`design@check@staged-tree-source`. The questions stay the same and only
the source of the answers changes.

### Return the indexes that were accepted

A successful run of the first three phases returns the table of
definitions it examined and the components and locations that own them.
Rebuilding either would repeat work and can give another result. A model
assembled from texts in memory carries no list of the tree's files, even
when the caller supplied a complete one to the phases.

The returned view borrows both the manifest and the model. Rust then
prevents anyone from changing the declarations while the view is in use.
It says nothing about later edits on disk.

- `relies-on` `design@model@ignored-targets-are-not-asserted`

## Let a project's extension contribute without teaching Model to call it `subject:contribution-is-data`

An extension can declare a directory that must exist and a file that it
generates. Model needs both before it reads any document, since a
generated file must stay out of the walk. Yet Query should be able to read
the project without depending on the interface through which extensions
run.

### Pass the result of asking

Check asks each extension what it declares and puts the answers in a plain
value. It holds the tables claimed, the complaints, the declared paths and
the generated files. Model records that value in the manifest and judges
it like any other declaration.

A trait in Model would also have kept Check out of Query. It would have
made the first phase run code supplied by a project. A test of a missing
table would then need a small extension written for the purpose. With a
value, the test states the case directly and can construct combinations
that no real extension produces.

The same division helps wherever a decision needs facts from an
interaction. Collect the facts first and let the decision be an ordinary
computation.

### Someone has to supply it, once and early

Record the contribution before building the model. Afterwards the
generated files have already been read as sources. Recording it twice adds
everything twice. Nothing in the types enforces this. A caller that
forgets reads a different project from the one the checker sees and can
even report a false pass. The command line does it for every command.
Another entry point has to take care of it. A verdict on the model is
likewise valid only for the contribution it was built with. The risk is
examined in
`issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`.

- `relies-on` `design@check@an-extension-plugs-in-through-phased-hooks`

## A table in the manifest must have a reader, and a reader must have its table `subject:an-extension-claims-its-manifest-tables`

A project keeps the settings of its own checks in a `[rules]` table. A
contributor runs plain `klarch`, which knows nothing of that table, and
sees a pass. They reasonably believe the rules were applied. A misspelt
table name has the same effect.

### Refuse a table nobody reads

An extension names the top-level tables it uses. Any other table that
Model does not know itself is a finding of the first phase. Plain `klarch`
run over the project above stops there and names `[rules]`, so the
contributor learns that they are using the wrong executable.

### Refuse to run an extension without its table

The opposite omission matters too. If a missing table meant that the
extension had nothing to do, deleting a few lines would disable a
project's checks while every run still passed. The executable decides
which extensions apply, and the manifest configures them. This follows
from `design@check@the-regime-has-no-opt-out`.

This has a consequence for history. `commits` reads each commit's own
manifest with the current executable. A commit made before the table was
added stops in its first phase. When introducing an extension on a branch,
add its table in the first commit of that branch. The same reasoning
applies to any change of the manifest's format, as in
`design@check@every-commit-judged-by-the-tip-checker`.

### Extensions share the names at the top level

A prefix such as `[extensions.rules]` would separate the names of
extensions from ours. The project's author would write a longer name and
gain little, because a table without an owner is reported either way. The
cost falls on an extension whose name we later need. When `[changelog]`
and `[history]` became built-in tables, any extension using those names
would have had to rename its own. Weigh that again if such collisions
become common.

- `relies-on` `design@check@the-regime-has-no-opt-out`

## Which project does a command belong to? `subject:the-manifest-walk-stops-at-what-it-cannot-read`

Commands are run from anywhere in a project. Model looks for the manifest
in the starting directory and then in each directory above it. What it
should do when it cannot look into one of them is less obvious.

### Not finding a manifest differs from being unable to look

Someone may run the history commands in a repository that has never used
this tool. Without a manifest there is no pinned version to honour, so
they proceed. If a directory on the way cannot be searched, a manifest may
still lie there. Treating that as absence would run the command inside a
project whose pinned version nobody checked. The search therefore stops
with the path and the reason, and callers can tell the two outcomes apart.
See
`design@cli@history-is-handed-over-where-no-manifest-of-the-repository-is-found`.

### Continue past what certainly holds no manifest

A starting path may be a file, may lie below one or may no longer exist.
The manifest's name can belong to a directory or to a symbolic link that
leads nowhere. None of these can hide a manifest, so the search continues
upwards. Stopping would refuse every command below a harmless broken link.

A link that we are denied permission to follow is different. Its target
could be a manifest, so it counts as a place we could not look.

### Start from an absolute path

The path `.` has no parents of its own. Searching upwards from it
literally would miss a manifest one directory above, and the caller would
be told that no project exists. The starting path is made absolute first,
without resolving symbolic links.

- `relies-on` `design@cli@history-is-handed-over-where-no-manifest-of-the-repository-is-found`

## Take what varies between projects from the project itself `subject:nothing-of-a-project-is-compiled-in`

A list of components inside the executable would be right for the project
that inspired it. Everyone else would be checked against somebody else's
layout. The first version of this checker grew inside one project, and
separating what belonged to that project was a large part of making the
tool useful to others.

### Prefer the declaration the project already maintains

The manifest declares the components, the additional registers and the
files left out of the walk. It also marks the root of the project. When
another file already holds a fact, read it there. The crates that need a
changelog are by default those that Cargo would publish, since a second
list beside every Cargo.toml would soon disagree with them. See
`design@model@changelog-crates-are-listed-or-published`.

A path that needs an exception is declared with its reason beside it. An
exception in the code would be invisible to the people it affects.

The arrangement also makes the tests more convincing. A small mock project
runs through the same code as a real one, with no case that recognises it.

### What the tool may know by itself

Sharing methods across projects takes some common conventions. Something
can be built in when it means the same in every project. It belongs in a
declaration when two sound projects could reasonably differ.

| Built in | Left to the project |
| --- | --- |
| What it means to be a component and which registers every component can carry | Which components exist and where |
| Plans live in docs/plans | Which plans exist |
| How a changelog entry is written, with classes that follow Cargo's versions | Which categories of change it distinguishes |
| Which agent harnesses are supported and how their files are read | Which of them the project uses |
| The initial text of a new project or component | The purpose of the project, which `init` leaves for its owner to state |

The tool also knows where its own source was compiled. That fact describes
the executable. It lets `design@check@a-foreign-build-is-refused` detect a
binary from another checkout and lets our own test material be read as
data under `design@check@checker-directories-are-compiled-in`.

### Testing a new convention

Try it on a project with a different layout, one that nobody had in mind
when proposing it. If that project would have to rearrange sound work to
satisfy the tool, look for a declaration instead. The fixed location of
plans imposes exactly this cost and has its own argument in
`design@model@plans-dir-fixed`. This is a local application of
`principle@declared-project-inputs` and serves `goal@accessible-adoption`.

- `relies-on` `principle@declared-project-inputs`
