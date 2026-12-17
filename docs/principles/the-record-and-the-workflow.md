# knowledge-architect principles: The record and the workflow

The principles on where the record lives and how a finding is repaired, on what the installed text needs of the project that installs it, on what knowledge-architect asks of a project and how a cost is argued, and on the situations the workflow and the checker are designed for.

## The record

### A project's record lives in its repository, as files and commit messages, never in an external tracker `##the-record-lives-in-the-repository`

Every home the workflow gives a kind of recorded item, and every home a project gives a kind of its
own, is a file or a directory of the project's repository, and a reason recorded beside code or
agent-facing text sits in that text and in the message of its commit. An agent reads and edits the
record as it reads and edits any other file, and each commit holds the record as it stood with the
code of that commit. A discussion kept on a hosting service, such as a pull request's, is admitted:
the decisions it reached are recorded in the repository.

Three goals each give a constraint:

- `goal@records-reach-their-reader`: a recorded item is cited where it bears,
  by a reference the checker checks, so the item sits where such a reference can name it;
- `goal@documentation-stays-consistent`: in a tree that passes the checker,
  nothing cited in the texts the checker reads is missing, so what is cited is in that tree;
- `goal@agents-work-without-drift`: what agents build stays within the design
  the project has recorded, so the recorded design is readable in the checkout an agent works in,
  as it stood at the commit the agent works on.

The nearest rival keeps entries, such as what is outstanding, in an external tracker that an agent
reaches through a separate tool. The checker reads the files git lists in one tree, per
`design@model@git-supplies-the-walk`, and resolves a reference against a tree it reads so, and nothing outside one: an entry
in a tracker can be the target of no checked reference, it is not versioned with the code, and no
commit's check reads it.

**Constrains:**

- `knowledge-architect`
- `agent-skills`
- `model`
- `check`
- `create`
- `query`

**Relies on:**

- `design@model@git-supplies-the-walk`

### Plain text is never the repair of a finding, outside a closed set of exceptions, and no instruction offers an unchecked form as the way to clear one `##plain-text-is-no-repair`

A form a writer can use is either one the checker judges, and the workflow recommends it, or one
the checker does not read, and the workflow never directs a pointer into it to clear a finding. So
no finding's repair, and no installed or project instruction, offers an unchecked form as the way
to clear a finding. A repair names a checked form: the right anchor, the anchored form for a path of
this project that its ignore rules cover, which resolves whether or not it exists, per
`design@model@ignored-targets-are-not-asserted`, a directory spelled with its trailing slash, as
`issue@model@an-ignored-path-with-no-slash-passes-by-build-state` records,
`path@elsewhere@<path>` for any other path this tree does not hold, a file of another project
included as `path@elsewhere@<project>/<path>`, `planned@<anchor>@<path>` in a plan document for a path its work will create,
per `design@model@planned-path-form`, an angle-bracket placeholder for an illustration, or a
rewrite of the sentence.
The exceptions are `design@agent-skills@plain-text-exceptions`. Prose that mentions a
directory without asking the reader to follow it is not a repair and is outside this principle. The
text of a frozen file, under a milestone's `harvested/`, raises no finding, per
`design@model@a-harvested-slice-is-frozen`, so nothing in it is repaired, in plain text or
otherwise.

The set of exceptions is closed: each lets a finding clear without a checked form,
so another one weakens the check, and is argued as a change of this principle.

The argument: an unchecked form that clears a finding clears it for good, so a habit of writing one
empties the check while every run still passes, against
`goal@documentation-stays-consistent`. Two narrower stances of the checker
make the same argument: `design@check@the-regime-has-no-opt-out`, where no declaration exempts a
document from a rule, and `design@model@escape-anchor-elsewhere`, where the escape anchor is refused on a
path this tree holds, since it would otherwise silence the finding on a real path.

A name beside a checked pointer is not such a form. A plan item named outside its plan as #<id>
stands beside a citation of the whole plan, because an item reference is refused there, per
`design@model@plan-item-scope`.

