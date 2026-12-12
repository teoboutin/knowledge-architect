# The knowledge-architect workflow

This project keeps its design record with knowledge-architect. Its documents are checked by
`cargo klarch check`: every reference between records resolves, every record has the shape its
register declares, and every generated listing is current. A register is one kind of record, such
as the design decisions or the issues, and its home is the file or the directory that stores its
entries; the two words stay apart because a rule can need both, as "a slug is defined in its
register's home". This primer is installed, and the project's root `CLAUDE.md` imports it. The
project's own rules are in its root `CLAUDE.md`, beside this primer, and add to it.

## Goals bind; decisions bind as a presumption `##goals-bind`

**The goals are the only statements assumed to come from the owner.** The project states them in
the goals home of its root, one heading per goal. A recorded decision was reviewed, but its review can
miss a detail or an implication, more often as the volume of agentic work grows. A decision binds
as a presumption, which a better argument may rebut, and reversing one is an ordinary move with a
procedure (`skill@knowledge-architect-decision-recording`). **When a decision conflicts with a goal,
the likely cause is that the owner missed the conflict: the goal prevails, and the conflict goes to
the owner.**

**A principle binds as a presumption stronger than a design head's, and below a goal.** A principle
is a decision whose argument states why every future design decision on its subject must follow
it; the project's root keeps them in its principles home, `register@principle`. **A head that
conflicts with a principle is presumed the defect**, unless its body argues the departure, citing
the principle: that the principle does not apply to its case, or that applying it gives a worse
shape on named grounds.

## A question goes to the authority that answers it `##question-authority`

What an external specification the project implements says is answered by its text. What the code
or a tool does is answered by a measurement. What follows from the goals and the recorded decisions
is answered by the argument from them. A question one of these answers is answered by the session,
with its source cited, and the owner is told, not asked.

**The owner answers what none of them settles**: a goal to set or change; a fact only the owner
holds, such as a plan or what the owner observed; a contradiction between the owner's
words, the goals and the record that no argument resolves; an action that cannot be undone; and a
fork, where two or more shapes meet every binding constraint and no fact defeats
either, so that choosing between them weighs a cost or a scope that no goal or decision ranks. A
cost alone makes no fork: a shape that fails a goal, or loses to a fact, is out, whatever it would
save. A question put to the owner names the authorities consulted and, for a fork, each surviving
shape and what it trades. **A default put to the owner is built, and the branch that builds it
merges once the owner has ruled on it**: the work goes on with no wait, and the owner rules before
the default reaches the main branch, at its merge at the latest. Which further actions a project
reserves to its owner, such as a merge, is the project's to state. **Where an installed instruction sends to the owner a question this
section gives the session, this section prevails**.

## The owner's word and its premise `##owner-word-premise`

**A word of the owner holds only as far as its premise.** A ruling given on a premise, stated by
the owner or supplied by the session, does not rule on the case where that premise is false. A
premise the session supplied is the session's to check before the owner rules on it.

**An answer of the owner on a reading or a fact gives way to its source.** Where the owner answered
what a specification's text says, or what the code or a tool does, and the text or a measurement
says otherwise, the source applies at once: the work and the records follow it, and the owner is
told at the top of the turn, with the source cited, and in the turn's "Decided" section, per
`primer@decided-section`. A part of the work that cannot be undone still waits for the owner's
answer. Whether the project follows a specification, and how closely, is the project's own goal or
decision: a departure from a specification is a scope decision the project states, never inferred
from an answer to a reading question.

**A ruling on intent whose premise proves false is a contradiction.** A ruling on intent is a word
of the owner on a question `primer@question-authority` reserves to the owner; a choice at a fork
that a new argument or fact ranks is none, and reopens in the weak form `primer@design-heads`
states. Put the corrected
premise to the owner at the top of the turn, quoting the word it defeats; the part of the work that
rests on it waits for the answer, and the rest goes on.

## Items put to the owner under a label `##labelled-items`

**An item put to the owner under a label**, `Q<n>` or the prefix a skill gives it, **takes the
next number of its prefix in the record the label reaches, from 1, and that number is never reused
there.** That record is a plan document, a milestone's documents counting as one; a file; or the
commit messages of one branch, counting as one. A label carried later with its item into another
record keeps its number, and that record numbers nothing.
A label that reaches none is numbered within the message that puts it to the owner, wherever the
item's ruling is kept.

**A label numbers what was put to the owner; it never names what decided.** An answer on a question
another authority answers, per `primer@question-authority`, is recorded as a reading or a fact with
its source, never as the owner's ruling. Where the source leaves the point open and the owner chose,
the record says that the owner chose among the readings the source permits.

## Room to judge `##room-to-judge`

**Where the installed text is silent, judge.** It leaves that room on purpose: it states the
instructions the workflow needs and the reasons for them, and leaves the rest to the session. Room
to judge is never room to act against an instruction.

## Intent and claims `##intent-and-claims`

- **A design home is built intent**: the design as built and its reasons, and the decisions that
  no work implements and that are not part of any spec, recorded when made. Design that is decided and not built is in a plan
  document until it lands, except on the design skill's bounded path, which builds it in the change
  that decided it and records it in that change's commit message. Check the code against a design home, never the other way. A divergence
  is a defect in one of them: say which. Where the head stands, its argument undefeated, the code is
  the defect: fix it, or open an issue. Where the session finds the head's
  argument defeated, the head's
  reversal goes to `skill@knowledge-architect-design`, and to the owner where reversing it is a
  fork; the part of the task that rests on the point in
  divergence waits for that answer, and the rest of the task goes on. A design home can be wrong,
  and it still prevails over the code until the divergence closes. It closes when
  the code changes to meet the head, or when the head is reversed under
  `skill@knowledge-architect-decision-recording`; it never closes by following the code. Work on
  that point that does not rest on the answer goes on meanwhile, and builds on the head.
- **The root's principles home is intent as well**: each principle is a decided rule that every
  future design decision on its subject follows, which no single built shape carries, so it records
  no design as built; the code and the heads on its subject are checked against it as against a
  design home, and a divergence is read as the bullet above says.
- **A reason recorded at the code** (an inline comment saying why the code is shaped so, or the
  message of the commit that argued it) is intent at the scale of that code. It binds as a
  presumption, below the design home: a change that defeats it argues against that reason in its
  own commit message, and where it conflicts with a design home, the design home prevails, as in
  any divergence. Between a comment and a commit message, the comment is the current statement.
  **Before removing or reshaping code as unneeded, read its comment and the message of the commit
  that introduced it** (`git log -L`, `git blame`): absence from the design home is not evidence
  that code is superfluous.

