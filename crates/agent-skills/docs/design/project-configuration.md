# Agent skills design: The configuration a project holds

## The configuration a project holds

### The setup sets `pipefail` in the shell of the `claude` harness, beside the primer's rule against chaining on a piped verdict `##harness-shell-fails-on-a-pipe`

`skill@knowledge-architect-setup@harness-shell` writes `"env": {"SHELLOPTS": "pipefail"}` into the
file `settings.json` of a project's checked-in `.claude` directory, for the `claude` harness, and a
project that moves its pin adds it, per the Migration entry of the version that ships it. Every
shell the harness starts then fails a pipeline when any command of it fails, so a command chained
after a piped verdict does not run over a failing check. The primer's rule against that chain stays,
for `;`, for any other shell, and because a filter drops lines in any shell: the option is bash's,
and the setting the `claude` harness's. The setup delivers the setting, so that every target
project gets it, per `goal@generic-tools-and-procedures-are-shipped`.

The rule alone did not hold: sessions chained a push or a commit on a piped verdict in five of nine
sessions of one adopting project, three times pushing a commit that failed the gate, and five times
in one session of this repository, each time to keep only the verdict line. A lapse that recurs at
one moment is repaired where it is delivered, per
`skill@knowledge-architect-agent-configuration@admission-standard`, and the option delivers it at
every command. Measured: with `SHELLOPTS=pipefail` in the environment a shell starts with,
`false | tail -1 && echo ran` prints nothing and exits 1, a passing check piped to `tail` still runs
its chained command, and this repository's gates pass with the option inherited, re-taken with
`env SHELLOPTS=pipefail cargo x gates`. Its costs fail safe: a producer cut short by `head` exits
141, and a `grep` that matches nothing fails its pipeline, so a command chained after either does not
run. Set as a prefix of one command, `SHELLOPTS=pipefail bash -c …`, the variable is refused as
read-only and the command runs without the option, so the setting goes in the environment the
harness gives its shells.

The setup sets it over a recommendation, which no goal ranks: the owner's ranking; existing
projects are told by a Migration entry. The rivals: an option of `check` and `commits` that prints
the verdict alone, which removes the motive for a session that
uses it and stops no pipe; the checker refusing a pipe,
`rejected@check@check-refusing-a-pipe`, which a shell without the option makes powerless and the
option makes needless; the install writing the setting, which edits a file outside the installer's
namespace, against `design@check@owned-namespace-check`.

**Relies on:**

- `design@check@owned-namespace-check`

### The workflow's rows of the knowledge table ship in the primer; the project's own rows sit in its root CLAUDE.md `##knowledge-table-home`

The knowledge table maps each kind of statement to its one home. Its rows for the workflow's own
records (a goal, a decision, a losing alternative, an issue, a tripwire, a contract, a plan
document) ship in the installed primer, and move with the version. A project's own rows, such as
its changelog or a register it declares, sit in its root `CLAUDE.md`, which the project
owns. A table written whole into each project at setup would keep the old routing after an upgrade
that changes it, against `goal@agents-get-a-complete-workflow`. A table shipped
whole would leave a project no place for its own rows, against
`design@agent-skills@overlay-by-separate-skills`. A project row may refine a primer row with what is
the project's own, such as a README that is also its package's page; it never contradicts one, and a row
that only repeats one is removed.

**Relies on:**

- `design@agent-skills@overlay-by-separate-skills`

### The machine-local instruction file is the place of the facts of one machine that no commit of the project can make false, and holds no decision of the project `##local-file-machine-facts`

`CLAUDE.local.md` at a project's root, which the `claude` harness loads beside the root `CLAUDE.md`,
is agent-facing text of the project, local to one machine: git ignores it, as the check requires
under `claude`, per `design@check@local-file-ignored`, so no commit holds it, and committed text
names it, never its content, per `design@agent-skills@committed-text-names-the-local-file`. What enters is a fact of that machine that the project's sessions there need and that no
commit of the project can make false: a tool installed or missing, a limit, a defect of the harness
to work around, the approximate duration of an expensive task, another checkout on the machine the
project relates to. Such a fact is never the ground of a decision: a measurement that supports one
goes to that decision's head, as the primer routes a measurement.

A fact of one machine that no commit can make false is no recorded item of the project, so
`principle@the-record-lives-in-the-repository` is not departed from: no reference names it as an
entry, no commit's check could read it, and versioning it with the code would deliver one machine's
state to every clone. The file adds a home for facts that had none and takes nothing from the
record. The file holds no decision of the project either, since its test of admission, that no
commit of the project can make a statement false, excludes one: it holds facts of the machine and
the acts that follow from a fact alone. So the reason that
`goal@design-is-recorded-with-its-arguments` and `goal@agents-work-without-drift` require beside
agent-facing text, and the second clause of the principle, bind no
statement of the file: they bind the reason of a decision. The rival reading, that every reason
beside an instruction of the file is a decision's reason, loses because such a reason is itself a
fact of the machine, a defect of the harness seen there, which changes with the machine and never by
a decision. The nearest rival of the place, no place, the case left to judgement, loses to the case
met in real use, per `design@agent-skills@behaviour-additions-need-real-use`: the owner reported a
session on the owner's machine that followed a block of the harness's system prompt written for
cloud sessions, and asked for a counter-instruction local to that machine; with no row of the
knowledge table, the primer's last row sends a session to ask the owner each time, or the session
commits such a fact into the root `CLAUDE.md`, where it reaches every other machine. The place ships
in the installed text, per `design@agent-skills@local-file-place-in-installed-text`.

### The place of the machine-local instruction file ships in the installed text, for every adopting project `##local-file-place-in-installed-text`

The primer's knowledge table gives the machine-local instruction file its row, the primer's coined
term "agent-facing text" names it, and the agent-configuration skill's subsection "The machine-local
instruction file" says what enters and how it is kept, in every project that installs the workflow.
The place is generic: every project served under `claude` has a harness that loads the file at its
root. `goal@agents-get-a-complete-workflow` takes in, for the generic part of each activity it
covers, maintaining the agent configuration among the activities an agent carries out with no
instruction from outside what the workflow and its project add; since the place is generic, it is
the workflow's to give, not each project's to add. The nearest rival, the place adopted in this
repository's own text alone, loses to that goal on that premise. The case met was on the owner's
machine in this repository; the argument is that an adopting project's owner who meets the same
gap, a defect of the harness on one machine, finds no row of the knowledge table to place its
counter-instruction, and the primer's last row sends each session to ask the owner, or the session
commits the fact into the root `CLAUDE.md`, where it reaches every other machine.

### Committed text names the machine-local instruction file, never its content `##committed-text-names-the-local-file`

No commit holds the machine-local instruction file, per
`design@agent-skills@local-file-machine-facts`, and no committed text holds what it says either: no
issue entry, no line of an audit's report file and no line of an audit pass's commit message holds a
statement of it, and committed text names the file alone. The nearest rival, committed text that
holds its content like any other's, an issue entry or a line of a report per finding, loses: a
committed text reaches every clone, while each machine's file differs, so one machine's state would
reach every other machine, the case `design@agent-skills@local-file-machine-facts` keeps the file
apart for.

**Relies on:**

- `design@agent-skills@local-file-machine-facts`

### One machine-local instruction file serves a checkout, at the main worktree's root, and every worktree inside that directory reads that one `##local-file-one-per-main-checkout`

A session in a worktree nested in the main worktree's directory loads the main worktree's
`CLAUDE.local.md`, and an edit or an audit reads that one. The harness loads
the file from the session's working directory and every directory above it, and a session in such a
worktree held the main worktree's file in its context, as
`path@agent-skills@docs/grounding/claude-code-memory.md` quotes and measures with the command that
takes the measurement again. The nearest rival, a copy per worktree, which the harness's
`.worktreeinclude` makes in a worktree it creates, loses: no worktree nested in the directory needs
the copy, and a copy edited apart from the main worktree's file diverges from it on the same
machine. A worktree outside that directory loads no file unless `.worktreeinclude` copies one, and
the copy is read as a copy: the main worktree's file is the one read and edited. A slot of
`klarch worktree`, under the main checkout's `.git`, is such a nested worktree: a session started in
one held the main checkout's `CLAUDE.local.md` and the slot's own `CLAUDE.md`, not the main
worktree's, as the same grounding file measures.

### The primer is the part of every adopting project's root CLAUDE.md that is the same in every project: what every session needs and no installed skill delivers `##primer-limit`

The root `CLAUDE.md` imports the primer, which the checker requires of every project serving the
`claude` harness, so the primer reaches every session of every installing project, every subagent
included. It is therefore read as an extension of every adopting project's root `CLAUDE.md`. Its
content test follows from that, and is the bound, not a count of lines: it holds what every session
needs and no installed skill delivers at the moment it is needed. A statement that the setup skill
would have every root `CLAUDE.md` write alike belongs in the primer, the import line aside, which
the primer cannot carry. What one project's root alone would say does not go in it, and neither does
a procedure a skill delivers when it loads. The agent-configuration skill states the framing where a
root `CLAUDE.md` is written, in `skill@knowledge-architect-agent-configuration@where-text-goes`: the
root never restates an instruction of the primer. The workflow targets frontier-tier models, which
the design skill's work requires, per `design@agent-skills@frontier-tier-only`, so a size limit
would protect a reader the workflow does not serve.