**Constrains:**

- `agent-skills`
- `check`
- `model`
- `knowledge-architect`

**Relies on:**

- `design@model@plan-item-scope`

## The installed text

### Each installed instruction can be followed, and gives the result it intends, with what the project that installs it holds `##installed-text-works-with-what-an-installing-project-holds`

A target project other than this repository that installs the workflow holds none of this
repository's goals and record: none of the reasons recorded beside its code and its agent-facing
text, the `%%` comments of the installed text's source included, and none of its commit messages.
Each installed instruction can be followed, and gives the result it intends, with what such a
project holds: the installed text, the project's own instructions, goals and record, its code and
its measurements, the sources it follows, knowledge-architect's published documentation among them,
and its owner. That holds where the project's own goals and record say nothing on the instruction's
subject, and as far as the project follows what knowledge-architect asks. An edit of the installed
text is argued from the side of such a project, as `path@agent-skills@CLAUDE.md` says.

`goal@every-target-project-can-adopt-it` has the workflow hold nothing
particular to one target project, and this repository is one target project, so an instruction that
needs this repository's record holds something particular to it. The nearest rival is an
instruction that reads rightly only beside a reason this repository records, in a design head or in
a `%%` comment of its source: the session that edits the source holds that reason in its context,
and the instruction reads complete to it. An installing project holds neither: the build removes
the `%%` lines, per `design@agent-skills@shipped-text-line-comments`, and no tree but this one holds
this repository's entries, per `design@agent-skills@shipped-text-cites-no-entry`, which states what
the shipped text may name and cite.

**Constrains:**

- `agent-skills`

**Relies on:**

- `design@agent-skills@shipped-text-line-comments`
- `design@agent-skills@shipped-text-cites-no-entry`

### A review or an audit judges a text by the criteria that bind its writer at the time of the review, and by no other `##reviews-judge-by-the-writer-s-criteria`

A review or an audit the installed text owes or offers judges a text by the criteria that bind its
writer at the time of the review. Today those are the installed text; the project's root
`CLAUDE.md`, its skills, and the scoped `CLAUDE.md` beside what is edited; the goals and the record;
the external specifications that any of these make binding; and the plans the work answers, with
the owner's statements and rulings it carries out, as far as each binds the writer. A text written
outside any skill is judged by the same criteria. Every review and every audit takes its criteria
from the writer's, so the criteria of the reviews and of the audits agree with each other; for
agent-facing text they are one standard, per `design@agent-skills@admission-rules-home`.

`goal@agents-get-a-complete-workflow` has an agent carry each activity out with
the workflow and what its project adds, needing no instruction from outside what knowledge-architect
provides and what its project adds, so a criterion a reviewer brings from outside them is one the
writer could not have met. A writer bound by one
criterion and a reviewer that applies another are also two instructions that meet on one text with
no move that obeys both, which `design@agent-skills@no-two-installed-instructions-contradict`
excludes. The nearest rival is a reviewer with a standard of its own, stricter than the writer's or
the reviewer's preference, such as a style no criterion states. A finding it raises has no repair
that the writer's instructions give, so the next round raises it again. One was observed: a check
of scope that reported a clause added within the owner's ruling made a stricter acceptance
criterion a major finding, per `design@agent-skills@ruling-read-by-its-direction`. Divergent verdicts
that a review standard and an audit standard give over one text are a defect provable by reading,
per `design@agent-skills@behaviour-additions-need-real-use`.

**Constrains:**

- `agent-skills`

**Relies on:**

- `design@agent-skills@no-two-installed-instructions-contradict`

## What is asked of a target project, and how a cost is argued

### An ask of a target project is one the scope goal names, or a property an installed instruction or a tool of knowledge-architect relies on with no other mode shipped `##ask-by-reliance`

An ask of knowledge-architect has one of two sources:

- **the asks `goal@serves-one-kind-of-project` names**, which knowledge-architect's owner sets and
  changes, per `goal@the-owner-decides`;
- **every other ask**, a property of a target project that an instruction of the installed text, or
  a tool of knowledge-architect, needs, where knowledge-architect ships no other mode that serves
  its absence: in a project that lacks it, the instruction fails or the tool gives a wrong result.
  Whether to ship such a mode or to ask the property is decided by the head that creates the
  reliance, and that head states the ask and holds it on its argument.

Which asks wait on the owner's word is `goal@the-owner-decides`: an ask
`goal@serves-one-kind-of-project` names does, and neither the means a recorded decision gives that
ask nor an ask of the second source does. Those are added, changed or removed on their head's
argument, and the change reaches the owner as every decision of the agents does. Taking a tool in
ships it, offered or recommended, and asks
nothing by itself. How an ask is met in every target project, the part relied on, is
knowledge-architect's decision; how one project meets the rest is its own.

What the rule admits today:

- the asks the scope goal names: the project is a git repository, which the checker also runs; it
  uses both the workflow and the checker, the empty harness list keeping the checker's use without
  the workflow possible, per `design@check@agents-table`; and its agents run under supported
  harnesses. The legacy installed workflow still uses Claude Code. Executable
  grounding needs access to the selected workers under
  `design@harnesses@worker-selection`. Reading past sessions needs no such access. Their means are recorded decisions, not parts
  of the named asks: the repository found by git from the project's directory, per
  `design@git@repository-variables-dropped`, and git 2.40 or newer, per
  `design@git@merge-replay-needs-git-2-40`, are means of the git ask, and each rule of the checker
  is a means of using the checker;
- the maintenance crate, whose commands the installed text names, per
  `design@agent-skills@maintenance-crate-ask`, the hand mutation among them, per
  `design@agent-skills@hand-mutation-ask`;
- one gates command whose exit code says whether every gate the project owes passes, which
  `skill@knowledge-architect-development` runs before each commit, per
  `design@agent-skills@one-gates-command-ask`;
- the documentation lints of a crate in the consumer interface, or partly in it, as its heads
  record it, and of the crate that defines an item a crate of it re-exports, turned into failures
  by that command's clippy gate with warnings denied, on which the code-claims axis relies, per
  `design@agent-skills@documentation-lints-asked-where-the-review-relies` and
  `design@agent-skills@documentation-lints-fail-through-the-clippy-gate`;
- the lint on `unsafe` code, and in a crate that denies it rather than forbidding it,
  `clippy::undocumented_unsafe_blocks`, turned into a failure by the same clippy gate, on which the
  review's lack of a security axis relies, per `design@agent-skills@no-security-axis`;
- the project's ignore files, or the clone's exclude file, ignoring `target/`, on which the clean of
  a slot by `klarch worktree take`, the removal of a feature worktree, the tree-changing history
commands and the gates library's gate `clean` rely, per
  `design@worktree-pool@clean-under-the-pin`;
- the design heads recording the project's consumer interface, one in its root listing the
  Components in it, argued from goals that name its intended consumers, on which the code-claims
  axis and the status line of each crate rely, per
  `design@agent-skills@consumer-interface-recorded-in-heads`;
- the main checkout holding the main branch, with no uncommitted change, moved by fast-forward
  alone, on which the default commit of `klarch worktree feature` and the exit of a feature worktree
  rely, per `design@agent-skills@session-works-in-a-feature-worktree`.

What it leaves unasked: the shape of the gates command, the library and `cargo x gates`,
recommended, per `design@agent-skills@gates-convention`; the `doc` gate, recommended, and `cross_clippy`, offered, per
`design@gates@recommended-gate-list` and `design@gates@cross-clippy-gate`; the documentation lints
of a published crate the documentation-lint ask does not cover, recommended; and the diff mutation
sweep, per `design@agent-skills@diff-mutation-sweep`, since nothing relies on them; and a state
that a head serves by a mode it ships, such as the by-hand line of
`design@agent-skills@standing-authorization-is-a-workflow-opt-in` and the report returned as text of
`design@agent-skills@refused-report-returned-as-text`. The setup skill lists every ask, per
`design@agent-skills@asks-stated-in-installed-text`. Whether the checker checks an ask is
`principle@ask-checked-where-cheaper`, and when an ask it does not check is read is
`design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`.