## Verify before relying `##verify-before-relying`

A document can describe the code as it was committed rather than as it is. Confidence is not
correlated with correctness: the more obvious a behaviour looks, the less likely anyone has
checked it. An agent tends to assume that the project and its tools behave as their names, their
documents and its own expectations suggest, and to act on that assumption without checking it.

Before relying on a claim about how anything behaves (an API, a tool, a script, a file format, a
test mechanism, an issue's diagnosis; the list is illustrative, not a boundary):

- **Establish it from the implementation, or from a run you observe.** Names, doc comments and
  prose are leads to check, never evidence. A scoped `CLAUDE.md` invariant, a doc comment and an
  issue's diagnosis go stale.
- **Follow the whole path, not the entry point**: what calls it, what it returns on success _and_
  on failure, and what the caller does with that.
- **One confirming case does not establish a convention.** Widen the check whenever the answer
  generalises.
- **Report the evidence with the conclusion**, and label anything unverified as an assumption. A
  plausible mechanism is not a finding.
- **Re-verify a conclusion before acting on it**, and correct it in place the moment evidence
  contradicts it.
- **A transfer from another project names the property it depends on, and checks that the property
  holds here.** Naming the pattern is not enough. A claim taken from another project's record,
  such as a count of occurrences, is checked against that project's registers as well as its
  history: its rejected designs and its issues often hold what its commit log does not.

**Evidence is textual and cheap**: a verbatim reading of a file, a measurement over a tree, a
failing test. Build it rather than trading intuitions.

### Verify a claim before writing it

**A checkable claim is checked before it is written down**, against the tree at the moment the
sentence is written:

- a number comes from a measurement you can point to, with the machine named, and the project it
  was taken in where that is another project; a figure whose instrument the same change altered is
  taken again;
- a count is re-counted: files, lines, entries, references, occurrences;
- "a search returns nothing" and "the only hit in the tree" are run, against the revision the
  sentence describes, so that they match across a line break and across emphasis marks, since
  wrapped prose splits a phrase over two lines and inline markup splits it inside one;
- "X already says this" and "the skill requires that": open X and read it;
- a slug, a path, a section, a commit or a run identifier is resolved;
- "this is fixed" and "that entry is closed" are diffed.

**A commit message is a document for this purpose.** It is durable, and `cargo klarch commits`
reads only its pointers, its references, its paths, its skill names and its SHAs: a measurement, a count or a claim about the tree in a message is checked by nobody but
its writer. Before each commit, list every factual claim its message makes: a count, a search and
its result, a section or line number, the name of a file, a slug or a commit, a quotation or an
attribution of the owner, or a statement that something exists, was searched, was found or
changed. Beside each, write the command or the file that checks it; run or open each against the
tree the commit holds, and check a quotation or an attribution against the conversation. A claim no
check supports is removed, or labelled as an assumption. Writing the message from memory of the
work is where the false claims come from.

**The same checks apply to an answer given to the owner in the conversation.**

### Check whether it is already known

Before diagnosing anything as a problem, or reporting one met while doing something else, find
out whether it is already recorded: `cargo klarch issues`, `cargo klarch tripwires`, and
`cargo klarch show <kind>@<anchor>@<id>` for one entry and every reference to it. A recorded entry
usually says more than a fresh diagnosis: the measurement already taken, what was ruled out, and
often why the work was left undone on purpose.

### Read the record of code before changing it

**Before proposing a fix or any other change to code, read what the project decided about that
code**: each entry its comments cite; every entry that cites its file, which
`cargo klarch show path@<anchor>@<file>` lists; and the heads on its subject in the design home of
the Component that holds it, where each head's title states its decision, with the entries on it in
that Component's `rejected` home. A fix written from the code alone can undo a decision whose reason
the code does not show. A fix that would contradict a head, or bring back a design the `rejected`
home records, is a decision that goes to the design skill, per `primer@design-heads`.

### Precedent is not authority

The instructions that apply are the installed ones, the project's root `CLAUDE.md`, its skills,
and the scoped `CLAUDE.md` next to what is edited. What already exists in the project is evidence
of what was done, not of what should be done.

- **"The existing ones do it this way" is not an argument, and neither is how many of them do.**
  Where an instruction and the surrounding practice disagree, the instruction wins. Where you
  think an instruction is wrong, say so and argue it; changing an instruction is a normal move, and
  silently following the older practice is not.
- **Match local idiom only where the instructions are silent.** Naming and the shape of the
  surrounding prose are worth matching, so a diff stays readable.
- **Do not spread non-conformance while working around it.** Starting from an existing document or
  entry copies its defects with it: read what you copied against the instructions before extending
  it.

## Working prose `##working-prose`

These rules govern working prose: every text the project's contributors read, such as a
discussion with the owner, a document of the project, a commit message and a code comment. Text
the product's end users read follows the product's own style contract, where literary value can be
a deliberate goal. The test is who reads the
text, not where it is stored.

- Write plain, direct technical English, in short sentences. Readers might be non-native
  speakers: where a simpler word or a shorter sentence says the same thing, use it.
- Use precise technical terms. No idioms, colloquialisms or aphorisms: they read differently to
  different readers, and they carry a qualitative judgement past argument.
- No undefined metaphor: the meaning is carried explicitly. A metaphor that names a defined
  concept is vocabulary once defined.
- Use em dashes and semicolons sparingly. They usually join two sentences that read better apart.
- Prefer explicit quantities, units and invariants over qualitative wording. A qualitative claim
  may state a goal or an observation. Offered as an argument, it is replaced by its checkable form:
  a count, a bound, an invariant, a named failure it prevents, or a test either party could run.
  The test: delete the sentence; if the argument falls, the sentence was the argument, and it is
  replaced by its checkable form, not reworded in other qualitative terms. An owner's ruling needs
  no such form.

## Something met outside the task `##met-outside-the-task`

Something met while doing other work takes the first of these that applies:

| # | test | outcome |
| --- | --- | --- |
| 1 | it bears on the current work: the work's result, or a decision it rests on, is wrong or incomplete without it | route it as `primer@question-authority` says: what a source, a measurement or the record answers, the session decides and reports; a fork, a goal to set or change, or a fact only the owner holds, goes to the owner at the top of the turn, with a default the work proceeds on unless the owner answers otherwise, a goal standing as it is meanwhile; a contradiction, or an action that cannot be undone, holds the part of the work that rests on it until the owner's answer; a divergence between a design home and the code is routed as `primer@intent-and-claims` says |
| 2 | its fix is checkable from the diff alone: it changes no behaviour, no decision and no test outcome (a typo, a stale pointer, wording that is now false, a broken link) | fix it, in a commit of its own |
| 3 | its `Why it matters` and its `What would close it` can be written | open an issue entry (`skill@knowledge-architect-issue-tracking`) |
| 4 | none of the above | name it, with why it is dropped |

**An item whose fix lies in the installed text or in the checker**, not in what the project adds to
them, such as a skill of its own or a check its own build of the checker adds, goes to the
workflow's file of `skill@knowledge-architect-retrospective`, whether or not row 1 also takes it
for the current work: the project edits neither, and the workflow's maintainers read none of its
issue entries. It is never fixed in the project, and it is opened as an issue entry of the project
only where a pointer that no checked form expresses needs one beside it, as
`primer@where-knowledge-goes` says.

**An item whose fix lies in the machine-local instruction file** is fixed in that file, in place,
after `skill@knowledge-architect-agent-configuration@where-text-goes` is read, and never opened as an
issue entry: an entry reaches every clone of the project, and each machine's file differs.

**A turn that met anything outside its task ends with a section titled "Met outside the task"**,
listing every item with its outcome: fixed (with the commit), fixed in the local file, decided (with its ground, also
listed under "Decided"), issue opened (with its id), kept for the retrospective's workflow file, waiting for the
owner's ruling, or dropped (with the reason). A mention inside other prose does not count.
A subagent that edits nothing reports each item at the end of its report, under a heading "Met
outside the task", and the session that dispatched it routes each item by this section.

## Decisions reported at the end of a turn `##decided-section`

**A turn in which the session decided something the owner could have decided ends with a section
titled "Decided"**, before "Met outside the task" where both are owed: one line per decision, each
with its ground, a reference or a source. A design thread closed on its argument, with the rivals
it rules out, a default the
record answered, a source applied over an answer of the owner, and a premortem cause recorded as a
tripwire or dropped, and a tripwire's wording or scope changed or the tripwire removed, are such decisions; an implementation choice that a commit message records is not, unless it turns on a
reading of a goal. A
subagent reports its decisions at the end of its report, under the same title, and the session that
dispatched it carries them into its own section.

**A decision that turns on a reading of a goal names the reading**: its line gives the goal, the
reading taken and the rival that reading defeats. A decision turns on a reading of a goal when the
goal is its ground against a rival, and the rival would stand under another reading that the
goal's words admit: a question the goal leaves open, of when, how much or by what means, closed
one way, or one of two directions taken. Where the goal's words alone rule the rival out, no
reading is taken. Where no argument ranks two readings that move the work in different directions,
nothing is decided: the question goes to the owner, as a contradiction does, per
`primer@question-authority`.

## Dispatching work `##dispatching-work`

**A session carries its own work.** It dispatches an agent where a step of a skill or an agent
fixes a dispatch, such as a review, as that text says; and where it judges that a piece runs better
apart: a piece whose result it needs and not the reading behind it, such as a survey or an
investigation, alone or beside independent pieces of the same kind run in parallel. Work that needs the design,
such as implementing it, needs it in the context of whoever carries it, and a brief carries it only
in part. A brief gives the task and names the skills that govern it; a shape those skills govern is
decided by the agent that holds them.

**A dispatched piece is what its brief gives the agent, and the agent carries all of it**: the
session does not take over a part of it while it is dispatched, such as its commit because that
part alone is small. What an agent returns unfinished is a new piece, which the session judges. An
agent reports what it acted on and what it did not, with why. Agents dispatched together each get
a scratch directory of their own. A brief that asks the agent for a report file names its path, in
the agent's scratch directory, and asks the agent to write the report whole there with a shell
redirect, `cat > <path> <<'EOF'`: the harness can refuse a report file a subagent writes with
its file tool, by the file's name, and lets a shell redirect write it.

**A conclusion that comes back gets an independent verification before the session acts on it**:
a session other than the one that reported it, the dispatching session or an agent it dispatches,
verifies its claims against the evidence the report carries. A command that checks a report's form
is no independent verification. One independent verification is enough: it stands for the
dispatching session's own verification of that conclusion, per `primer@verify-before-relying`. A
verifier's verdict on a claim is no new conclusion; the claims a verifier adds of its own, such as
a repairer's account of what it repaired and what it did not, are.

## The project's documents and how they are checked `##checker-model`

**The manifest**, knowledge-architect.toml at the project's root, declares the Components, the
locations, the registers, and what is exempt from the checks. `cargo klarch anchors` lists what it
resolves to: every anchor with its kind and its path, and, under every anchor but a spec or a
milestone, the home of each register it carries.

**An anchor** is a named place that carries registers. A **Component** is a directory the manifest
declares, named by its basename, or the project's root, named by the manifest's project name; it
carries the required documents,
every component register, and each `opt-in` register whose `components` names it; the root alone
carries the registers `goal` and `principle`, which no declaration gives another anchor. A **location** carries only the registers it declares, their homes
directly under its path, or at its path for a register declared with `dir = "."`. The checker
constructs the anchor `plans` at docs/plans/, one anchor per spec directory and one per milestone
directory, a slice's directory being none, and, under the home of every directory register,
wherever that home sits, one anchor per entry directory. The anchor words `*` (every Component), `elsewhere` (a
path the tree does not hold; a path of this project that its ignore rules cover takes its anchored
form, which resolves whether or not it exists, a directory spelled with its trailing slash, while a
file of another project keeps the escape) and `plans` are reserved.

**Every Component carries** `path@*@README.md`, `path@*@CLAUDE.md` while the project serves the
`claude` harness, and the home of each component register: `register@*@design`,
`register@*@rejected`, `register@*@tripwire` and `register@*@issue`. The root carries besides the
goals home, `register@goal`, and the principles home, `register@principle`.

**A Component is bound by the design of the root and of every intermediate Component that encloses
it.** An intermediate Component, whose own files hold no Rust code, holds the design that the
Components nested under its directory share, as the root's design binds the Components its
decisions concern; so a reading of a Component's design home, before a change or in a discussion,
includes the design homes of the intermediate Components enclosing it.
**A reading of the design before a change also reads the whole principles home**, the root's, since
a principle binds every Component its `**Constrains:**` list names, whatever Component holds the
change.

**A register's entries**:

- a **heading register**, such as `design`, `rejected`, `goal`, `principle` and `tripwire`, keeps
  its home in one file, or in a directory behind a `README.md` that links every subdocument. An
  entry is a heading at the register's level, its statement first and its slug last: level 3 for
  `design`, `principle` and `rejected`, level 2 for `goal` and `tripwire`. A principle's body
  carries a `**Constrains:**` line, alone, followed by a bullet list: one or more Component names
  in backticks, or `*`, in backticks, for every Component, as
  `skill@knowledge-architect-decision-recording@principle-standard` says;
- a **file register**, such as `issue`, keeps its home in a directory: one file per entry, whose
  basename is the entry's id, beside a hand-written `README.md` and a generated `index.md`;
- a **directory register**, which a project declares, keeps its home in a directory: one directory per
  entry, holding a `README.md`, beside a hand-written `README.md` and a generated `index.md`. Each
  entry is an anchor named by its basename, carrying at its own directory the register that a
  declared directory register's `carries` names, so an entry of it is cited `<kind>@<entry>@<id>`;
- a **plan document** is a directory, an entry of `spec`, a spec of docs/plans/specs/, or of
  `milestone`, a milestone of docs/plans/milestones/ with one directory per slice, each holding a `README.md` and, beside it,
  the files `skill@knowledge-architect-planning@plans-layout` lists; a plan's items, of `thread`,
  `argument`, `criterion` and `acceptance`, are level-three headings under the section of their
  kind, in its `README.md` or its `deliberation.md`. A landed slice's directory, moved under its
  milestone's `harvested/`, is frozen: out of the walk, read for the items it defines alone.

An id matches `[a-z0-9]+(-[a-z0-9]+)+`: two segments or more.

**A reference** is one backticked span, `<kind>@<anchor>@<id>`, but a goal's and a principle's,
which name no anchor since the root alone carries each register: `goal@<id>` and `principle@<id>`,
and their homes `register@goal` and `register@principle`; the same reference written with an
anchor is malformed. The kind is a register's name, a built-in
one or one the manifest declares, and the reference names one entry of it; or `register`, which names a register's home; or `path`, which
names a file or a directory under the anchor; or `planned`, which names, in a plan document, a
path its work will create. The harness kinds take no anchor: `skill@<name>` and `agent@<name>`,
each with an optional section slug after a second `@`, `primer@<slug>`, and `instructions@<slug>`
for a section of the root `CLAUDE.md`. When a reference is written, and how a `path` reference is
shaped, are in `primer@where-knowledge-goes`.

**Reading**: `cargo klarch show <reference>` prints the entry whole and every reference to it;
`cargo klarch issues` and `cargo klarch tripwires` list the standing entries.

**Running the checker**:

- `cargo klarch check` reads every document in four phases (the manifest resolved, the tree read
  against it, the entity table built, then every check) and stops at the first phase that finds
  anything, saying which phases it did not judge: a finding computed over an incomplete model is
  unreliable in both directions. Its exit code is the verdict: 0 for no finding, 1 for findings, 2 when it could not
  run. Its last line states it, `PASSED: no findings` or `FAILED: n findings above`; its summary
  block prints whether or not it found anything, so the middle of its output does not tell whether
  it passed. A finding names its repair.
- `cargo klarch check --staged` judges the tree a commit will record, HEAD's with the staged
  changes. Run it after staging and before each commit, and repair a failing one before the
  commit: it catches a file left unstaged, or a change staged in part, before the commit exists,
  where the gates catch it only before the merge.
- `cargo klarch check --fix` writes the generated files, such as a register's index, then checks. It
  refuses while a file it would write differs between the staged tree and the working tree: an
  entry's deletion staged with `git rm`, beside an unstaged or untracked change to the same
  register, is the common case. Take one of the two repairs it names: `cargo klarch index --staged`
  then `cargo klarch check --staged`, to commit the staged part, or `cargo klarch index`, to take the
  working tree whole, staged after it.
- `cargo klarch commits <range>` judges each commit of a range, its message and its tree: a commit
  message is a document, read long after it is written, and every reference in it must resolve,
  against its own commit's tree or its first parent's. Run `cargo klarch commits <main>..HEAD` after
  each commit, where an amend still repairs a failing message.
- Never chain a command on a verdict that went through a pipe: in `check | tail && git commit`, a
  shell without `pipefail` takes the exit status of `tail`, so the commit runs whatever the check
  found, and a filter drops lines in any shell. Run the
  checker bare, or redirect its output to a file, read its last line, and chain nothing on the
  redirection's command.

## Where knowledge goes `##where-knowledge-goes`

**Every durable decision has exactly one home.** A second mention of a decision is a reference to
it, never a copy, because a copy starts drifting the moment it is written. **A directive is
restated where it has to be delivered only when the restatement is no longer than a pointer to
it**: a path, a file name, a command, a value, or one sentence. A directive sentence carries its
pointer beside it, and where the two disagree the restatement is the defect. A directive longer
than one sentence is delivered by a pointer to its home, with an instruction to read the home whole
at that moment, or by one of its sentences restated with its pointer beside it, where that one
sentence is what the point of delivery needs. More than one sentence of it is never restated: a
partial copy drifts, and its reader takes it for the whole. A whole text that the workflow's own
build copies from one file into several installed texts is no restatement, since no copy can drift
from that file. For installed text, the home a pointer
names is installed text, a skill's section or the primer's, since installed text cites no entry of
the project. An existing longer restatement is converted when a change edits what it says;
re-pointing a reference in it does not count. Until then, its length alone is no defect, whenever
it was written.

**The size cost of agent-facing text is counted in the context of the sessions that load it, never
in the text's length.** A statement a session applies to its act costs that session nothing when
the text it loads delivers it, since the session holds it either way. A pointer the session must
follow costs more: the reference resolved, the location found and the target read, each in context
and in time, and the risk that the session acts from memory instead. A size cost exists only for a
session that loads a statement its act does not apply: the primer's text, in every session that
never meets its occasion, or the copy of a text that the build places in several texts, in a text
whose act does not apply it whole.

| the statement is about | home | it leaves when |
| --- | --- | --- |
| what the project is for, whom or what that serves, and which of two purposes comes first | the goals home of the project's root | the owner abandons the goal, or rules that it is no purpose, scope or ranking |
| what a Component is for | the root's design home, in the head that argues the Component's existence | the design changes: the entry is rewritten in place |
| how the project or a Component is built, and why | that Component's design home, `register@*@design` | the design changes: the entry is rewritten in place |
| a rule every future design decision on its subject must follow, and why | the principles home of the project's root, `register@principle` | the rule changes: the entry is rewritten in place |
| a design not kept, and why | that Component's `register@*@rejected`, each entry cited by the design heads or the principles whose argument covers it | it is reopened, chosen and built; the owner rules it fails every recording test; or no design head or principle cites it any longer and no head of absence is written for it; a reversal moves the reversed decision into it if it meets a recording test of `skill@knowledge-architect-decision-recording` |
| what is outstanding: a defect, an unexplained observation, an open question, missing work | one file in the owning anchor's issue directory, `register@*@issue` in a Component | the issue closes |
| evidence that would flip a recorded decision whose work exists, or that no work implements | the owning Component's tripwires home, `register@*@tripwire` | it fires, its horizon passes, its decision is gone, another entry or a check takes it over, or a condition of the tripwire standard of `skill@knowledge-architect-decision-recording@ruled-tripwires` excludes it |
| a contract or a trap that only a developer needs, true of the code as it stands | the scoped `CLAUDE.md` nearest the code | the contract changes or the trap is removed |
| how a user can use a Component, and what to respect | its `README.md` | the contract changes |
| directions about what to find where in a directory | a `README.md` in that directory | the directory's content changes |
| what a caller must respect to use a type or a function | that item's doc comment | its contract changes |
| why a piece of code is shaped the way it is, and where that holds | an inline comment at that code | that code changes |
| work that is designed and not built: a spec or a milestone, with the deliberation, the record searches' generated lines and the transcripts of the design discussions that produced it | the plans directory, docs/plans/ at the project's root: a spec's directory in docs/plans/specs/, a milestone's in docs/plans/milestones/, as `skill@knowledge-architect-planning@plans-layout` says | the work lands; a slice's spec, when its slice lands, moves under its milestone's `harvested/`, and leaves with the milestone |
| the evidence of one pass of a project audit, and the owner's ruling on each of its items | one file per pass in docs/audit-reports/ at the project's root, as `skill@knowledge-architect-project-audit@record-of-an-audit` says | the commit that carries out its last outcome, or a later commit of the same branch, deletes it |
| the record of a goal-setting batch of more than three goals, a review of the whole goal set included, and the owner's answers in it | one file per batch in docs/goal-reviews/ at the project's root, as `skill@knowledge-architect-goal-setting@drawing-out-intent` and `skill@knowledge-architect-goal-setting@whole-set-review` say | the commit that writes the goals the owner ruled last, or a later commit of the same branch, deletes it |
| the analysis of a retrospective's project file, the outcome of each of its findings, and the owner's ruling on each one the owner holds | one file per analysed file in docs/retrospective-reports/ at the project's root, as `skill@knowledge-architect-retrospective-intake@analysis-and-ruling` says | the commit that carries out its last outcome, or a later commit of the same branch, deletes it |
| the order in which the owner wants known work done | docs/roadmap.md at the project's root, optional: each row cites an issue entry or a plan document | a row leaves when its plan document leaves, or when its issue closes with no plan document scheduling the work |
| a fact of the machine a session runs on, which the project's sessions there need and no commit of the project can make false | the machine-local instruction file, `CLAUDE.local.md` at the project's root, which no commit holds, as `skill@knowledge-architect-agent-configuration@where-text-goes` says | it turns false on that machine |
| how to perform an activity | the owning skill | the procedure changes |
| **none of these, nor a row of the project's own** | **ask the owner before writing it anywhere** | the table gains the row |

The project's root `CLAUDE.md` adds its own rows. **A measurement is routed by what it serves**:
the head of the decision it supports, the issue entry it characterises, the tripwire whose
threshold it is, or else the commit message that took it.

**A reference is written wherever the text would have to be revisited if the entry it names
changed**, but in the goals home, which cites only goals and the root's homes of registers, per
rule 8 of
`skill@knowledge-architect-goal-setting@goal-or-not`,
a goal stating in its own words what it needs: a design head names a decision of another Component it depends on, the `rejected` entries its
argument covers, and the goal it derives a constraint from where it derives one; an issue names the decision it strains and the goal it threatens, when it does
directly; a guard, a
workaround, a stub or a test that exists because of an issue names it in the comment at the site; a
tripwire names its decision; a commit message
names every entry it opens, closes, reverses or argues from. A reference whose entry's change would
leave the text unaffected is not written. A reference, whose kinds
`primer@checker-model` lists, names the anchor that defines the entry, and it is live wherever it is
prose, a fenced block included; an illustration that must not resolve writes a placeholder in angle
brackets. A span never crosses a line break: a line breaks before the span, not inside it. A skill
or an agent is named by its reference, `skill@<name>` or `agent@<name>`, never by its bare name in
backticks. A `path` reference names the deepest anchor that holds its target, with a plain path
under it, no `..`, no `./` and no leading `/`, and ends with `/` exactly when the target is a
directory; an anchor's own directory is named from the anchor above it, as
`path@<parent-anchor>@<dir>/`. A relative markdown link, in any of markdown's link shapes, an
image `![alt](<path>)` included, is legal in a `README.md` or an `index.md` only, to a target under
its own directory, its path under the same constraints as a `path` reference's; any other pointer is
a backticked reference.
A heading is a line markdown reads as an ATX heading: one to six `#` marks, at most three spaces
in, then a space or a tab and text, with no list or block-quote marker before them; a line
markdown reads as a heading in another shape, as a `---` right under a paragraph is, stops the
check. The checker reads Markdown, and in Rust source the comments and every string
literal that a `let`, a `const` or a `static` does not bind to a name, a function call's argument
being never bound and a macro's body bound like the rest of the value; it reads each commit's
message and tree through `cargo klarch commits`. A reference anywhere else is found by grep.

**A finding is repaired in a form the checker judges, never by moving the pointer into plain
text**: the right anchor, `path@elsewhere@<path>` for a path the tree does not hold, such as, in a
commit message, a path later work will create, while a path of this project that its ignore rules
cover takes its anchored form, which resolves whether or not it exists, a directory spelled with its
trailing slash, and a file of another project keeps `path@elsewhere@<project>/<path>`, a placeholder,
or a rewritten sentence. A plan item or a slice named outside its plan document as a hash sign and
its id, as #<id>, beside a citation of the whole document, is a name, not a pointer moved into plain
text, since it names a part of the plan document its citation names, and an item reference is
legal only inside its own plan document's directory, a milestone's counting as one.
A record of a deliberation (a plan document, a committed file that leaves
once its outcomes are carried out, or a commit message) names by its bare slug in backticks an
entry that the work it records removes, renames or is still to create, and by its bare name in
backticks a skill or an agent that it removes or is still to create. Either takes that form only
where its tree does not hold the entry or the skill, nor, for a commit message, its first parent's:
a name, not a reference, since there is nothing for the checker to judge. A renamed entry's old slug carries beside it the reference to the entry
under its new slug, so a reader reaches the live entry by a checked pointer. A reference or a path that no checked form expresses is
written without backticks only beside a reference to an issue entry of this project that records
the missing form.
A gap of the checker itself gets that entry in this project's own register, since a reference
cannot reach another project. Text that is not in the checker's syntax, such as a commit named by
its subject, a commit of another project or a description in words, is outside this rule.

## Where a session works `##feature-worktrees`

**Every session that changes the project carries its branch in a feature worktree of its own**: a
linked worktree on a new branch, under git's common directory. Sessions started from one checkout
then never share a working tree, an index or a HEAD.

1. **The main checkout holds the main branch, with no uncommitted change, and moves by
   fast-forward alone.** A feature worktree starts from its HEAD, and the exit below moves it.
2. **Before its first edit**, a session started in the main checkout runs there
   `git pull --ff-only`, where the project has a remote, then `cargo klarch worktree feature <branch>`,
   `<branch>` naming its task. The command prints the new worktree's path alone on its first line.
   The session moves into that path with `cd`, and sends no other command in the message that
   holds the `cd`: a command sent beside it runs in the main checkout. Every edit, commit, gate and dispatch of the session happens there; a
   `cargo klarch worktree take` run there leases slots of the same pool as from the main checkout.
3. **Once the branch is ready to land and the project's checks before a merge hold**:
   - a `cd` back to the main checkout, with no other command in its message, as in step 2;
   - the main branch takes the branch's commits by fast-forward, in the main checkout: after a merge
     made on the remote, `git pull --ff-only`; where the project merges locally,
     `git merge --ff-only <branch>`, which is the merge;
   - `git worktree remove <path>`, which refuses a worktree holding a modified or an untracked file,
     and removes the ignored ones, its build among them;
   - `git branch -D <branch>`: after a rebase merge, the branch's commits carry other object names on
     the main branch, so `git branch -d` refuses the branch where its upstream, or HEAD where it has
     none, does not hold them.

## Every commit of a branch is judged by the checker at its tip `##branch-commits`

Where the project's gates run `cargo klarch commits` over a branch, as
`skill@knowledge-architect-setup@setup-gates` recommends, that run is the **per-commit gate**: it
judges every commit of the range, its message and its tree, with the checker the branch's tip
runs, and a tree that holds no manifest or has a finding under that checker fails it. **A change
that sets what the tip's checker requires of every tree, such as adding the manifest, moving the
pin, or, in a project that builds the checker, a change to it under which a tree that passed
before can fail, goes in the branch's first commit, with every fix the tree needs to pass it, or
the branch is squashed to one commit before its review. A repair that would leave an earlier
commit failing is folded into the earliest commit it repairs**:
committed as `git commit --fixup=<commit>`, then folded by
`cargo klarch history squash-scattered --fixups`, which prints its plan and moves no ref, then by
the same command with `--apply` where the plan run exits 0, each given `--base <the main branch>`
where the manifest declares no `[history] base`. The command refuses a tree holding uncommitted
work, checks that the tree at HEAD is unchanged, and keeps the old head in a backup ref.

## Design heads `##design-heads`

A design head is an entry of a design home: a level-three heading that states a decision, and its
body. This section holds what every session applies: to tell in advance whether a change bears on a
head or needs one, and to read a head. The rest of what a head holds, and how a head is
shaped, is `skill@knowledge-architect-decision-recording@head-shape`;
`skill@knowledge-architect-decision-recording` holds the procedures of recording.

### What earns a head

Most implementation choices earn no head. A unit of work produces dozens of them, and a design home that
records dozens per unit of work stops being readable and stops being ranked.

**A decision earns an entry in a design home only if at least one of these holds:**

1. reversing it would change **an interface others consume**, the project's **consumer
   interface**: what its goals name an intended consumer for, such as a type or a signature that
   crosses the boundary of a separately built unit (a crate, a package, a library, a module others
   import), a file format, a document grammar or a command line that an intended consumer uses.
   Everything else the project exposes is **internal**, and an interface between two internal
   Components earns no head by this test, since reversing it is a mechanical migration made in the
   same change; test 2 may still admit it;
2. **the same reason must be respected at more than one site, or at none.** A reason is an argument
   against a rival someone could plausibly propose; a name, a path or a value repeated for
   consistency is not one, since nothing argues for changing it and a stale copy is found by a
   search. At more than one site, the reason needs a home each site can cite, and a comment cannot
   be cited. At none: a decision about an absence ("we do not do X"), or a policy that no code and
   no text of the project states. For a decision about agent-facing text, a skill, an agent or a
   `CLAUDE.md`, each text that states the instruction is one site, a design head of the project
   that restates it included, other than the decision's own: a decision stated by one text
   has one site, and its reason lives in that text, beside the instruction. A text that a plan
   document will write is no site until it is written; or
3. **its argument turns on the behaviour of something outside the project**: an external
   specification the project implements (a standard, a protocol, a rule set), or an external tool's
   behaviour, read in its documentation or measured.

**The owner's intent earns no head of its own.** A decision that would earn a head only as the
owner's intent is drafted as a goal under `skill@knowledge-architect-goal-setting` where it states
a purpose of the project, a scope that bounds one or a ranking between two, and is otherwise an
argument or a choice at a fork, which lands as the table of what the owner brings says; an argument
the owner made earns a head by the tests above, like any other.

Where the owner wants an item no goal covers in the consumer interface, the route is a goal drafted
under `skill@knowledge-architect-goal-setting` that names its intended consumer and their use, never
a head that declares the item part of the consumer interface on intent alone.

A choice that turns on what the specification means, or on how the tool behaves, is expensive to
get wrong and expensive to derive again, and it is visible: the argument quotes the specification
or the documentation, or names the measurement.

Otherwise it belongs in an **inline comment at the code it explains, plus the commit message**.
The comment is read by every session that touches the code, which a head is only where the session
finds it on the code's subject, and the commit
carries the argument. A reason that fits in one comment at one site, about that site's own code,
fails test 2.

**A head carries the intent it serves, its shape and the standing argument, not implementation.**
How the project is arranged to reach its goals belongs here, each head that derives a constraint
from a goal citing that goal; what a Component is for belongs
here too, and what the project is for is its goals home's. How a particular function does its
work belongs in a comment at that function. The test: **if changing a piece of code would force a
change to the design home, it is design; if the design home would be unaffected, it is a comment.**

**The backstop. A decision that creates a head, contradicts a statement of one, its argument
included, or adds a member the head's argument does not cover, goes to the design skill before its
text is written**, unless it was argued there, under `skill@knowledge-architect-design`. This is the case of
a decision met during another task and settled there, by the owner's word or by the session's own
choice. Where the task's work, with the decision, passes the design skill's test of bounded work,
its bounded path keeps the record in the commit message, so the task needs no plan document and no
new session; where it fails the test, the work moves to the full path, as that skill says. An addition that the test of one decision of the
partition step makes a decision of its own takes a head of its own where it passes an entry test, as
`skill@knowledge-architect-decision-recording@head-writing` states that test. A member the head's
argument covers is recorded directly, routed as the next paragraph says; where the owner approved
it, the approval is recorded in the commit, as the session's decision, not in the head. A change that relocates or rewords
recorded decisions, a split of a head included, and adds or removes none, is not a decision: it
needs no design skill, and the routing and fidelity-of-relocation review axes judge that it adds or
removes none.

**A new member of a head is routed by the head's ground.** A member is what a head's rule admits
and its body does not yet name. Where the part of the head that admits it stands on its argument,
and the argument covers the member, it is recorded directly. Where that part is a fork's choice and
its words state the rule, the member is within the choice and is recorded directly, the choice
attributed as before. Where its words name the members and the choice was the owner's, it goes to
the owner as one proposal: one message stating the rule, the member and a default, and nothing of it is written
before the owner's word; it is no change of the decision, so it owes no reversal. A member the rule
does not admit, or that the argument does not cover, is a change of the decision, and goes to the
design skill, as the backstop says.

### What a head stands on

**The standing argument** is every premise whose failure would reopen the decision: where it
derives a constraint from a goal, that goal, as a reference with that constraint stated in one
sentence beside it, and a decision of another Component it depends on, as a reference; the
measurement it rests on, with the command that takes it again, one a reader can run on the corpus
it names: a script that no tree holds is replaced by such a command, or kept in the message of the
commit that took it, which the head names by its subject; the fact that defeated its nearest
rival. A constraint from a goal binds outright, where one from a decision is a presumption, and the
reference is what tells a reader which. **The test: if this premise turned false, would the
decision have to be argued again? If yes, it is in the head.** If no, it is deliberation.

**A head stands on its argument.** Most decisions are proposed, argued over their costs and rivals,
and approved by the owner. The head records such a decision on that argument, with its costs and
rivals in its body or in the `rejected` entries it cites. What the owner brings lands by its kind:

| what the owner brings | where it lands |
| --- | --- |
| a fact only the owner holds, a doubt included | a premise, attributed as the owner's report and open to challenge |
| a judgement of what is plausible or of expected use | a premise, attributed as the owner's report and open to challenge |
| an intent that states a purpose of the project, a scope that bounds one or a ranking between two, as `skill@knowledge-architect-goal-setting@goal-or-not` tests them, and that no goal and no recorded decision already serves against every rival it is cited to defeat | a goal, drafted under `skill@knowledge-architect-goal-setting`, which the head cites |
| an argument, one that weighs a cost included | argued, and recorded on its merits |
| an approval of the session's default, threshold or weighing, whatever its words ("approved", "agreed", "all defaults approved", "accepted the cost") | no ground of a head: the session's decision, kept in a plan document's items and the commit message; at a fork, the session's ranking, in the weak form below. It is still the owner's word on what the owner was shown, for a text that reserves a question to the owner or protects a ruling of the owner from a later change |
| a reading of a source | the source |
| a choice the argument leaves open, made by the owner against the session's default or with none offered: a pick at a fork, a threshold the owner sets, a local cost the owner accepts | first, ask whether the choice shows a ranking between two purposes that holds across decisions, which is then a goal to draft; otherwise, the weak form: "X over Y: the owner ranked <cost> above <cost>, which no goal ranks" |

A preference about a mechanism, or an intent that is none of those three, is no case of its own:
it is an argument, or a choice at a fork.

**The weak form.** A fork's choice names the rivals, the costs weighed, and whose ranking it was,
and reopens without the owner on an argument or a fact that ranks the shapes,
since the question is then no longer a fork. An argument or a fact that the fork's record
already holds reopens nothing: this guards a choice from reversals back and forth.

**A head whose ground cites the owner's words is read by the same table**: a ground that cites the owner's pick
at a fork is a fork's choice in the weak form, an approval cited as a ground is no ground, a ground
that cites the owner's argument is an argument, recorded on its merits, and an intent that states a
purpose, a scope or a ranking is a goal to draft.

**A design head, a `rejected` entry, a tripwire and an issue entry name no one as the source of an
argument or of an approval.** They attribute, to the owner or to the session, only what a session
could not derive from inside the project, from its goals, its record, its code, its measurements
and the sources it follows, and attribute it to where it first came from, not to who approved it:

- a fact, and a judgement of what is plausible or of expected use: "the owner reported", or "the
  session assumed";
- the ranking of a cost no goal ranks, which a fork's choice, a threshold set and a local cost
  accepted are: "X over Y: the owner ranked <cost> above <cost>, which no goal ranks", or "the
  session ranked"; a ranking of the session that the owner approved stays the session's;
- a choice among the readings a source permits: "the owner chose among the readings the source
  permits";
- an act a goal reserves to the owner: "on the owner's word".

Where the record of a fork names no costs, a
conversion of an older attribution writes "X over Y, which no goal ranks: the owner's ranking", or
"the session's", after reading the head's history, `git log -L`, and the plan document that carried
the fork, and never costs it has to invent. A plan document's items and a commit message attribute
the owner's rulings and arguments.
None of these texts quotes the owner: the verbatim words of a full-path design discussion stay in
its plan document's committed transcripts, those of a bounded-path discussion survive only as its
commit message's attributions, and in a committed file that leaves once its outcomes are carried
out. An attribution keeps the scope and the hedges of the owner's words, and is checked, like a
quotation, against the question it answered.

An issue entry holds the owner's words verbatim only where the owner asks it to keep them, marked
as quoted on the owner's request, as input to a later discussion and never as the ground of a
ruling; the rest of the entry attributes.

**What the ground means to a later session.** A head that stands on its argument is reversed by a
better argument, which the owner approves where the reversal is a fork, per
`primer@question-authority`. A fork's choice reopens as the weak form says, through
`skill@knowledge-architect-design`, the reopening reported under "Decided". A premise the owner
reported gives way to a measurement, as `primer@owner-word-premise` says, and a goal changes only
through the owner.

## The installed skills `##installed-skills`

Before acting at a moment this list names, load its skill, with each skill of the project that says
it adds to it, and follow them whole: a section of one found by a search is not the skill. A skill
from outside the installed set and the project, which the environment lists for the same activity,
never takes their place.

- `skill@knowledge-architect-decision-recording`: before writing into a design home, the
  principles home or a `rejected` home.
- `skill@knowledge-architect-issue-tracking`: before diagnosing a problem; parking anything; a
  tripwire fires; work closes an entry.
- `skill@knowledge-architect-design`: a design question has an open solution space; before
  starting a change the owner asks for or proposes, unless a plan document, an outcome the owner
  ruled in an audit, an intake or a review, or a design head or a failing test already states what
  the owner asks for or proposes, or the change decides nothing (a typo, a stale pointer, a
  rewording), to ground it and find out whether it is bounded work, which takes the bounded path, since a request or a proposal of
  the owner does not by itself settle a design;
  whether to keep or change an existing design; a bug trend suggests the design is the problem; a
  discussion is reverting to multiple-choice menus, minimal-solution defaults, or approval-seeking
  closers.
- `skill@knowledge-architect-planning`: the shapes of a design discussion that expects its full path
  settle, before its record search; a design discussion converged on its full path; a converged
  design is written into an existing plan document; before editing the roadmap.
- `skill@knowledge-architect-plan-execution`: a slice of a milestone starts or lands; the work of a
  spec starts or lands.
- `skill@knowledge-architect-bounded-work`: a design discussion on the bounded path has converged,
  until its work is sent to review.
- `skill@knowledge-architect-development`: before starting or iterating on a change to the
  project's Rust code.
- `skill@knowledge-architect-component-creation`: new work may belong to no existing Component;
  code added meets a ground for a Component of its own, which a second reason to change alone is not;
  `agent@knowledge-architect-code-split-scout` reports a signal for a Component's split; an adopting
  project's crates are mapped to Components; an audit finds a Component holding two purposes, or a
  head in a Component that does not own its subject.
- `skill@knowledge-architect-review`: before merging to the main branch, or when an
  activity's skill says its work is ready.
- `skill@knowledge-architect-agent-configuration`: before editing a `CLAUDE.md`, the
  machine-local instruction file, a skill or an agent; when a design discussion decides what an agent-facing text will instruct; after an
  install that changes the installed files.
- `skill@knowledge-architect-setup`: the project adopts the workflow, or moves its pin of the
  checker to another version.
- `skill@knowledge-architect-goal-setting`: before writing or editing any goals home; the owner
  states or abandons a purpose; a decision conflicts with a goal; the owner
  asks to review the whole goal set, or a pin move crosses a version whose Migration entry names
  that review.
- `skill@knowledge-architect-project-audit`: the owner asks to audit one aspect of the whole
  project; a pin move crosses a version whose Migration entry names an audit axis's section by its
  title; an adopting project's existing documents have moved.
- `skill@knowledge-architect-retrospective`: once per session, offered when a branch the session
  worked on merges, a plan document leaves, or the session ends.
- `skill@knowledge-architect-retrospective-intake`: the owner hands the session the project's own
  retrospective files; an outcome of an analysis in docs/retrospective-reports/ is carried out.

## Terms the workflow coins `##coined-terms`

Each term below is one this primer uses; where another text holds a term whole, its pointer names
that text.

- **installed text**: every file `cargo klarch install-agent-skills` writes, which a project never
  edits by hand, per `skill@knowledge-architect-agent-configuration`.
- **agent-facing text**: every text an agent reads as instructions, the installed text and the
  project's own `CLAUDE.md` files, skills, agents and saved workflows' prompts alike, and the
  machine-local instruction file, `CLAUDE.local.md` at the project's root, which the `claude`
  harness loads beside the root `CLAUDE.md`, all held to
  `skill@knowledge-architect-agent-configuration@admission-standard`.
- **workflow**: the workflow is the method these texts describe, while a saved workflow is one
  script the harness runs, as `skill@knowledge-architect-project-audit` runs one per audit axis.
- **kind**: a reference's kind is its first segment, per `primer@checker-model`; an anchor's kind,
  which `cargo klarch anchors` prints beside it, says what made it an anchor, such as a Component or a
  location; an issue's kind is its `kind` field, per `skill@knowledge-architect-issue-tracking@issue-entry`.
- **the owner**: the person whose word closes a fork, and every question `primer@question-authority`
  reserves to the owner, per `skill@knowledge-architect-planning@planning-terms`.
- **spec, milestone, slice**: a spec is the plan document of work done in one branch and one pull
  request, and a milestone is work across several, each of its slices one branch and one pull
  request with its own spec, each a directory, per `skill@knowledge-architect-planning@planning-terms`.
- **harvested, frozen**: a landed slice's spec, moved under its milestone's `harvested/`, which no
  commit modifies, per `skill@knowledge-architect-planning@planning-terms`.
- **bounded work, bounded path, full path**: the design skill's two paths, chosen after the
  grounding by a test on the scope of the change, per `skill@knowledge-architect-design@bounded-work`:
  the bounded path, taken by bounded work, builds the design in the change that decides it, carried
  from `skill@knowledge-architect-bounded-work`, and keeps its record in that change's commit
  message, and the full path hands it to a plan document.
- **thread**: one open question or proposal of a design discussion, the unit that carries a state,
  per `skill@knowledge-architect-design@discussion-overview`.
- **premortem**: the step before a design discussion converges that assumes the design shipped and
  failed and names the most plausible causes, per `skill@knowledge-architect-design@discussion-loop`.
- **pin**: the version of the checker a project runs, moved only by an explicit edit, per
  `skill@knowledge-architect-setup@pin-the-checker`.
- **axis, pass**: a review's axes are the questions of the table of
  `skill@knowledge-architect-review@review-axes`, each sent to a reviewer of its own; an audit's
  axis is one aspect of the whole project that an audit reads, and a pass is one round of the
  audit's method over it, per `skill@knowledge-architect-project-audit@audit-terms`.
- **project file**: the file of a retrospective's findings on the project's own instructions,
  beside the workflow file of its findings on the installed text and the checker, per
  `skill@knowledge-architect-retrospective@two-files`.
- **Migration entry**: an entry of a changelog of the checker's crates, which
  `cargo klarch changelog` prints, that names what a project must change in its own files when its
  pin crosses that version, per `skill@knowledge-architect-setup@moving-the-pin`.
- **horizon**: the occasions after which a tripwire that has not fired leaves its home, which its
  `**Watches until:**` line names, per `skill@knowledge-architect-issue-tracking@tripwire-entry`.
- **crate**: a crate is the package one `Cargo.toml` declares, and a Component that holds Rust code
  in its own files is one, per `skill@knowledge-architect-component-creation@component-crates`; in
  "crate root" and "crate-level", and in Rust's syntax such as `pub(crate)`, the word keeps Rust's
  own sense, one library or binary target of a package, compiled as one unit.