Its members today, beside the knowledge table and the list of installed skills, each with the head
that argues it where one does: the rule on when to write a reference,
`design@agent-skills@a-reference-claims-a-revisit`; the goals binding and decisions binding as a
presumption, `design@agent-skills@goals-bind`; the routing of a question by its authority,
`design@agent-skills@questions-go-to-their-authority`, since every session meets questions and a
skill that routes them reaches only the sessions that load it; the owner's word bound by its premise,
`design@agent-skills@owner-word-holds-as-far-as-its-premise`; the labels and an answer's authority,
`design@agent-skills@ruled-items-labelled` and `design@agent-skills@answer-keeps-its-authority`; the
room to judge, which states `goal@only-needed-instructions`, since every
session meets a situation no instruction covers; built intent
and a reason at the code, `design@agent-skills@design-home-is-built-intent` and
`design@agent-skills@local-intent-binds`; the verification rules,
`design@agent-skills@verification-in-primer`; `primer@working-prose`, whose reasons stand beside
them in the primer; the outcomes of something met outside the task,
`design@agent-skills@met-outside-the-task-outcomes`; the "Decided" section,
`design@agent-skills@decisions-reported-to-the-owner`; the checker's model and its CLI facts,
`design@agent-skills@checker-model-in-primer`, the staged check before each commit among them,
`design@agent-skills@staged-check-before-each-commit`; every commit judged at the branch's tip,
`design@agent-skills@branch-commits-judged-at-tip`; the reading of a design head's ground and the backstop's trigger, which a session applies with
no skill loaded, `design@agent-skills@one-home-for-head-rules`; how a size cost of agent-facing text is
weighed, `design@agent-skills@context-cost-of-agent-text`, since every session weighs where a text
goes; the record gate, `design@agent-skills@record-gate`, since every session that changes the project
writes statements for its developers; the reading of the record of code before changing it,
`design@agent-skills@code-change-reads-its-record`; the shell write of a report file a brief
asks, `design@agent-skills@report-written-through-the-shell`, since a dispatch that no skill fixes
loads no skill that states it; the binding of a Component by the design of
every intermediate Component enclosing it, `design@agent-skills@enclosing-design-read-at-grounding`, since every
reading of a design home, in any activity, meets it; the paragraph that opens the list of installed
skills, on loading each skill whole at its moment, whose second sentence is
`design@agent-skills@installed-skill-takes-precedence`; and the terms the primer uses, each restated with
its pointer, `design@agent-skills@term-defined-by-the-text-that-coins-it`; and when a session carries a piece
of its work and when it dispatches one, with the independent verification of what comes back,
`design@agent-skills@session-carries-its-own-work` and
`design@agent-skills@at-least-one-independent-verification`, since every session that can dispatch
meets the question in every activity, subagents included, and no skill loads at that moment; and
where a session works, `design@agent-skills@session-works-in-a-feature-worktree`, since every
session that changes the project meets it before its first edit.

**Relies on:**

- `design@agent-skills@frontier-tier-only`

### The primer states the checker's model a reader needs `##checker-model-in-primer`

`primer@checker-model` states the manifest, the anchors, the documents every Component carries,
the registers and how an entry is defined, every reference kind and what it names, how an entry is
read, and how the checker is run and its verdict read. Every session reads references before it
writes any, and a finding arrives only after something is written, so the model is needed from a
session's first read, which no skill delivers: the setup skill, which states the layout, loads only
when a project adopts the workflow or moves its pin.

The nearest rival, the binary printing the model and the primer pointing to the command, loses on
delivery: the harness puts the primer in every session's context, and a command reaches a session
only if it thinks of running it. Drift between the primer and the checker is bounded by
`design@knowledge-architect@version-lockstep`, and by the checker's test
`the_primer_s_model_section_names_every_kind_and_reserved_word`, which fails when a reference kind,
a built-in register or a reserved anchor word is missing from the section.

**Relies on:**

- `design@knowledge-architect@version-lockstep`

### The rarer checker rules reach a session through their findings, not through the primer `##rarer-checker-rules-by-findings`

The section `primer@checker-model` states no rarer rule: the candidate rule, the retired forms,
the path to anchor, a register's home cited by its path, a plan item's scope, a
slug outside a definition site. Each reaches a session through its finding, which names its repair,
but one retired form, the slug written with a hash sign, which no lint reads, per
`design@check@hash-slug-span-read-by-no-lint`, and which the primer leaves unstated too: the form
is no pointer of the grammar, no project on a released checker wrote it as one, and a statement of
it would teach every session a form none needs. Two rules stand in the section, each where the
premise below fails for it. The first is `check --fix`'s refusal and the two repairs it names:
sessions of an adopting project routed around that finding in real use, and the owner asked for a
short explanation in the primer, which this section holds. The second is the rule on an ignored
target, in one clause at the escape's definition, as at the primer's other definition of the escape
in `primer@where-knowledge-goes`: no finding fires on an escape written for a path of this project
that its ignore rules cover, per `design@model@escape-anchor-elsewhere`, so no finding reaches the
writer of one. A rule a writer of every `path` reference needs stays in
`primer@where-knowledge-goes`.

A rarer rule is needed only by a session that writes a reference of an uncommon shape, and the
checker's finding then names the repair, while the model is needed by every session before it
writes anything, per `design@agent-skills@checker-model-in-primer`. The nearest rival, the primer
stating the rarer rules too, saves such a session one run of the checker, and costs every session
that loads the primer a statement its act does not apply, which is the size cost
`design@agent-skills@context-cost-of-agent-text` counts. The decision stands on the premise that
a rule a lint reads has a finding that names its repair, per `principle@finding-names-the-repair`:
such a rule whose finding does not name it reopens the decision for that rule.

The deliberation is in the plan document that the commit "[harvest] The primer's new sections and
the anchors command enter the design record, and their spec leaves" removed, with the owner's
rulings of the first agentic-workflow audit it cites: F23, on which reference rules the primer
states, in the message of "[audit] Pass 1 of the agentic-workflow axis: 54 findings confirmed, 26
applied, 27 ruled by the owner, 1 issue"; F69, an approved default, in the message of "[audit]
Passes 2 and 3 of the agentic-workflow axis repaired by cause: 14 causes, 16 instructions added, 58
removed"; and F121, an approved default, in the report file of pass 6, which the commit "[audit]
Pass 6 of the agentic-workflow axis applied by cause; the audit stops" removed.


**Relies on:**

- `principle@finding-names-the-repair`
- `design@model@escape-anchor-elsewhere`
- `design@agent-skills@context-cost-of-agent-text`

### The primer states the rules for verifying a claim before relying on it or writing it, and a skill keeps only the narrower rule its own moment needs `##verification-in-primer`

`primer@verify-before-relying` holds them: a claim about how anything behaves is established from
the implementation or a run, the whole path is followed, one case is no convention, the evidence
is reported with the conclusion, a conclusion is re-verified before acting, a transfer names its
property; a checkable claim is checked before it is written, a commit message's claims are listed
and checked before the commit, and the same holds for an answer to the owner; what is already
recorded is checked before diagnosing; the record of code is read before changing it, per
`design@agent-skills@code-change-reads-its-record`; precedent is not authority. The verification of a conclusion that comes back to a session, an
independent verification that stands for the dispatching session's own, is in
`primer@dispatching-work`, per `design@agent-skills@at-least-one-independent-verification`, since
every session that dispatches meets it. The design skill's grounding
reads the section again, and its steps, the planning skill and the plan-execution skill point to
it. Each skill's and agent's narrower rule,
such as a reviewer's "establish the state of the tree yourself", stays where its moment needs it.

The evidence of real use that `design@agent-skills@behaviour-additions-need-real-use` asks is the
owner's: the owner reports that these rules, built over work with agents in several projects,
prevented many difficulties there, and names the mechanism: agents tend to believe that things will
work out easily, and that the project and its tools have intuitive, known behaviour, which is often
not the case. Every session meets claims, so the rules pass
`design@agent-skills@primer-limit`. The nearest rival, the primer pointing to each skill's narrower
rule, loses on the five directives no installed text stated in any form: following the whole path,
a transfer's property, a commit message's claims checked by its writer, precedent, and confidence
uncorrelated with correctness.

**Relies on:**

- `design@agent-skills@primer-limit`

### Before proposing a change to code, a session reads the record of that code, wherever its task came from `##code-change-reads-its-record`

`primer@verify-before-relying`, in its subsection "Read the record of code before changing it",
sends a session about to propose a fix or any other change to code to what the project decided
about that code: the entries its comments cite, the entries that cite its file, which
`klarch show path@<anchor>@<file>` lists for a file of any language, and the heads on its subject
in the design home of the Component that holds it, with the entries on it in its `rejected` home. A
fix that would contradict a head, or bring back a design the `rejected` home records, is a
decision, sent to the design skill by the backstop of `skill@knowledge-architect-decision-recording@what-earns-a-head`, per
`design@agent-skills@new-or-reshaped-head-needs-design`.

It serves `goal@agents-work-without-drift`: what agents build stays within the design the project
has recorded, which a session proposing a change to code keeps to only once it has read what the
record decided about that code. The evidence of real use that
`design@agent-skills@behaviour-additions-need-real-use` asks is the owner's, given from memory: in
thaum and in rootpoint, where the owner met the problem mostly during bug investigations, a session
investigating a bug was not really informed of where to look for known design, and looked for the
issues but mostly skimmed them, which mattered little to the investigation and started to matter
once it proposed a fix. The mechanism: the only texts such a
session meets that say what to read, the primer's "Check whether it is already known" and
`skill@knowledge-architect-issue-tracking@read-before-diagnosing`, name the issue and tripwire
listings and no design home as a place to read, while the design skill's grounding, which names
them, reaches only work that goes through it. Every session that changes code meets the moment,
code changed outside the development skill included, such as a plan's harvest or an issue's
closure, so `design@agent-skills@primer-limit` admits it, and the development skill points to it. It is no
record search: `design@agent-skills@no-search-before-other-work` keeps that search
for the work that goes through the design skill, a plan or an intake.