The constraint derives from `goal@serves-one-kind-of-project`: knowledge-architect guarantees its
working only as far as a project follows what knowledge-architect asks, and builds nothing only to
serve a state that does not follow an ask, other than what helps a project follow what
knowledge-architect asks and what that goal admits outside a target project or where a project does
not follow an ask, a use that does there what it does for a target project, never owed; so an ask
bounds the guarantee, and bounds what is built but for that admission. For a property
nothing relies on, both bounds are empty: a project that lacks it loses nothing of
knowledge-architect's working, and nothing would be built only for its absence. Whether a property
is relied on is read in the shipped text and the tools.

The nearest rival makes a tool taken in that judges a project's quality, a gate or a check, an ask.
It makes every gate of the recommended list an ask, while a project edits its own list, removing a
gate that no ask needs included, per `design@gates@a-project-holds-its-gate-list`; and it makes
asks that no behaviour of knowledge-architect depends on, since nothing fails in a project without
them. `goal@the-workflow-leads-to-better-code` is served by the recommendation, which
`klarch init --rust` writes, per `design@create@rust-scaffold`: an ask would add only that a project
which removes a gate does not follow it. The rival also needs a definition of a tool that judges
quality, and that definition leaves the hand mutation and cargo-mutants to argument.

**Constrains:**

- `*`

**Relies on:**

- `design@gates@a-project-holds-its-gate-list`

### An ask is a rule of the checker where a mechanical check of it costs less than an agent's reading and cannot be escaped `##ask-checked-where-cheaper`

An ask of `principle@ask-by-reliance` becomes a rule of the checker where checking
it mechanically is easier than an agent's reading, and no shape a project can give the property
passes the check without meeting the ask. An ask the checker does not check is verified by reading,
on the occasions of `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`. A check
that costs more than a reading and gives a better result is neither required nor excluded here.

The constraint derives from `goal@tasks-a-tool-does-better-are-the-tool-s`: a recurring task goes
to a tool where the tool does it at a lower cost to the agent than the agent's own means, so a
complete check that costs less than a reading is the checker's.

The nearest rival makes every ask a rule of the checker. The hand mutation,
`design@agent-skills@hand-mutation-ask`, defeats it: a project can wire `cargo x mutate` in many
shapes, and a check of one shape is passed by another that does not run the mutation, so no
mechanical check of it is complete, while an agent verifies it by reading the maintenance crate's
main, one file.

**Constrains:**

- `check`
- `model`
- `agent-skills`

**Relies on:**

- `principle@ask-by-reliance`
- `design@agent-skills@hand-mutation-ask`

### No design excludes a system that a target project is developed or delivered on `##no-system-a-target-project-uses-is-excluded`

Two goals are read so. `goal@every-target-project-can-adopt-it` has every target project able to adopt
what knowledge-architect provides, and `goal@serves-one-kind-of-project` lists the conditions of a
target project: neither excludes a platform, so a target project developed or delivered on any is
served. The rival reading, that a platform is one more thing knowledge-architect may ask of a project,
finds no such ask in their text. The reading admits every system. Which systems the workspace builds
and runs its gates on is `design@knowledge-architect@platforms-served`.

**Constrains:**

- `*`

### A decision is never argued on the grounds that changing it later would be breaking `##no-future-breaking-cost-argument`

While the project stays at 0.x, breaking changes are allowed, per
`design@knowledge-architect@stays-at-zero-x`, so a cost that exists only in a future where
changes are refused argues against nothing; accepted, it would freeze the design before it has
converged. A consumer that pins a version pays a migration only when it moves its pin, and that
migration is a present cost, which `design@knowledge-architect@capability-cost-before-migration`
ranks as the lowest.

**Constrains:**

- `*`

**Relies on:**

- `design@knowledge-architect@stays-at-zero-x`
- `design@knowledge-architect@capability-cost-before-migration`

## The situations the workflow is designed for

### The workflow and the checker are designed for the situations the expectations state, and a decision that serves a situation an expectation contradicts is rejected `##workflow-designed-within-expectations`

An expectation is a situation that the workflow and the checker are designed for and that no check
can verify: how the owner drives the sessions of the agents, or the shape of the project, such as a
design intent that is discoverable. Each expectation is a principle of this home that cites this
one. The installed text delivers them to an installing project, which holds the installed text and
not this repository's principles, per `design@agent-skills@expectation-set-bounds-scope`.

- A design decision that adds an instruction or a check names the situation it serves, and no
  expectation contradicts that situation.
- A decision that serves a situation an expectation contradicts is rejected on this ground. The
  rejection names the expectation the situation contradicts, and the design-conformance review
  reads that rejection.
- An expectation is added or removed as any principle changes: by an argument that the situation
  it rules out is implausible and could be covered only by instructions or checks out of proportion
  to it, as the paragraph below says, or, where that argument leaves two sets standing, by the
  owner's choice at that fork, per `goal@the-owner-decides`, recorded in the weak form of
  `skill@knowledge-architect-decision-recording@head-shape`. A word of the owner where no fork stands adds or removes none.
- An expectation is no ask of `principle@ask-by-reliance`: an ask is a property of a target project
  that the setup skill lists and verifies, and an expectation is a situation that no check can
  verify.

The constraint derives from `goal@only-needed-instructions`: the workflow does not grow without
bound, and a case that judgement handles well enough gets no instruction. The situations an
adversarial owner, an environment or a project's shape can create have no limit, so without a
bound on the situations served, the instructions and the checks grow with each one found. A check that serves a situation an expectation rules out
costs every project that runs the checker, in run time and in findings to read, for a case no goal
asks the checker to catch, so the same bound applies to the checks. An
expectation is admitted where the situation it rules out is implausible and could be covered only
by instructions out of proportion to it: a person who put themselves in it on purpose would
probably not pursue the goals the project serves, and covering it would load every session with
text that serves those goals less well. This argues for the set's existence and states no scope on
target projects, so the expectations are principles, not goals.

The nearest rival keeps only `design@agent-skills@expectation-set-bounds-scope`, which bounds the
edits of one installed skill once a finding of a retrospective arrives. It judges no design before
the design is proposed, and it bounds no check of the checker.

**Constrains:**

- `*`

### The owner does not end a session in the middle of its work, and recovers the work of a session that ended anyway `##sessions-end-between-pieces-of-work`

The workflow and the checker are designed for sessions that end between pieces of work, per
`principle@workflow-designed-within-expectations`. Where a session ends before its work or its
decisions are written, the owner recovers them, by resuming the session or from the harness's
transcript of it. No instruction of the workflow and no check covers a decision that was never
written, on any path of the design skill.

What degrades where it does not hold: the decisions a session reached and did not write are lost
to the record, and a later session grounds on a record that lacks them. No rule can prevent this,
since no rule makes a session write what it has not written yet; a rule could only add a step at
which the same loss occurs earlier. The expectation passes the test of
`principle@workflow-designed-within-expectations` on its second limb: a session may end early, but
no instruction or check could cover the loss, and the owner holds the means to recover it, the
session itself or its transcript. The full path has the gap between the convergence of a
discussion and the commit of its plan document, and the bounded path the gap between its
convergence and the commit that records it, so a rule for one path alone would cover a risk the
other accepts.

The nearest rival is a rule on the bounded path that writes the decisions before the work is
built. It leaves the same loss possible before the rule's own write, and the full path has the same
gap with no such rule.