The nearest rival, the same sentence in the issue-tracking skill's section on diagnosing, loads at
the diagnosis of a new problem and reaches no change that is not a bug. Sending every fix through
the design skill's grounding dispatches the record search. A fix runs no record search:
`skill@knowledge-architect-development`
grounds it in this reading alone. The owner reported that grounding in the design record concerns
additions and new features, not fixes, with an exception the owner was not sure occurs, a bug found
to make the design fail or to be inherent to it, and the search costs a dispatch of many agents; a change the
owner asks for or proposes goes through the design skill and its search, unless a record states it,
per `design@agent-skills@settled-means-recorded`.

**Relies on:**

- `design@agent-skills@primer-limit`

### The goals are the only statements assumed to come from the owner, and a recorded decision binds as a presumption `##goals-bind`

`primer@goals-bind` states it, and the design skill derives its criteria from it: a criterion from
a goal binds outright, one from a decision binds as a presumption. A recorded decision was reviewed,
but its review can miss a detail or an implication, more often as the volume of agentic work grows.
When a decision conflicts with a goal, the likely cause is that the owner missed the conflict: the
goal prevails, and the conflict goes to the owner, per `goal@the-owner-decides`.
The rival, every recorded decision binding as the owner's word, would let an unreviewed implication
of an approval overrule a goal.

A principle, an entry of the principles home `register@principle`, binds as a presumption above a
head and below a goal: every search whose work touches a Component its `**Constrains:**` list
names reads it whole, per `design@query@seeded-selection`, and a head that conflicts with it is
presumed the defect, unless the head's body argues the departure, citing the principle: the
principle does not apply to the case, or applying it gives a worse shape on named grounds. Its
argument states why every future decision on its subject must follow it, per
`design@agent-skills@principle-standard`, so a head that departs from it unargued has not met that
argument; the precedence mirrors how `primer@intent-and-claims` ranks a design home over code. A
principle stands on its argument like a head, reversed by a better argument, so it does not reach a
goal's rank. The rival, a principle reversed only on the owner's word, is a goal by another name,
against `skill@knowledge-architect-decision-recording@what-earns-a-head`, under which the owner's intent earns no head of its own: an intent
that binds that way is drafted as a goal.

**Relies on:**

- `design@agent-skills@principle-standard`

### Every commit of a branch is judged by the checker at the branch's tip, so a change that sets what that checker requires goes in the branch's first commit `##branch-commits-judged-at-tip`

`primer@branch-commits` states it, where a project's gates run the commits check over a branch: a
change that sets what the tip's checker requires of every tree goes in the branch's first commit,
and a repair that would leave an earlier commit failing is folded into it. Every session commits,
and the skills meet it at several moments, each pointing to the primer for the rule: the review
skill's fold of a repair, per `design@agent-skills@review-repair-appended-or-folded`, and the
project audit's of its own; the setup skill's order of a first adoption or a pin move; the planning
skill's step whose trees cannot pass the tip's checker alone; and the plan-execution skill's design
audit, whose amended documents end in the commit of a slice's first change where that change sets
what the gate requires. A plan document's own commit meets none, since it merges before any of its
work, per `design@agent-skills@plan-merges-alone-before-its-work`. So the rule is the primer's. The rival, judging each commit by the checker of
its own tree, would let a branch that adds the manifest in its last commit pass with every earlier
commit unjudged.

### A question is answered by its authority, and the owner answers only what no authority settles `##questions-go-to-their-authority`

`primer@question-authority` routes each question to what answers it: what a specification the
project implements says, to its text; what the code or a tool does, to a measurement; what follows
from the goals and the recorded decisions, to the argument from them. The session answers those
itself, cites the source and tells the owner. The owner answers a goal to set or change, a fact
only the owner holds, such as a plan or what the owner observed, a contradiction no argument
resolves, an action that cannot be undone, and a fork: two or more shapes
that meet every binding constraint with no fact defeating either. A cost alone makes no fork, since
a shape that fails a goal or loses to a fact is out whatever it would save. The section prevails
over an installed instruction that sends to the owner a question it gives the session, as a goal
prevails over a decision. Which further actions a project reserves to its owner is the project's
to state.

It serves `goal@the-owner-decides`, which gives the owner what the argument
leaves open and has agents decide what the record settles, so a question the record answered is the agents' to decide. A workflow whose only authority is the owner
sends every question to the owner, and records every answer as a ruling. In thaum, which implements a published rules text, at least three of
the eleven questions one session put to the owner were answered by the rules, and in this
repository the owner reported many defaults put back to the owner that, the owner believes, the
recorded design heads should answer, and which appear to have been proposed without reading those
heads, and that, the owner thinks, the workflow sends such a question to the owner before it looks
at the heads. The nearest rival, a sentence that gives an external specification alone a rank above
the owner's word, loses on that second instance: the mechanism runs in a project that implements
no specification. A second rival, sending to the owner every choice that weighs a cost, sends every
choice, since nearly every choice has a cost or can be made to have one. The rank sentence holds because an edit of a skill can bring
back a routing to the owner, and with it no session meets two instructions it cannot both obey:
a precedence the installed text states between two leaves the move the prevailing one asks, per
`design@agent-skills@no-two-installed-instructions-contradict`. The
owner reported that a list keeping only goals, contradictions and irreversible actions with the
owner left, the owner thinks, too large a scope to agents. The fork is the fusion of that list with
one that kept scope and weighing with the owner too, and keeps with the owner only the weighing no
argument settles. A merge is no action that cannot be undone, since a revert commit undoes it, and
whether agents merge is left to each project, which can reserve the merge in its own instructions. A
fact only the owner holds is among the kinds because a premise of a head can be one, per
`design@agent-skills@heads-stand-on-argument`, and a ruling on intent is defined by these kinds: an
intent that states a purpose, a scope or a ranking is a goal to set, per
`design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`, and a weighing the owner makes is
the owner's at a fork.

The design this decision did not keep: `rejected@agent-skills@delegated-decision-state`.

**Relies on:**

- `design@agent-skills@no-two-installed-instructions-contradict`
- `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`
- `design@agent-skills@heads-stand-on-argument`

### An answer of the owner on a reading or a fact is recorded with its source, never as the owner's ruling `##answer-keeps-its-authority`

`primer@labelled-items` states it beside the label rule of
`design@agent-skills@ruled-items-labelled`: an answer of the owner on a question that a source, a
measurement or the record answers is recorded as a reading or a fact, with its source. Where the
source leaves the point open and the owner chose, the record says the owner chose among the
readings the source permits.

It serves `goal@the-owner-decides`, which sends to the owner only what the
argument leaves open, so every other decision is recorded on its own ground. An answer recorded as a ruling
weighs on every later session as the owner's intent: the owner reported that questioning such
answers is discouraged, or that they come back to the owner even when the answer is obvious and the
owner may not hold it. The nearest rival, leaving
the recording rules as they are since fewer such questions reach the owner under
`design@agent-skills@questions-go-to-their-authority`, loses because a question still reaches the
owner by mistake: in thaum, one went to the owner through a definition the session had not looked
up, and its answer became "the owner's ruling" in every later text.

**Relies on:**

- `design@agent-skills@questions-go-to-their-authority`

### A word of the owner holds only as far as its premise, and an answer on a reading gives way to its source `##owner-word-holds-as-far-as-its-premise`

`primer@owner-word-premise` holds three rules. A ruling does not rule on the case where its
premise is false, and a premise the session supplied is the session's to check before the owner
rules on it. An answer of the owner on a reading or a fact that the source or a measurement
contradicts gives way to the source at once, the owner told, and a part of the work that cannot be
undone waits. A ruling on intent, a word on a question `primer@question-authority` reserves to the
owner per `design@agent-skills@questions-go-to-their-authority`, whose premise proves false is a contradiction: the corrected premise goes to the owner, and
the part of the work that rests on it waits, the rest going on. Whether a project follows a
specification is the project's goal or decision, and a departure from one is a scope decision the
project states, never inferred from an answer to a reading question.

The three rules sit in one section because the second and the third are the first's two cases,
split by the authority of the question, and a rule's exception belongs to its head, per
`design@agent-skills@one-decision-per-head`. The
hold derives from `goal@the-owner-s-word-is-verified`. The source rule's nearest
rival, putting the owner's answer back to the owner with the source's reading as the default, is
what thaum built first: it still asked, offered an option the specification forbids, and two of
thaum's reviewers found it contradicted the specification's authority. The design skill holds the
same duty for a closed thread, its material finding, and for a thread held for its record search,
the routing of an entry the search returns, and reaches only a session that has loaded it,
where a word of the owner can arrive in any session, which is the content test of
`design@agent-skills@primer-limit`. So the directive sits in the primer: it arrived twice outside a discussion,
in a review repair and at an entry test on the owner's intent, `rejected@agent-skills@owner-intent-entry-test`,
the second on a premise the session supplied, that the decision failed the first three tests, when
the same change had made the second pass. A word acted on past its premise records a decision the
owner did not make, against `goal@the-owner-decides`.