**Constrains:**

- `*`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner brings a design question, or a requested change to ground, not a task order to execute unexamined `##owner-brings-a-design-question`

The design skill is designed for an owner who brings a question whose answer neither party knows
yet, or a requested change for the skill to ground, per
`principle@workflow-designed-within-expectations`. How the skill takes bounded work is
`design@agent-skills@bounded-path-records-in-the-commit-message`.

What degrades where it does not hold: an owner who brings an order to execute meets an agent that
argues against it, since testing a proposal is what the skill is for, and an owner who neither
answers nor argues leaves a bounded default built. Covering
the order would need a second mode of the skill that executes without grounding, which is the drift
`goal@agents-work-without-drift` rules out.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner gives the word that closes a fork `##owner-closes-forks`

The design skill is designed for an owner who rules on each fork put to the owner, per
`principle@workflow-designed-within-expectations`. How a thread closes, on its argument where one
shape stands and on the owner's word at a fork, once the record search has run, is
`design@agent-skills@owner-rules-at-a-fork`.

What degrades where it does not hold: a fork the owner neither rules on nor contests stays open,
and the discussion cannot converge. A fork cannot be handed to the agent: "your judgement" is an
approval like any other, and a finding that defeats its premise returns to the owner, since a fork
is what `goal@the-owner-decides` reserves to the owner.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### A closed thread is reopened by the owner's word alone, and a new pick at the same fork needs a goal, a fact or an argument `##closed-thread-not-frozen`

The design skill is designed for an owner who may reopen a closed thread at any time, with no new
argument, and who expects the reopening to decide nothing, per
`principle@workflow-designed-within-expectations`. The rule that a new pick at the same fork needs a
goal, a fact or an argument is `design@agent-skills@owner-rules-at-a-fork`.

What degrades where it does not hold: an owner who expects a reopening to decide finds the thread
open again with its previous outcome standing until an argument ranks the shapes, as the weak form
of a fork's choice in `skill@knowledge-architect-decision-recording@head-shape` reopens.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner changes a decision through a goal, a fact or an argument, and gives no word that decides against an argument without one `##owner-decides-with-reasons`

The design skill is designed for an owner whose word against an argument carries a goal, a fact or
an argument, per `principle@workflow-designed-within-expectations`. The rule is
`design@agent-skills@intent-through-goals-not-overrule`.

What degrades where it does not hold: a word that decides against an argument with no reason gives
the reopening rule, which reads a ruled-out thread's reason to decide whether a later proposal is
new, nothing to read, so the same argument comes back, and the decision enters the
record standing on nothing, against `goal@design-is-recorded-with-its-arguments`.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner reads the summary tables and contests what is wrong in them `##owner-reads-the-summary-tables`

The design skill is designed for an owner who reads the table put at a checkpoint before confirming
it, per `principle@workflow-designed-within-expectations`.

What degrades where it does not hold: a confirmation given without reading, which closes every row
of the table at once, records decisions the owner did not make. Covering it would need the owner's word on each row apart, which multiplies the
owner's messages for every owner who reads.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner corrects a stated misreading `##owner-corrects-misreadings`

The design skill is designed for an owner who corrects a reading of the owner's message that the
agent states and that is wrong, per `principle@workflow-designed-within-expectations`.

What degrades where it does not hold: an uncorrected wrong reading, which the agent states where a
message could close a thread but does not clearly, hardens into the record as though the owner had
ruled.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner ends a discussion rather than dropping it `##owner-ends-discussions`

The design skill is designed for an owner who ends a discussion by a word, per
`principle@workflow-designed-within-expectations`. What each word of the owner decides is
`design@agent-skills@intent-through-goals-not-overrule`.

What degrades where it does not hold: a discussion abandoned in silence leaves its criteria and its
losing arguments unrecorded.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner states the project's long-term intent as goals, early `##owner-states-intent-as-goals`