The design this decision did not keep: `rejected@agent-skills@owner-reading-answer-put-back`.

**Relies on:**

- `design@agent-skills@primer-limit`
- `design@agent-skills@questions-go-to-their-authority`

### Something met outside the task takes the first outcome of the primer's table that applies, routed by its authority, unless its fix lies in the installed text or in the checker, or in the machine-local instruction file, and the turn lists every item `##met-outside-the-task-outcomes`

`primer@met-outside-the-task` gives four outcomes, the first that applies. An item that bears on
the work is routed by `primer@question-authority`, per
`design@agent-skills@questions-go-to-their-authority`: what a source, a measurement or the record
answers, the session decides and reports; a fork, a goal or a fact only the owner holds goes to the
owner with a default the work proceeds on, a goal standing as it is meanwhile; a contradiction, or an action that cannot be undone, holds the part of the work
that rests on it, as a contradiction does wherever it is met, per
`goal@the-owner-s-word-is-verified`, and as `primer@owner-word-premise` and the
design skill's material finding say. A fix checkable from the diff alone lands in a commit of its
own; an item whose `Why it matters` and `What would close it` can be written is opened as an
issue; any other is named, with why it is dropped. An item whose fix lies in the installed text or
in the checker goes to the retrospective's workflow file instead of a fix or an issue entry, but the
entry beside a pointer no checked form expresses, per
`design@agent-skills@installed-fix-goes-upstream`. An item whose fix lies in the machine-local
instruction file, per `design@agent-skills@local-file-machine-facts`, is fixed in that file, in
place, and never opened as an issue entry, per
`design@agent-skills@committed-text-names-the-local-file`. The second outcome cannot hold it, since its fix lands in no commit, and an
edit of an instruction changes behaviour. A turn that met anything ends with a section
listing every item and its outcome, the local file's fix listed as fixed in the local file, and a subagent that edits nothing reports each item to the
session that dispatched it, which routes it.

A one-line mention inside a long report is easy to miss: the owner reported seeing an agent find a
small issue, judge it too small for an issue entry, not fix it, and report it in the conversation in
one line, so every outcome leaves a record or a listed line. A fix under the second outcome needs no
word of the owner's: the outcome's test admits only a fix that changes no behaviour, no decision and
no test outcome. The directive sits
in the primer since every session meets something outside its task.

The design this decision did not keep: `rejected@agent-skills@finding-reported-not-recorded`.


**Relies on:**

- `design@agent-skills@questions-go-to-their-authority`
- `design@agent-skills@committed-text-names-the-local-file`
- `design@agent-skills@local-file-machine-facts`

### A turn that decided what the owner could have decided ends with a Decided section `##decisions-reported-to-the-owner`

`primer@decided-section`: a turn in which the session decided something the owner could have
decided ends with a section titled "Decided", one line per decision with its ground, before "Met
outside the task" where both are owed. A design thread closed on its argument, a default the record
answered, a source applied over an answer of the owner, a premortem cause recorded as a tripwire or
dropped, per `design@agent-skills@tripwire-recording-authority`, and a tripwire's wording or scope
changed or a tripwire removed, per `design@agent-skills@tripwire-stands-on-the-standard` and
`design@agent-skills@session-removes-an-excluded-tripwire`, are such decisions; an implementation choice a commit message records is not, unless it turns on a
reading of a goal. A subagent reports its decisions under the same title, and the dispatching
session carries them into its own.


It serves `goal@the-owner-decides`, under which each decision the agents make
that enters the record, and each choice they make on a question that is the owner's, reaches the
owner, who can contest it with a goal, a fact or an argument, and `design@agent-skills@questions-go-to-their-authority` gives
the session many of those decisions. The nearest rival, the commit messages and the pull request,
loses because a decision made and reverted within one session reaches no commit, while the owner
reads the turn. An implementation choice is left out because a list of every choice would hide the
few the owner could have made. The directive sits in the primer since a session of any activity
makes such decisions.

**Relies on:**

- `design@agent-skills@questions-go-to-their-authority`


### A decision that turns on a reading of a goal is reported with the reading it took `##a-goal-reading-is-reported`

In the "Decided" section of `design@agent-skills@decisions-reported-to-the-owner`, a decision that
turns on a reading of a goal names the reading in its line: the goal, the reading
taken and the rival it defeats. It turns on a reading when the goal is its ground against a rival
that another reading of the goal's words would admit, whether the decision closes one way a
question the goal leaves open, of when, how much or by what means, or takes one of two directions;
where the goal's words alone rule the rival out, no reading is taken. A goal states a direction and
leaves such questions to design, per `design@agent-skills@goal-one-meaning-any-breadth`, so a
session often decides by reading a goal, and a line that gave the goal's reference alone would show
the owner a goal applied by its words. The owner asked for the report, from which a reading can be
contested, and reported counting a reading of a goal among the items the owner brings value to. The
reading stated beside a goal reference by a design head, per
`design@agent-skills@standing-argument-in-head`, does not serve: a decision that earns no head
states it nowhere. The rival, asking the owner before each such decision, loses because a question
on which the owner can give only an approval brings little value: a reading closed by an argument is
the session's, and where no argument ranks two readings that move in different directions the
question is already the owner's, per `design@agent-skills@no-instruction-for-a-goal-read-two-ways`.
It adds one instruction on how an agent behaves, admitted per
`design@agent-skills@behaviour-additions-need-real-use` on a behaviour the owner asked for, what a
session lacks without it being any way to tell the owner that it read a goal.

**Relies on:**

- `design@agent-skills@decisions-reported-to-the-owner`
- `design@agent-skills@goal-one-meaning-any-breadth`

### Each rule on design heads has one home, a fragment cut to the act that applies it and hosted by every text whose act applies it, and the primer hosts only the reading of a head `##one-home-for-head-rules`

The rules on design heads are fragments, per `design@agent-skills@shared-text-fragment`, each cut to
the act that applies it, and `FRAGMENT_HOSTS` in `path@agent-skills@src/lib.rs` holds the host
lists, which its tests read:

| fragment | what it holds | its hosts beside the decision-recording skill, the decision-record reviewer and the design-record auditor, which host every fragment below |
| --- | --- | --- |
| `path@agent-skills@fragments/head-entry-tests.md` | the placement tests that put a decision whose reason passes the record gate in a head, the removal of a head that earns none, and the backstop | the development skill, whose implementation meets choices that earn no head, judged with no recording skill loaded, and the planning skill, whose assembly of a plan document gives each decision its entry verdict |
| `path@agent-skills@fragments/function-and-contract.md` | what keeping a Component's function and keeping the contract mean: adapting, a mechanical migration, a change of surface, and an intended consumer | the development and planning skills, beside the entry tests, and the design skill, whose test of bounded work applies the same words |
| `path@agent-skills@fragments/new-member-routing.md` | the routing of a new member of a head by its ground | the development and planning skills, beside the entry tests, and the design-conformance reviewer, which judges a widening of a head |
| `path@agent-skills@fragments/head-ground.md` | the standing argument, the table of what the owner brings and the reading of a ground that cites the owner | the design skill, whose discussion lands what the owner brings |
| `path@agent-skills@fragments/reading-a-ground.md` | the weak form, and what a ground means to a later session | the primer, in `primer@reading-heads`, and the design skill |
| `path@agent-skills@fragments/attribution.md` | what a head, a `rejected` entry, a tripwire and an issue entry attribute to the owner, and how | the issue-tracking, planning, plan-execution and goal-setting skills, which write entries, items and records bound by it, and the transcript reviewer and the tripwire auditor, which judge them |
| `path@agent-skills@fragments/head-shape.md` | what else a head holds, and how it is shaped | none: only a writer or a judge of a head applies it |

The test of one decision, run as the partition step, is
`path@agent-skills@fragments/decision-partition.md`, hosted by the planning skill at the assembly of
a plan document, by the decision-recording skill's section
`skill@knowledge-architect-decision-recording@head-writing` and by the reviewer and the auditor; the
procedure of writing a head, in its order through its final check, is
`path@agent-skills@fragments/head-writing.md`, hosted by that section, the reviewer and the auditor,
which judge a writer's work against it. head-shape.md holds only properties of a finished head,
since the final check runs every binding rule of it on each head as committed, and a step of a
procedure held there would be run as a property; the rules of a `**Relies on:**` list of
`design@model@relies-on-list` are among them. A text whose act applies a rule on design heads, a
text that writes or judges a head among them, hosts the fragment that holds the rule rather than
pointing to it, since a pointer read whole costs the words of the fragment and a lookup the session
may skip, also where one piece of work loads two of its hosts, as bounded work loads the
decision-recording and the development skills: the rules are instructions, which
`design@agent-skills@restatement-size-test` lets reach each text loaded at their act. A
fragment is cut so that each host applies it whole, and a new rule on heads joins a
fragment whose every host applies it whole, an existing one or a new one. Every other text points to
the rules, per `design@agent-skills@restatement-size-test`. The record gate of
`design@agent-skills@record-gate`, which a head passes before these rules place it, is no rule on
heads alone: it binds every statement written for developers, and lives in the primer. The fragments are also the home of two rules on heads
that have no head of their own: present tense, and a decision worth a slug has its own level-three
heading; and of fidelity to the position the owner was shown, read by its direction, whose head is
`design@agent-skills@ruling-read-by-its-direction`.

The rules on what a design head records and how are kept consistent with each other and
applicable, and are read whole where they are needed: one home per rule, one file the build copies
into each host, so no copy is written by hand, no restatement longer than one sentence exists, per
`design@agent-skills@restatement-size-test`, and no two statements of a rule come to contradict, per
`design@agent-skills@no-two-installed-instructions-contradict`.
The rival, restating the rules wherever they are delivered, gives partial copies that drift: an
inventory of the installed text at commit eee5176f, re-taken by a fresh read-only subagent listing
each statement of a rule on heads outside its home at that commit, finds about ten texts restating
parts of the decision-recording skill, with nine inconsistencies between them and it.

The split by act delivers each rule right before the act it shapes: the primer is loaded once at the
start of a session and can dilute in a long one, and
`issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
records that mechanism in real use for another rule of the primer. The primer holds of the rules
only what a session applies where no skill and no agent is loaded: the reading of a head's ground,
which `primer@intent-and-claims`, `primer@question-authority` and `primer@owner-word-premise` apply
at a divergence, a question or a ruling met in any task, and the backstop's trigger, restated in one
sentence with its pointer, since the decision to load the design skill comes before any skill is
loaded; a session that applies that trigger outside every skill below reaches the entry tests
through its pointer. Every other act that applies a rule on heads runs inside a skill or an agent
that hosts it: a recorded decision is partitioned under the planning skill at a plan document's
assembly, or under the decision-recording skill, which `skill@knowledge-architect-bounded-work`
and the harvest load, and written under the decision-recording skill; a choice met while
implementing is judged under the development skill. A read-only survey of the installed text, listing each instruction that reads,
judges or attributes against a head with what is loaded at its moment, re-taken by a fresh subagent
over `path@agent-skills@content/` and `path@agent-skills@fragments/`, finds no other moment that
applies a rule on heads with only the primer loaded, the backstop's trigger aside. The primer's
share, re-taken with `wc -w` over
reading-a-ground.md but its `%%` lines and over the section `primer@reading-heads`, is the cost
`design@agent-skills@primer-limit` admits for what every session applies and no skill delivers at
the moment it is needed.

The rival that keeps the whole section in the primer, read again before recording,
`rejected@agent-skills@head-rules-whole-in-primer`, delivers the rules at the act only through a
reread the session may skip. The rival that makes the whole section one fragment hosted by the
primer and by every writer and judge, `rejected@agent-skills@head-rules-one-fragment`, keeps in
every session's primer the shape rules no act there applies, measured with `wc -w` over
head-shape.md but its `%%` lines, the cost `design@agent-skills@context-cost-of-agent-text` counts.
The rules in the decision-recording skill alone, `rejected@agent-skills@head-rules-in-decision-recording`,
leave the reading of a ground unread at the moments the primer's own sections apply it. The rival
that keeps the entry tests in the primer as well,
`rejected@agent-skills@entry-tests-in-primer-beside-the-reading`, loads them into every session and
subagent, where the acts that apply them run inside the decision-recording, planning and
development skills.


**Relies on:**

- `design@agent-skills@shared-text-fragment`
- `design@agent-skills@primer-limit`
- `design@agent-skills@context-cost-of-agent-text`
- `design@agent-skills@restatement-size-test`

### A piece of information is not restated in a text that reaches a session in the same work as its home, and elsewhere only in one sentence with its pointer, while an instruction may be delivered in each text loaded at its act, whole only as a fragment and by hand in one sentence at most, outside a text of the project's own `##restatement-size-test`

`primer@where-knowledge-goes` holds the rule, with the one-sentence restatement it keeps for a home
that does not reach the session in that work, and points to
`skill@knowledge-architect-agent-configuration@where-text-goes` for a text of the project's own,
which restates no installed instruction, per
`design@agent-skills@project-text-restates-no-installed-instruction`, and, for a scoped
`CLAUDE.md`, no information, per `design@agent-skills@scoped-claude-restates-no-information`. It
binds information, every statement that does not tell an agent how to work, such as what the
project holds. An instruction, a sentence that tells an
agent to do or not to do an act at a moment, carries with it its stated reason and the definitions
of the terms it uses, and may be delivered in each text loaded at the act it governs: whole, only as
a fragment the build copies from one file, per `design@agent-skills@shared-text-fragment`, and by
hand, in one sentence with its pointer at most. For installed text, the home a pointer names is
installed text, per `design@agent-skills@shipped-text-cites-no-entry`. An existing restatement is
removed or converted when a change edits what it says, and no sweep on this rule's own account
converts them all.

The reader scope derives from `goal@each-statement-once-for-each-reader`: two texts written for the
project's developers, which reach the same developer in the same work, do not both state the same
information; one states it, the other at most points to it; an instruction may reach the developer
in each text loaded at the act it governs. A text written for the project's users is no such text,
so the rule binds none. The goal defines information as every statement that does not say how to
work, and its words read two ways on a statement that serves an instruction: the reading taken
counts an instruction's stated reason and the definitions of the terms it uses as saying how to
work, since they say how the instruction is applied, so they travel with it; the rival reading
counts them as information, since neither directs an act itself, and loses on
`design@agent-skills@context-cost-of-agent-text`: an instruction delivered without them is applied
from a pointer, which costs more than the statement delivered at its act, and each fragment that
defines a term it uses would point to that definition from one of its hosts. A definition stated for its own sake, such as an
entry of `primer@coined-terms`, is information.

The one-sentence restatement stays for a home that does not reach the session in that work: the
rival, a directive restated by hand, in more than one sentence, wherever it is delivered, gives the partial copies that
`design@agent-skills@one-home-for-head-rules` measures, and a partial copy drifts, its reader taking
it for the whole. The rival that keeps a one-sentence restatement of information also where the
home reaches the same session loses on the goal above, and on
`design@agent-skills@context-cost-of-agent-text`: the session reads the statement twice, and keeps
two copies true. The rival that keeps one host of an instruction and a pointer in the other, where
one piece of work loads both, loses on the same cost head: such hosts load at separate moments or
one without the other, as `skill@knowledge-architect-bounded-work@task-list` loads each group's
skill when the group starts, so the pointer is followed, or skipped, at the act.

The design this decision did not keep: `rejected@agent-skills@directive-hand-copied-wherever-delivered`.

**Relies on:**

- `design@agent-skills@shared-text-fragment`
- `design@agent-skills@shipped-text-cites-no-entry`
- `design@agent-skills@context-cost-of-agent-text`

### A text of the project's own restates no installed instruction, not even in one sentence `##project-text-restates-no-installed-instruction`

`skill@knowledge-architect-agent-configuration@where-text-goes` states it, and the restatement rule
of `primer@where-knowledge-goes` points to that section for it. A project's root `CLAUDE.md`, a
scoped `CLAUDE.md`, and a skill, an agent or a saved workflow of its own point to an installed
instruction's section. The install copies a fragment into installed texts alone, per
`design@agent-skills@shared-text-fragment`, so a copy in a text of the project's own is written by
hand: it drifts as the hand copies of `rejected@agent-skills@directive-hand-copied-wherever-delivered` did,
and a pin move changes the installed text and leaves the copy as it was, since the install writes
no text of the project's own. The rival, the one-sentence restatement with its pointer that
`design@agent-skills@restatement-size-test` admits by hand, loses there: no copy of an installed
instruction reaches a text of the project's own without that drift.

**Relies on:**

- `design@agent-skills@shared-text-fragment`
- `design@agent-skills@restatement-size-test`

### A scoped `CLAUDE.md` restates no information, not even in one sentence `##scoped-claude-restates-no-information`

`skill@knowledge-architect-agent-configuration@where-text-goes` states it, and the restatement rule
of `primer@where-knowledge-goes` points to that section for it: a scoped `CLAUDE.md` points to the
home of what its Component's work needs. No restatement over the one-sentence restatement with its
pointer that `design@agent-skills@restatement-size-test` keeps for a home that does not reach the
session: the owner ranked a scoped file that holds no copy of information above the lookup its
pointer costs a session, which no goal ranks. What a scoped `CLAUDE.md` holds besides is the row of
the primer's knowledge table, and whether the workflow keeps recommending scoped files is
`issue@check@a-home-for-developer-contracts-outside-agent-configuration`.

**Relies on:**

- `design@agent-skills@restatement-size-test`

### A rule applied at the moment of one activity has its home in that activity's skill, and the primer holds the rules every session applies and points to the others `##rule-home-at-its-act`

`primer@where-knowledge-goes` states it, beside the restatement rule of
`design@agent-skills@restatement-size-test`: a rule that one activity's act applies has its home in
that activity's skill, which reaches the session at that act, and the primer points to it; the
primer is the home of the rules every session applies, such as the record gate of
`design@agent-skills@record-gate`. The primer reaches every session, and each statement it holds
costs every session, per `design@agent-skills@context-cost-of-agent-text`, so it holds only what
every session applies, per `design@agent-skills@primer-limit`; a rule one activity applies is
delivered by that activity's skill, at its act. A rule every session applies may also be hosted, as
a fragment, by a skill whose act applies it whole, since a rule is an instruction, which
`design@agent-skills@restatement-size-test` lets reach each text loaded at its act.

The rival that keeps such a rule in the primer, read again at the act, is
`rejected@agent-skills@head-rules-whole-in-primer`: the primer is read once at the start of a
session and can dilute in a long one, the mechanism observed in real use that the entry records,
and a reread is a pointer the session may skip. The rival that states a rule one activity applies
in both, the primer and the skill, loses on cost: every session that never meets the act reads it in
the primer. Rules on heads are one case of this
decision, split further by act in `design@agent-skills@one-home-for-head-rules`.