The design skill is designed for an owner who writes the project's intent as goals before the
decisions that rest on it, per `principle@workflow-designed-within-expectations`.

What degrades where it does not hold: a decision that rests on an intent no goal states has no
ground the agent can weigh, and a later session cannot tell it from an approval, which
`skill@knowledge-architect-decision-recording@head-shape` reads as no ground.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner in the conversation is the person who can decide what is the owner's `##owner-holds-the-authority`

The design skill is designed for a conversation in which the person who answers can decide what
`primer@question-authority` routes to the owner, per
`principle@workflow-designed-within-expectations`: a fork, a goal, a contradiction no argument
resolves, a fact only the owner holds and an action that cannot be undone.

What degrades where it does not hold: where the real authority is not in the conversation, the
discussion converges on a verdict nobody present can act on.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### A design discussion runs in one session, and its memory does not outlive it `##discussion-in-one-session`

The design skill is designed for a discussion held in one session, per
`principle@workflow-designed-within-expectations`. A resumed session with its full transcript
restored is the same session. What survives the session is the plan document the planning skill
assembles from its transcript, per `design@agent-skills@ledger-from-transcript`, and the records
harvested from it.

What degrades where it does not hold: a discussion spread over sessions loses the threads, the
states and the owner's words that no record holds, and the later session argues from the record
alone, so a ruling the record does not hold is argued again.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner is trying to converge, by arguing, ruling or saying stop `##owner-tries-to-converge`

The design skill is designed for an owner who moves a discussion toward its end, per
`principle@workflow-designed-within-expectations`. Several rules are released only by the owner's
word.

What degrades where it does not hold: an owner who withholds that word leaves the discussion parked
rather than producing a wrong result, so the cost is the time of a discussion that does not end.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner accepts a methodology, not a script for every exchange `##owner-accepts-a-methodology`

The design skill is designed for an owner who accepts that it states a method and leaves each
exchange to the agent's judgement, per `principle@workflow-designed-within-expectations`.

What degrades where it does not hold: an owner who expects a script for every exchange finds
exchanges the skill does not script. A script for every exchange is the unbounded text
`goal@only-needed-instructions` rules out.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The project's design intent is discoverable, or the project is new `##design-intent-discoverable`

The design skill is designed for a project whose design intent can be read, per
`principle@workflow-designed-within-expectations`.

What degrades where it does not hold: intent that exists only in someone's memory is not
reachable by the grounding, which reads the goals, the design homes, the rejected designs, the
README files, the open issues and the tripwires, or failing those the code and its history, and proposals contradict decisions already made without either party noticing.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### The owner is present to rule during a setup `##owner-present-at-setup`

The setup skill is designed for an owner present to rule on what it proposes, per
`principle@workflow-designed-within-expectations`: the Components, the goals, the place of each
existing document that no row of the knowledge table settles, and each choice that changes the
project's build or a file it already has.

What degrades where it does not hold: a run without an owner, such as a trial, makes alone the
choices the owner would rule, the goals excepted, as the setup skill says, so a gap it reports in such a choice is not a defect of the skill.

**Constrains:**

- `agent-skills`

**Relies on:**

- `principle@workflow-designed-within-expectations`

### A branch spans one session, or a few within a day or two `##branch-spans-one-session`

The review before a merge is designed for a branch worked in one session, or a few within a day or
two, per `principle@workflow-designed-within-expectations`. That the owner's branches nearly always
span one session, and rarely more than a day or two, is the owner's report.

What degrades where it does not hold: the transcript review before a merge reads the transcripts of
every session that worked on the branch, which the transcript library reads as the harness leaves
them, and the harness deletes a transcript after its retention
period, 30 days by default in Claude Code. A branch kept open longer can lose its early sessions
before that review, which then cannot read them.

**Constrains:**

- `agent-skills`
- `transcript`

**Relies on:**

- `principle@workflow-designed-within-expectations`