**Relies on:**

- `design@agent-skills@restatement-size-test`
- `design@agent-skills@primer-limit`
- `design@agent-skills@context-cost-of-agent-text`

### The size cost of a text is counted in the context of the sessions that load it: every statement loaded costs each session that loads it, and a pointer to follow costs more than a statement delivered at its act `##context-cost-of-agent-text`

The rule is in `primer@where-knowledge-goes`, beside the restatement rule.

`goal@only-what-a-developer-needs-is-written` states that each statement written costs every
session that reads it, and is one more to keep true; the rule counts the cost so, against the
rival under which a statement a session applies to its act costs it nothing, which counted no cost
for a second statement of what the session already holds, and so admitted the copies
`goal@each-statement-once-for-each-reader` excludes. A pointer the session must follow costs more
than the statement delivered at its act, the target read and the risk that the session acts from
memory instead, so the rule counts the sessions that load a text, not its length.

It lives in the primer alone. Every session that writes into the project weighs where a statement
goes, often with the agent-configuration skill unloaded, so the primer reaches the sessions that
apply it. A copy in the texts that host the admission standard, which
`design@agent-skills@restatement-size-test` admits for an instruction, is not made: those texts are
loaded in sessions the primer already reaches, and a delivery moves only where a lapse recurs at one
point of delivery, per `skill@knowledge-architect-agent-configuration@admission-standard`, of which
no instance is recorded for this rule. The rival that keeps it in this repository's root `CLAUDE.md` loses
because every project that installs the workflow weighs where its text goes, and
`design@agent-skills@primer-limit` admits it, since every session weighs where a text goes. Its cost
is the rule's length in every session, re-taken with `wc -w` over its paragraph in the primer's
source.

**Relies on:**

- `design@agent-skills@primer-limit`

### A project skill reaches a session through its own description and through the skill of the activity it serves, with no table mapping it to an installed skill `##no-routing-table`

A project's root `CLAUDE.md` carries no table of which project skill adds to which installed one.
Two mechanisms deliver a project skill at its moment: the harness lists every skill with
its description every session, and the description begins with MUST and names its symptom, per
`skill@knowledge-architect-agent-configuration@shaping-a-skill`; and an axis a project adds to a
review is owed through the skill of an activity whose work the review reads, per
`skill@knowledge-architect-review@review-axes`. A table restates both, and its "adds to" is a fixed
mapping between a project skill and an installed one, which each new kind of link between them
must vary, against `design@agent-skills@capabilities-not-structure`. The fact that defeated it: in
this repository's first agentic-workflow audit, no row of the table delivered anything the
description or the dispatching skill did not, and every finding on the routing side turned on
whether a row was owed. The paragraph that opens the primer's list of installed skills maps no
project skill to an installed one, so it is no table. After an install that changes the installed files, each project skill and
agent is read against the installed text that changed, not against a row.

The design this decision did not keep: `rejected@agent-skills@root-routing-table`.

**Relies on:**

- `design@agent-skills@capabilities-not-structure`

### A project adds to the workflow through skills of its own, never by editing an installed one `##overlay-by-separate-skills`

An installed skill is complete on its own. A project adds its conventions through its own skills,
agents and root `CLAUDE.md`, under its own names. An installed file is compared with the text the
pinned version ships, rendered for the project and line endings apart, and overwritten by the
install, per `design@check@installed-files-compared-by-bytes`, so an
edit to it fails the check and is lost at the next install; a project skill with the same base
name as an installed one would load beside it, not replace it. Where a project skill would have to
contradict an installed one, the installed text is wrong for that project, and the owner reports
it. A project that needs to change one instruction has no means yet:
`issue@agent-skills@patching-an-installed-skill`.

**Relies on:**

- `design@check@installed-files-compared-by-bytes`

### For an activity the installed set covers, its installed skill loads with the project's skills that add to it, and no skill from outside both takes their place `##installed-skill-takes-precedence`

The paragraph that opens the primer's list of installed skills says that a skill from outside the
installed set and the project, which the environment lists for the same activity, never takes the
place of the installed skill and of the project's skills that add to it. A project's own skill loads
beside the installed one, per `design@agent-skills@overlay-by-separate-skills`. The instruction names
no outside skill, per `design@agent-skills@no-external-handoff`.

The ground is `goal@agents-get-a-complete-workflow`: an agent carries each
activity out with the workflow and what its project adds, and needs no instruction from outside
what knowledge-architect provides and what its project adds, so no skill the environment adds takes the place of an installed one for an activity the set
covers. The harness lists a plugin's skill beside the installed ones: both cloud
sessions read for `design@agent-skills@settled-means-recorded` listed a plugin's design-discussion
skill beside `skill@knowledge-architect-design`, the two descriptions opening with one sentence.
Which listed skill a session loads is a behaviour, and no session read showed a plugin's skill
loaded in place of an installed one; the instruction is grounded on the goal where
that evidence of real use falls short of what
`design@agent-skills@behaviour-additions-need-real-use` asks, an exception that head names. The
nearest rival, the installed skill as the one skill loaded, shuts out a project skill whose
description says it loads together with an installed one.

**Relies on:**

- `design@agent-skills@overlay-by-separate-skills`

### A project's own files in the installer's directories carry its name as a prefix `##project-name-prefix`

A project skill, agent or saved workflow is named `<project>-<activity>`, the directory or file
name equal to the frontmatter `name`, or to the `name` of a saved workflow's `meta`, so it is told
apart from an installed one and from another project's. A colon,
as in `<project>:<activity>`, is not used: a subagent's name cannot hold one, and a skill so named
cannot be told apart from a plugin's.

### Setting up stops at a conformant structure, and the move of existing documents is planned work `##adopting-existing-docs`

For a project that already has documentation, the setup skill takes an inventory of it,
proposes a destination for each document, places a document a row of the knowledge table fits,
per `design@agent-skills@questions-go-to-their-authority`, takes the owner's rulings on the others,
and opens one `todo` issue for the move. The move itself is planned work of its own, written under
the planning skill. A migration is a decision with arguments of its own, such as which recorded decisions still hold, and it fits
in one session only for a small project. The issue keeps the old documents beside the new homes
listed as outstanding work, per `design@agent-skills@undesigned-work-is-an-issue`.

**Relies on:**

- `design@agent-skills@questions-go-to-their-authority`
- `design@agent-skills@undesigned-work-is-an-issue`

### A project pins the checker exactly, and its manifest declares the pin `##exact-pin`

A project depends on one exact version of the checker, so moving it is an explicit edit, and the
installed skills move with it. **The manifest declares the
same pin**, in `[project] checker-version`, and every binary that dispatches a command of the
checker refuses to run over a project whose pin it does not satisfy, per `design@check@installed-binary-version-check`, so an install or a build
left behind by a move of the pin is refused at its first command rather than run. `klarch init`
writes the key, per `design@create@init-command`, or the setup skill does by hand, and the setup
skill moves it with the pin.

**Relies on:**

- `design@check@installed-binary-version-check`

### A project runs its pinned checker from inside the project, never from a machine-wide install `##pinned-binary-runs-inside-the-project`

A dependency builds no executable for the project, so a Rust project runs the pinned version
through its maintenance crate, per `design@agent-skills@xtask-pins-checker`, which every Rust target
project carries, per `design@agent-skills@maintenance-crate-ask`; a Rust project that is one package
with no workspace gains a workspace for that crate. A machine-wide install would give two
projects on one machine one version, which is what bundling the workflow into the checker avoids,
per `design@knowledge-architect@binary-bundles-workflow`. A project with an extension runs its own
binary under a name of its own, per `design@check@declared-command`. Two runs are exceptions,
each where no pin exists to run. The binary that runs `klarch init` runs before any pin exists,
from whatever install its user keeps, and writes its own version as the pin, per
`design@create@init-command`. And `klarch history` runs from whatever install its user keeps in a
repository no manifest governs, per `design@check@installed-binary-version-check`: in a repository
whose manifest lies at or below its top level, `history` still meets the version refusal, so no
install at user scope overrides a pin, which is what this head's argument guards.


**Relies on:**

- `design@knowledge-architect@binary-bundles-workflow`
- `design@agent-skills@xtask-pins-checker`
- `design@check@installed-binary-version-check`
- `design@agent-skills@maintenance-crate-ask`

### Every target project has one gates command, whose exit code says whether every gate the project owes passes `##one-gates-command-ask`

One command runs every check a project owes before a merge, runs them all when one fails, and exits
non-zero when any fails, so a verdict is one exit code and nothing is read through a pipe. That
command is an ask, per `principle@ask-by-reliance`, held on this head's argument:
`skill@knowledge-architect-development` runs the project's one gates command before each commit
and reads its exit code as whether every gate passes. Its implementation is the project's; its
recommended shape is `design@agent-skills@gates-convention`.

The nearest rival ships the development skill another mode for a project with no such command, such
as running each gate's command in turn. The ask costs a project one command, written with the
published gates library in the maintenance crate it already carries, per
`design@agent-skills@maintenance-crate-ask`, and the setup skill shows it there. The mode would
serve only a project that does not follow the ask, and `goal@serves-one-kind-of-project` builds
nothing only to serve a state that does not follow an ask, other than what helps a project follow
what knowledge-architect asks and a use outside a target project or where a project does not follow
an ask, which does there what it does for a target project; a second mode of the development skill,
run where a project does not follow the ask, helps it follow no ask and does what no target
project's development skill does, so that admission does not reach it.

**Relies on:**

- `principle@ask-by-reliance`
- `design@agent-skills@maintenance-crate-ask`

### The setup skill recommends the shape of the gates command, a command of the maintenance crate run by the published gates library `##gates-convention`

The gates command of `design@agent-skills@one-gates-command-ask` is, in the shape the setup skill
recommends, a command of the maintenance crate, per `design@agent-skills@xtask-pins-checker`,
`cargo x gates`, run by the published gates library, per `design@knowledge-architect@gates-crate`;
every Rust target project has that crate, per `design@agent-skills@maintenance-crate-ask`. The gates
a project owes are its own list, per `design@gates@a-project-holds-its-gate-list`.

**Relies on:**

- `design@agent-skills@one-gates-command-ask`
- `design@agent-skills@xtask-pins-checker`
- `design@knowledge-architect@gates-crate`
- `design@agent-skills@maintenance-crate-ask`

### The primer asks for `check --staged` after staging and before each commit `##staged-check-before-each-commit`

`primer@checker-model` tells a session to run `check --staged` after staging and before each
commit, and to repair a failing one before the commit, beside the gates command, which judges the
branch before a merge. The command is `check`'s, `design@check@staged-tree-source`. The reason: the
staged tree is the one the commit records, and a file left unstaged, or a change staged in part,
passes a check of the working tree and fails the commit's own, which the gates meet only before the
merge. The primer states it because every adopting project's root `CLAUDE.md` would state it alike,
per `design@agent-skills@primer-limit`; the setup skill asking each root to state it lost on that
test.

`design@agent-skills@behaviour-additions-need-real-use` asks of an addition a behaviour seen in real use, or
asked for by the owner with the lack named. The instruction has no named lack of its own,
so it is an exception to that rule, argued on delivery: without it, no shipped text tells a session to check
before a commit, so a command that judges the commit's tree is used only where a project's own
instructions already ask for it. Its rival, dropping the instruction until a real session shows
the lack, keeps the rule and leaves the command undelivered. Its cost is an instruction no observed
session asked for.

**Relies on:**

- `design@agent-skills@primer-limit`
- `design@check@staged-tree-source`

### The skills name the staged forms of the checker's commands for a commit of part of the working tree `##staged-forms-for-a-partial-commit`

The issue-tracking and planning skills name `index --staged` and `check --staged` for a commit of
part of the working tree. Both commands are `check`'s, `design@check@staged-tree-source` and
`design@check@index-staged-write`. The staged tree is the one the commit records, and a change
staged in part passes a check of the working tree and fails the commit's own.
`design@agent-skills@behaviour-additions-need-real-use` asks of an addition a behaviour seen in real use, or
asked for by the owner with the lack named. The owner asked for the shipped workflow
changes this feature needs, and, on the refusal of `--fix` for a partial commit, named what a
session does instead: run `check` without `--fix`, restricted to the staged tree, and fix the
findings by hand, where fixing an index might need `index` to accept running on the staged
changes. The rival, the skills naming only the working-tree forms, leaves that action
undelivered.

**Relies on:**

- `design@check@index-staged-write`
- `design@check@staged-tree-source`

### A Rust project runs the tools of knowledge-architect it pins, and its other repeated tasks, from one maintenance crate `##xtask-pins-checker`

The maintenance crate of a Rust project depends on the checker, the gates library and the mutation
library, all pinned exactly, per `design@agent-skills@exact-pin`, at the one version of
`design@knowledge-architect@version-lockstep`, which `[project] checker-version` declares, per
`design@check@installed-binary-version-check`, and serves two cargo aliases: `cargo x` for its own
commands, the gates and the hand mutation among them, and `cargo klarch` for the checker's commands,
which it carries under a command of its own through the library of the package `knowledge-architect`, per
`design@cli@the-commands-are-a-library-module`. The gates run through the published library, per
`design@knowledge-architect@gates-crate`, and the checker they run is the one this crate pins; the hand mutation
runs through its own, per `design@knowledge-architect@mutation-command-host`. Both aliases run it in
release mode, as `design@agent-skills@release-maintenance-build` argues of `cargo x`. One crate does what a
crate per tool would otherwise do, and gives the project's other repeated tasks a place, so that
every target project gets its gates and its maintenance commands in one shape, per
`design@agent-skills@maintenance-crate-ask`, where the generic parts that
`goal@generic-tools-and-procedures-are-shipped` has shipped serve it. The cost accepted: building the
gates builds the checker, which the check gate needs anyway, and the mutation library.

**Relies on:**

- `design@agent-skills@exact-pin`
- `design@cli@the-commands-are-a-library-module`
- `design@knowledge-architect@gates-crate`
- `design@knowledge-architect@mutation-command-host`

### The alias `x` runs the maintenance crate in the release profile, apart from what the gates `clippy`, `doc` and `test` build `##release-maintenance-build`

`x = "run -q --release -p xtask --"`, in `path@knowledge-architect@.cargo/config.toml` and in the snippet
of `design@agent-skills@rust-templates-one-home` that gives a project its aliases. Those three gates write
in the dev profile's directory, so none replaces the program that runs them.

In the dev profile one does, wherever two builds of the maintenance crate at one path differ. Here
`cargo build -p xtask` and `cargo test --workspace --no-run` build two, since the features of a dependency
differ between the two selections, and each puts its own there, as
`stat -c %i target/debug/xtask` after each re-takes: two inodes, in turn. Windows refuses to replace a
program that runs, so there the gate `test` fails on "failed to remove file" and "Access is denied",
`rejected@agent-skills@maintenance-crate-in-the-dev-profile`, and under the release profile it passes that
point. A project of the scaffold's shape passes its gates under either alias on the three systems, so the
replacement reaches a project only where its builds differ so. The workflow and the script that take both
are in the message of the commit
"[agent-skills] The maintenance crate's release profile and the one shipped text are recorded, and the maintenance crate's head cites what its one shape stands on".

The claim has a condition. In a project of that shape the gates `check` and `commits` run the maintenance
crate itself, in release: cargo finds it fresh, and leaves it in place, where the gate's cargo reads the
inputs of the cargo that built it. Where it does not, the gate builds it again and replaces it, as two inputs do: a
profile setting given by `--config` to the cargo that built it alone, and an exported `RUSTC_BOOTSTRAP`,
which `design@gates@gates-scrub-rustc-bootstrap` removes from every child. No test of this repository
builds its release `xtask`: `path@testing@tests/scaffold.rs` builds the maintenance crate of another
workspace, the one `init --rust` writes, into a target directory of its own.

The costs accepted: a release build of the maintenance crate after an edit of it or of a crate it links;
the project's own release settings, where they are slow; and no debug assertions in the project's own
maintenance commands.

The nearest rival is a cargo profile for the maintenance crate, which keeps a project's release settings
out and builds its dependencies once more. It loses since the alias `klarch` builds that crate in release
already, in every project of this shape. Two others lost. A target directory of its own is
`rejected@agent-skills@maintenance-crate-in-a-target-directory-of-its-own`. A library that renames or copies the program that runs
loses since the file has two hard links, the second being where cargo links it, as
`stat -c %h target/release/xtask` shows.

### The workspace the setup skill shows builds every dependency at opt-level 1, with no condition `##shipped-dev-profile`

The workspace's Cargo.toml of `design@agent-skills@rust-templates-one-home`, which
`klarch init --rust` writes, per `design@create@rust-scaffold`, holds `opt-level = 1` in
`[profile.dev.package."*"]`, with a comment that names the override for a debugger,
`--config 'profile.dev.package."*".opt-level=0'`. `skill@knowledge-architect-setup@rust-project`
recommends it with no condition.

The table buys a shorter run of the suite, since the dependency code it runs is optimised, at
opt-level 1 rather than 2, which gives no shorter iteration and a longer clean build,
`rejected@knowledge-architect@dependencies-at-opt-level-2`, as
`design@knowledge-architect@dev-deps-opt-level` measures both, with the command that re-takes them.
An edit inside the workspace rebuilds no dependency, so the table costs only a longer clean build,
which a project pays rarely. That cost does not grow with the project's own code, so the choice is
made once and never re-taken. The nearest rival, the same table kept only where a project
measures an iteration shorter with it, loses: it asks every session that sets a project up for a
measurement whose stake is that clean build. The table is a generic part of the project's build,
shipped on the owner's word, as `goal@generic-tools-and-procedures-are-shipped` reserves the take-in
to knowledge-architect's owner. The rival, a sentence in `skill@knowledge-architect-development`,
loses: that skill loads at every change of code, and the table is set once, so every later session
would load a statement its act does not apply, which `goal@only-needed-instructions` weighs. A
project set up before the table shipped meets it in the changelog, as a setting it may add, not as
a change it must make.

**Relies on:**

- `design@knowledge-architect@dev-deps-opt-level`

### The workspace's own crates build at opt-level 1 where its measured iteration, and its CI run where the project has automatic ones, are shorter with it, and on the owner's choice where the two disagree `##workspace-opt-level-measured`

`skill@knowledge-architect-setup@rust-project` has a project whose test suite spends its time in
its own Rust code set `opt-level = 1` under `[profile.dev]` as well, in its text alone and not in
the snippet, and keep it where one development iteration, an edit inside a function body, the
build of the tests and one run of the suite, is shorter with it than without. The section defines
how that iteration is measured: the workspace's level set by `CARGO_PROFILE_DEV_OPT_LEVEL`, which a
cargo started by a test inherits where a `--config` given to the outer cargo does not reach it, and
each level in a target directory of its own. A project that uses automatic CI runs measures a run
of its gates there at each level too, and where the iteration and the CI run point to different
levels, the owner chooses, since no rule ranks a developer's loop against the wait for CI. When the
measurements are taken again is `design@agent-skills@workspace-opt-recheck`.

The standing argument: the workspace's crates at 1 lengthen the build after every edit, and a CI
that rebuilds the workspace's crates on every run pays their optimised build on each run, while
they shorten the suite only by the share of its time spent in the project's own code. So which
level is shorter depends on where the suite spends its time, which differs between projects: in a
project whose suite runs heavy work in its own Rust code the workspace at 1 wins, as the owner
reported of a project of that kind, and the answer moves as a project grows, per
`design@agent-skills@workspace-opt-recheck`. The two can also disagree in one project: in
knowledge-architect's own repository the iteration was shorter with its crates at 1 and the CI run
longer, as the message of its commit "[knowledge-architect, agent-skills] The workspace's crates
stay at opt-level 0 in the dev profile, for the CI run their optimised build lengthens" measures. A
rule on the local iteration alone, `rejected@agent-skills@local-iteration-alone-chooses-the-opt-level`,
the nearest rival of the CI measurement, would then set a level whose cost the project pays on every
CI run without having weighed it. The two nearest rivals of
the rule, the workspace's crates at 1 always and at 0 always, lose to the argument above, since the
answer differs between projects. A project that sets its crates at 1 records its choice as any
measured decision, by the rules on design heads, with the command that re-takes it. The step, and
the CI measurement with the owner's choice, are a generic part of the project's build, shipped on
the owner's word, as `goal@generic-tools-and-procedures-are-shipped` reserves the take-in to
knowledge-architect's owner.

### Every pin move chooses again the opt-level of the workspace's own crates `##workspace-opt-recheck`

`skill@knowledge-architect-setup@moving-the-pin` has every Rust project, whether or not it set its
crates at 1 at setup, re-take the measurements of `design@agent-skills@workspace-opt-level-measured`
at both levels before its gates, and keep the level that head's rule gives.

The standing argument: where the suite spends its time moves as the project grows. In a new
project, the owner reported, the workspace's crates at 0 very likely give the shorter iteration,
and as its features and its suite grow the answer can reverse. So a choice made once, at setup,
goes stale, and it is made again at a later occasion: the pin move, since every adopting project
performs it and its section is read whole each time. That occasion is not the moment
`issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from` asks for, a
practice whose problem appears during work. Its cost is one measurement per pin move: per level, a
clean build, a build after an edit and a run of the suite, and, where the project uses automatic CI
runs, a run there, and a second, warm one where its CI caches the build. The re-check is shipped on the owner's word, as
`goal@generic-tools-and-procedures-are-shipped` reserves the take-in to knowledge-architect's owner.

The pin move happens only when knowledge-architect publishes a version, so the occasion rests on a
premise: the owner reported planning to keep releasing versions in the short term. A long gap
between releases defeats it, and reopens the occasion.

Four rivals lose. The condition judged once, at setup, loses to the argument above: its answer
reverses as the project grows. The development skill's performance step loads at every change of
code, for a statement applied about once per pin move, which `goal@only-needed-instructions` weighs.
A gate that times the suite pays that measurement on every run of the gates. A
tripwire fails the second condition of `skill@knowledge-architect-decision-recording@ruled-tripwires`:
the failure is silent, and its evidence exists only when someone measures it. An occasion that does
not depend on knowledge-architect's releases would beat the pin move, and none is known.

**Relies on:**

- `design@agent-skills@workspace-opt-level-measured`

### Every target project has a maintenance crate whose commands run as `cargo x <command>` `##maintenance-crate-ask`

knowledge-architect asks every target project to carry the maintenance crate of
`design@agent-skills@xtask-pins-checker`, so that a command of the installed text, such as
`cargo x mutate`, names one invocation in every project; every target project is a Rust project
built by Cargo, per `goal@serves-one-kind-of-project`. It is an ask per
`principle@ask-by-reliance`, held on this head's argument: the installed text
names `cargo x mutate`, per `design@agent-skills@hand-mutation-ask`, and a Rust project runs its
pinned checker through the crate, per `design@agent-skills@pinned-binary-runs-inside-the-project`.
The setup skill states it, and offers a Rust project no local install of the checker, which would
leave it with no maintenance crate and a gates command of its own. The local install would serve only a
project that does not follow the ask. `goal@serves-one-kind-of-project` admits making what
knowledge-architect provides usable where a project does not follow an ask, never owes it, and puts
a use that follows the asks first wherever the two compete: a local install offered to a Rust
project by the setup skill competes with the ask that skill states, so the skill offers none. The cost the session accepted: a Rust project that is one package gains a workspace for the
crate. A project with a Cargo workspace or
package of its own writes the crate by hand from the setup skill's blocks, since `klarch init --rust`
refuses one, per `design@create@rust-scaffold`.

**Relies on:**

- `design@agent-skills@xtask-pins-checker`
- `principle@ask-by-reliance`
- `design@agent-skills@hand-mutation-ask`
- `design@agent-skills@pinned-binary-runs-inside-the-project`

### The hand mutation, `cargo x mutate`, is an ask of every target project, within the maintenance crate `##hand-mutation-ask`

Every target project's maintenance crate, which `design@agent-skills@maintenance-crate-ask` asks,
runs the hand mutation of `design@knowledge-architect@mutation-command-host` as `cargo x mutate`,
and the setup skill states it as part of that crate. It is an ask by
`principle@ask-by-reliance`: `skill@knowledge-architect-development` runs the
mutation with `cargo x mutate run`, never by hand, and
`agent@knowledge-architect-adversarial-reviewer` runs its mutations with it, and no other mode is
shipped; this head holds it on its argument, as that rule says of an ask the scope goal does not
name. The rival, the two texts made conditional on the command, ships a second procedure for
showing that a test discriminates, for the state `goal@tasks-a-tool-does-better-are-the-tool-s`
removes: a task that recurs, done by each session's own means where a tool does it. The cost to a
project is one command of a crate it already carries: the crate the setup skill shows depends on the
mutation library, and its main dispatches `mutate`, as `klarch init --rust` writes it, per
`design@create@rust-scaffold`. It is verified by reading, per
`principle@ask-checked-where-cheaper`.

**Relies on:**

- `design@agent-skills@maintenance-crate-ask`
- `principle@ask-by-reliance`
- `design@knowledge-architect@mutation-command-host`

### The setup skill lists every ask of a target project, the checker's rules counted as one ask `##asks-stated-in-installed-text`

`skill@knowledge-architect-setup@asks-of-a-project` lists each ask of
`principle@ask-by-reliance`, and a change that adds, changes or removes an ask
changes the list. The checker's rules are one ask, that the project's tree passes the checker at
its pin: the list does not enumerate them, since the checker reports each one it judges with its
repair, and a list of them in the skill would be a second home that drifts from the checker's.

`goal@serves-one-kind-of-project` guarantees knowledge-architect's working only as far as a project
follows what knowledge-architect asks, so an adopter needs the asks to know whether its project is served, and
`goal@adoption-is-easy` has an adopter find what to do in the documentation. The setup skill is the
text read at adoption, where each ask the checker does not check is verified, per
`design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`. The nearest rival leaves each ask stated in
the head that creates it alone: an adopting project holds none of this repository's record, so the
session that sets it up could not verify an ask it cannot read, against
`principle@installed-text-works-with-what-an-installing-project-holds`.

**Relies on:**

- `principle@ask-by-reliance`
- `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`
- `principle@installed-text-works-with-what-an-installing-project-holds`

### The installed text requires neither continuous integration nor pull requests, and assumes either only inside an offered shape a project takes or leaves whole `##installed-text-requires-no-ci-and-no-pull-request`

Whether a project runs continuous integration and pull requests, and how, is the project's own. No
installed instruction requires either, and none outside an offered shape assumes either. An offered
shape is a part of the installed text, or a file the workflow's setup writes, that a project takes
or leaves as a whole; one for continuous integration or for pull requests may ship. Running either
is no activity the workflow covers.

`goal@serves-one-kind-of-project` lists the conditions a target project holds,
a linear history of its main branch among them, and none names a pull request, continuous
integration or a hosting service, so a project that merges locally and runs no continuous
integration is a target project the workflow serves. The nearest rival is an installed text that
assumes both, as the instructions that
`issue@agent-skills@installed-text-assumes-pull-requests-and-ci` lists still do: the installed text
does not yet conform at those sites, and that issue holds the work. Two target projects, thaum and
rootpoint, merge locally and run neither, per that issue, so an instruction that assumes either
does not apply in them. In a private project with one contributor, continuous integration on pull
requests spends limited minutes, and a pull request brings little value. Making either an ask of
every target project is the second rival, which loses on the same facts: it would ask continuous
integration and pull requests of two target projects that run neither, for the cost above, and no
goal and no head argues for them.

### The installed skills do not mention a project whose name is the installer's namespace `##installed-text-omits-the-prefix-collision`

The installed skills name a project's prefix rule, per `design@agent-skills@project-name-prefix`,
and say nothing of a project whose name is the installer's namespace. Outside this repository the
collision is unlikely, and a rule for it in the shipped text would be read by every installing
project. The owner reported that risk very small outside this repository.

**Relies on:**

- `design@agent-skills@project-name-prefix`
