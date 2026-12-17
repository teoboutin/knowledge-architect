# Agent skills design: How the installed text changes

## How the installed text changes

The measurements and incidents these entries cite were taken in the designing-together repository,
whose record is docs/decisions.md on its branch next. A figure is taken again from that record with
`git show next:docs/decisions.md`, run in that repository.

### A decision about the installed text earns a head only by an entry test or by keeping two parts of the workflow consistent, and a rewording earns none `##instruction-record-is-minimal`

A decision about the installed text is recorded only where its reason passes the record gate and an
entry test of `skill@knowledge-architect-decision-recording@what-earns-a-head` places it, such as a reason several installed texts must respect, or where it keeps two parts of
the workflow consistent, which `design@agent-skills@no-two-installed-instructions-contradict`
requires, an instance of the second entry test, since each of the two parts respects the reason;
the reason of any other decision is recorded beside its text where it passes the record gate of
`design@agent-skills@record-gate`, and in the message of its commit where
`design@agent-skills@commit-carries-a-reason-the-files-cannot-tell` sends it. A rewording, and the rationale for how one instruction
is phrased, is not recorded. Such proposals can be made without bound, unlike a technical decision,
which costs implementation work. The commit message carries a rewording's argument.

The owner's intent earns no head of its own: it is a goal where it states a purpose of the
project, a scope that bounds one or a ranking between two, per
`design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`; an argument, on its merits, or the
owner's ranking at a fork in its weak form, per `design@agent-skills@fork-choice-names-whose-ranking-it-was`, is
recorded in the head a placement test admits, and beside its instruction otherwise, where it passes
the record gate. An approval of the
agent's proposal is no ground.
Two parts of the workflow are installed texts, or an installed text and the checker it must agree
with, as the planning skill's sections agree with what `check` checks; a decision of this
repository alone is not one, since the installed text names none of this repository's conventions.
Installed texts alone would leave a skill free to disagree with what the checker enforces, which an
adopting project meets as a check that fails on a document the skill told it to write. A reason that passes the record gate and no
placement test goes in a `%%` comment at the instruction it explains, per
`design@agent-skills@shipped-text-line-comments`, and one that fails the gate in its commit message
alone.


**Relies on:**

- `design@agent-skills@no-two-installed-instructions-contradict`
- `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`

### An instruction about how an agent behaves is added to agent-facing text only on evidence from real use `##behaviour-additions-need-real-use`

A defect provable by reading is repaired on reading, and an instruction about how an agent behaves
is added only on evidence from real use. Real use originates such an addition: a behaviour seen in a
real session, produced unprompted or asked for by the owner mid-session, with the owner naming what
the session would have lacked without it, and a one-sentence statement of the mechanism that
produced the need. An unprompted behaviour shows the gap, not the wording that fills it. A finding
of a review or of an audit originates an edit only where its defect is provable by reading: a
contradiction, a broken trigger, a factual error, an instruction whose words allow two acts, a
provable gap, divergent verdicts that a review standard and an audit standard give over one text of
the project, a statement that fails the need test of `design@agent-skills@statement-names-an-act`,
or a statement placed against the shape of a change, of a kind of
`design@agent-skills@root-cause-repair`: two homes for one moment, a statement kept for an unneeded
one, an instruction away from its moment or a group split apart, each shown by the statements quoted
and the act that applies them, against a rule that binds the writer, as the need test's failure is;
none predicts how an agent behaves. **A text that fails a goal is no class of its own.** A goal
states a direction and leaves when, how much and by what means to the design, so a reading that
finds a text failing a goal finds one of those classes, such as a contradiction with the goal's
words, or predicts how an agent would behave, the case the rule holds to evidence: read widely, the
class would admit every instruction a session derives from a goal. A provable gap predicts no
behaviour: it is an input that an act needs, that no text supplies and that judgement cannot derive,
since it is a fact fixed elsewhere, such as a format the checker enforces, a name or a path. So a
reading admits its fill, and the fact the gap names determines the fill, so the session writes it in
every activity, per `primer@question-authority`. The rule is scoped to an addition about how an
agent behaves because its argument is that a predicted behaviour is unreliable evidence, and a fact
that no text gives is no prediction. A finding that predicts a behaviour is parked as an issue,
which states what a real session would have to show. Published literature and synthetic scenarios
originate no edit, a written example of divergent verdicts among them, and no run is built to
observe how an agent follows the workflow's instructions, per
`design@agent-skills@synthetic-evidence-not-built`. The installed workflow applies this admission rule more broadly
than `goal@the-workflow-improves-through-real-use` requires. It covers
every installed skill and every installed agent, a reviewer agent growing the same way, one
predicted check at a time, and a project's own agent-facing text alike: neither part of its
argument, that a predicted behaviour is unreliable evidence and that rules grow one per interaction,
depends on who ships the text, and a project's own text exempt would let its writer admit what the
audit refuses. The rule is stated in
`skill@knowledge-architect-agent-configuration@admission-standard`, per
`design@agent-skills@admission-rules-home`. The evidence behind it comes from one skill, and the
skills and agents forked from thaum have not been edited under it, so a text that needs a different
standard argues its exception. Two exceptions are argued in heads of their own,
`design@agent-skills@staged-check-before-each-commit`, and
`design@agent-skills@installed-skill-takes-precedence`, whose ground is a goal.

### An installed skill's text carries no size budget `##no-size-budget`

The skill text carries no size budget: an edit is judged on whether it changes behaviour, and two
real sessions held the design skill's full ledger discipline at several hundred lines without
drift.

### No run is built to observe how an agent follows the workflow's instructions, and a run is admitted only when its verdict reproduces `##synthetic-evidence-not-built`

A run built to produce evidence about the workflow is admitted only when its verdict reproduces:
the same run, repeated, gives the same verdict, at a cost low enough to repeat it. The verdict may
read text an agent produced, as long as it reproduces. What an agent decides in following the
workflow's instructions does not meet this test: its verdict varies between runs, and it would mean
something only under a statistical design. So no run is built to observe it, for any of four
purposes: to originate an edit, to choose between shapes, to accept a piece of work, or to check
that a text runs as written. An agent's decision is presumed not to reproduce, since showing that
one does would take the repeated runs this rule refuses.

- **Admitted:** the harness's mechanics, such as a skill loading when invoked by name, a hook
  firing, a tool being granted, or a hook's injected text reaching the context; one dispatch of a
  new agent to see that its tools are granted is one. Also the installer's and the checker's
  behaviour, tested over mock projects.
- **Refused:** whether an agent invokes a skill from its description, whether a reviewer finds a
  given entry, whether an agent follows a step, and the judgement of a new agent's report against
  its instructions.
- **Always admitted as evidence:** a finding from a retrospective, and a misbehaviour observed in
  real use. A finding that comes from a synthetic run anyway is used only for the part a reading
  confirms. Real use includes work done for a real piece of work in the shape of an instruction not
  yet installed, such as a record search that grounds a real design discussion with its searchers
  briefed in a proposed report form: the run is done for the work, not built to produce evidence,
  which this head's argument refuses.
- **Admitted as a lead, never as evidence:** a census of a project's own real text under a planned
  instruction, agents listing the statements the instruction would touch. Its listing names
  statements a session then reads and judges; no count of it, nor the agreement of two of its
  agents, chooses a shape or refines the instruction, since a count reads an agent's silence on a
  statement as a verdict on it. The owner chose this reading among those the goal's words permit,
  over admitting the census as real use and over refusing it outright. A count drawn from a run done
  for the work, of what it found against what another run gave, is admitted as a lead too: what the
  work acts on is real use, and the count is a sample of one that reads the agent's silence as a
  verdict.

Under `goal@the-workflow-improves-through-real-use`, the quality of an agent's work is
judged through real project work. The installed workflow extends that restriction to observing
individual actions. Interpreting synthetic task scores reliably would need at least a
statistical analysis, which costs too much, and a proper mock task needs a design and a test of its
own, so it cannot be created on demand. One run of an agent is a sample of one. The
evidence the rule gives up is supplied otherwise: retrospectives of real work reach this repository,
and this repository installs its own skills, so its own sessions use each change before a release
reaches a consumer. The cost accepted is that a defect in a new text is found at its first real use,
not before its merge. The cost is small: the defect a run would catch first is a text's mechanics,
such as a new agent's tools or report format, and this repository's own next review is that text's
first real dispatch, where such a failure shows at once and costs one re-dispatch. The owner
reported that loss small, if it is the only one the session could name, since most of what this
repository does is already well proven to work. Two instances in this repository grounded the rule.
A spec's acceptance criterion, a replay of a search agent over another project's history, was ruled
out by the owner at the step that ran it, the owner reporting from experience that such testing
methods are not very reliable, and drive the workflow toward wrong directions more often than toward
good ones. A slice's criterion, a subagent
classifying decisions written for the check, was dropped at the slice's design audit. The boundary
is a property of the verdict, not a list of subjects: a wider category keeps the intent behind the
rule, where a narrow wording reduces it to something lesser.
The nearest rival, a list of exempt subjects naming harness mechanics, leaves out the installer and
the checker.

### An installed instruction adds a capability and the judgement to use it, not a rule or a structure for one interaction `##capabilities-not-structure`

No wording makes a methodology self-enforcing: a rule set edited toward leaving no gap grows one
rule per observed interaction, and each new rule creates surface against the rules already there.
In one revision of designing-together, 34 edits produced 10 interaction defects, nearly all between
rules that scripted one exchange. So a gap is weighed by its kind. A capability gap is a move the
agent does not have, such as a way to investigate, to discriminate between positions, or to record
what the next session needs; filling it is worth text. A conformance gap is a move the agent has and
might not make; filling it is worth text only where the default behaviour is systematically wrong,
not occasionally absent, as the design skill's rules against agreeing without testing
are. When both readings fit, the capability form is written: a tool and the judgement to use it,
not a script for one interaction.

A structure an instruction imposes on the work has the same cost as a rule added for one gap: a
fixed sequence, count or mapping between a unit of the work and a unit of what the work produces meets another
instruction that needs that unit to vary, and the session is left with two instructions it cannot
both obey, against `design@agent-skills@no-two-installed-instructions-contradict`, and less room
to work on its own. So the installed text imposes no structure the work does not need, and a
contradiction a structure causes is answered by removing structure rather than by adding a rule. An instance: a plan whose steps are its commits meets the primer's
instruction that a fix met outside the task takes a commit of its own, which is why a spec's steps
are no unit of the history, per `design@agent-skills@step-is-no-commit`.

**Relies on:**

- `design@agent-skills@no-two-installed-instructions-contradict`

### The expectations ship as one fragment, hosted by the texts that apply them, and bound the scope of every edit of the installed text `##expectation-set-bounds-scope`

The expectations are this repository's principles, each citing
`principle@workflow-designed-within-expectations`: the situations the workflow is designed for, of
how the owner drives the sessions and of the project's shape, each naming what degrades when it does
not hold. The installed text delivers them to an installing project, which holds the installed text
and not this repository's principles, in one fragment, `path@agent-skills@fragments/expectation-sets.md`:
the expectation of every installed text, and one set per installed skill that states one, today the
design, setup and review skills'. The fragment is the scope test for every proposed edit of an
installed text: a finding that describes a situation an expectation rules out is not a gap, and no
instruction is written for it. The expectations scope the owner's behaviour and the project's
shape. A finding that two installed instructions leave no move satisfying both is always in scope:
no session can follow such a pair as written, whatever the owner's behaviour, per
`design@agent-skills@no-two-installed-instructions-contradict`.

The fragment's hosts are the texts that apply it: the retrospective skill; the intake, at its check
of a finding's kind; the admission standard of the agent-configuration skill, which every judge of
agent-facing text reads; and the agent-text reviewer, which applies the standard. All run in the
installing project, so a set they apply has to ship. Each host applies the whole fragment, so it
pays nothing for loading it, per the primer's section on where knowledge goes and
`design@agent-skills@shared-text-fragment`. The rival, a pointer to the retrospective's section,
would reach every skill's set as well, so its reader loads them all either way and pays besides the
pointer's cost, the one the primer's section on where knowledge goes names. The fragment adds no
pointer, so the reason that defeats a separate installed file holding the sets, which adds a pointer
for its readers and removes none, does not reach it. The design skill does not host it: a set inside the
skill it bounds would be read on every use of that skill, and an agent reading it would check the
owner against a list; its sessions meet the expectations as principles through the grounding here,
and through the agent-configuration skill's trigger when the design decides agent-facing text, per
`design@agent-skills@admission-rules-home`. The crate README restates the design and setup sets for
the owner, who is the one they describe. It works with
`design@agent-skills@behaviour-additions-need-real-use`: that entry says what evidence admits an
addition, and this one says which gaps are worth admitting. In the designing-together repository, a
rule for an abandoned discussion was argued, approved, written and reverted in one session, and four
further review findings about the user's behaviour were queued behind it on the same reasoning.
Only the design, setup and review skills state a set so far:
`issue@agent-skills@expectation-sets-for-the-installed-skills`.

**Relies on:**

- `principle@workflow-designed-within-expectations`
- `design@agent-skills@no-two-installed-instructions-contradict`
- `design@agent-skills@shared-text-fragment`

### No two installed instructions that meet at one moment leave a session without a move that obeys both, and each says what it requires plainly enough to follow `##no-two-installed-instructions-contradict`

The installed text, every part of it, gives no two instructions a session cannot both obey. The
rule reaches a pair that meets at one moment: two instructions that would conflict if they met, and
never meet, are no contradiction. A precedence the installed text states between two leaves the
session the move the prevailing one asks, which counts as obeying both; the primer's rank sentence
is one, per `design@agent-skills@questions-go-to-their-authority`. Each installed instruction also
says what it requires plainly enough to follow without guessing what it means: an instruction that
a reading confirms is read two ways is repaired, even where every act it allows is acceptable. A
case no instruction covers is outside both statements, and is left to judgement, per
`goal@only-needed-instructions`.

The two statements are one decision. Each answers whether a session can follow the installed text
as written, and each loses to one rival: the pair, or the instruction read two ways, left standing
for the session's judgement to settle, which for an instruction read two ways is
`rejected@agent-skills@two-readings-left-to-judgement`.
`goal@agents-get-a-complete-workflow` has an agent carry each activity out with
the workflow and what its project adds, and an agent carries no activity out with an instruction it
cannot follow as written. Judgement settles such a pair, or such an instruction, in one session
only: the next session can settle it the other way, and a reviewer that holds the other instruction
or the other reading reports the work, with no repair that the text gives. The rival's test,
applied to pass 5 of the first agentic-workflow audit of this repository, leaves standing 6 of the
14 instructions that pass confirmed as read two ways, a count that entry holds.

The cost is new text: each repair writes words in which the next reading can find a defect, per
`design@agent-skills@capabilities-not-structure`, so a contradiction that a structure causes is
answered by removing the structure, not by a rule added between the two.

### Every statement of agent-facing text names an act an agent does differently because of it, or it is not written `##statement-names-an-act`

Every statement of agent-facing text, installed or a project's own, passes the need test of
`skill@knowledge-architect-agent-configuration@admission-standard`: name the act of an agent
following the workflow that would differ without it. A statement that names none is not written,
and an existing one leaves by that section's outcome table: deleted where it carries no
instruction, moved to a `%%` comment of the installed source where only the source's maintainer
reads it and it passes the record gate, and, where it is an instruction no agent performs, a decision, which
`primer@question-authority` routes: deleted where the project's record settles that its act is no
longer wanted, and otherwise put to the owner, since whether the act is still wanted is the intent
of whoever wrote it, a fact only the owner holds. A reason passes when
it states a mechanism or a failure prevented, and passes the record gate of
`design@agent-skills@record-gate`, and is written where the act needs it, not beside
every instruction: most instructions are followed without their reason, and a reason given
everywhere no longer marks the instructions it weighs and dilutes them. A
second reason that names no other mechanism, a duplicate inside one text, a lead, an emphasis and a
remark about the text fail, since a loaded text is read whole and they add no act. A statement
about state outside the project is suspect, and is written only where an act needs it.

The question the test asks arose on a statement an agent had written into a project's root
`CLAUDE.md` about another project's issue, which the owner reported useless to an agent and liable
to go stale with no work in the project. Whose act counts: an agent that maintains the text counts;
a statement for the maintainer alone passes the record gate and is kept concise, at most one sentence, so that it takes little
room in the text other agents read; and in the installed text it is a `%%` line, per
`design@agent-skills@shipped-text-line-comments`, since no installing project maintains the
installed text. Texts loaded together at the same moment count as one text, since a second copy
there is read in the same reading, an instruction's as much as a piece of information's, so the
delivery of an instruction at its act, which `design@agent-skills@restatement-size-test` admits,
gains nothing there: the primer and the root `CLAUDE.md` that imports it, and a skill of the project
with the installed skill it adds to, which `primer@installed-skills` has a session load together.
The primer's copy stays over the root's, which no goal ranks: the owner's ranking; the installed
skill's copy stays over the project skill's, since the project edits no installed text. Two texts
one piece of work loads at separate moments, as bounded work loads the skills of its groups, are
not one text. The test's reach strips what is not fully necessary, at the price of some variation
between its readers: a statement one reader passes is met by a later pass.

The nearest rival, a narrower test under which a second reason, a duplicate inside one text, a
lead and an emphasis pass, loses on that argument: it leaves whole classes of statements no act
needs in place. A content rule naming each kind of unneeded statement, such as "no state of another
project" beside "current reality only", grows one clause per case observed, the mechanism
`design@agent-skills@capabilities-not-structure` records, and would refuse a statement an act needs,
such as a tool's behaviour a command relies on. A duplicate fails only while its twin stays, and its
finding names the copy that stays, the one in the section whose subject it is, the primer's
across the primer and the root `CLAUDE.md`, or the installed skill's across it and a skill of the
project that adds to it: two passes that each delete the copy they flagged would
otherwise delete both.

**Relies on:**

- `design@agent-skills@capabilities-not-structure`

### Every change to agent-facing text is shaped at the scale of the texts it touches, not of its diff `##change-shaped-at-the-scale-of-its-texts`

The section "The shape of a change" of
`skill@knowledge-architect-agent-configuration@admission-standard` binds every change to
agent-facing text, a repair of a finding being one case: before writing, the writer reads whole the
section the change writes into and each section it moves text from or to, and looks there for the
kinds of cause of `design@agent-skills@root-cause-repair`. Each change counts the instructions it
adds and removes, per `design@agent-skills@instruction-count-reported-to-the-owner`, and names its
nearest rival, per `design@agent-skills@change-names-its-nearest-rival`. The review reads each
touched text whole, per `design@agent-skills@reviewer-reads-touched-texts-whole`, and the audit the
whole corpus, by its lenses L10 and L11, per `design@agent-skills@workflow-axis-lenses`.

The mechanism it answers: a writer and a reviewer that judge the statements of a diff judge none of
the statements around them, so where an instruction is delivered, what it relies on and whether a
group applied together stays together decay across edits that each pass. The owner reported the
evidence from real use. The session that split the plan-execution skill from the planning skill and
pruned the design skill, in the commit "[agent-skills, check, plans] A plan document is carried out
from a skill of its own", was carried mostly by asking of each paragraph whether it was needed at
all, whether it was needed only for another statement, and whether it belonged to another activity.
In it, the design skill's section "What earns a head" was kept because a paragraph on carrying
bounded work relied on it, a paragraph mostly delivered before its moment, since the work is carried
after the design is settled, under the skills that govern it; that paragraph removed, the section
left with it. The owner also reported that sessions carrying such changes never weigh, unless the
owner raises it, whether instructions are ordered and grouped as they are applied. An unneeded
statement costs every session that loads it, as `design@agent-skills@context-cost-of-agent-text`
counts; the owner reported that each misplaced instruction is a chance that a session does not
follow it.

The nearest rival, the shape bound to the repair of a finding alone, loses on an instance: the design
skill stated twice that its loop runs as long as it needs, in its section on bounded work and in
its section on decision authority, a duplicate the need test already forbids, which merged past the
review of the diff that wrote it and left only with the change that read the whole section, the
commit "[agent-skills, agent-config] Bounded work is carried from a skill of its own, loaded at
convergence". A
text grows outside the audit, in the changes that add to it, so a shape that binds the audit's
repairs alone binds none of the growth; `goal@only-needed-instructions` bounds every instruction,
wherever it is written. The rival of a separate test of arrangement beside the kinds of cause loses
on `design@agent-skills@admission-rules-home`: the existing kind two homes for one moment, and the
repair that moves an instruction to the text loaded at its moment, already concern placement, so two
parts would give one subject two homes.

**Relies on:**

- `design@agent-skills@root-cause-repair`
- `design@agent-skills@admission-rules-home`

### A coined term is defined in the text of the activity that coins it, and an entry of the primer's terms section that a change writes or edits points to it, the section defining only the terms the primer coins and the senses of each word used in more than one `##term-defined-by-the-text-that-coins-it`

A term the installed text gives a meaning of its own is defined once, in the text of the activity
that coins it. `primer@coined-terms`, the primer's last section, points to that home for each coined
term the primer uses, and defines only a term the primer coins itself and the separation of the
senses of each word the workflow uses in more than one, such as "workflow" and "kind", the primer
being the home of that separation. An entry that restates a skill's definition is converted to a
pointer when a change edits it, per `design@agent-skills@restatement-size-test`. A term used only
inside the texts of other activities takes no entry. A definition that the texts of two activities
apply whole, such as the terms of a plan document, which writing one and carrying one out both use,
is a fragment both texts host, per `design@agent-skills@shared-text-fragment`: its one file is its one
definition, which the build copies, so no copy drifts. The rule is stated for the maintainer of the
installed text alone, in a `%%` line above the section's heading, since no installing project edits
the primer, per `design@agent-skills@statement-names-an-act`.

The primer reaches every session, and a session of the coining activity loads that activity's text
too, so a definition restated in the primer states it twice to that session, which
`goal@each-statement-once-for-each-reader` forbids; the pointer reaches a session that does not load
the coining text, at the cost of following it, which
`design@agent-skills@context-cost-of-agent-text` counts. The rival that restates each term in one
sentence with its pointer loses on that goal. The section leaves no two definitions of a term to
disagree, per `design@agent-skills@no-two-installed-instructions-contradict`. A term the primer
uses and neither defines nor points to is a defect provable by reading, and so is a word used in more than one
sense, which lets an instruction that uses it allow two acts while no other text sets its senses
side by side; so the section needs no evidence of real use; a rule sending every text to point to a term's home at its first use would be an instruction
to writers with none, and a second home for restatement across texts. The nearest rivals lost to a
count: a glossary in the primer of every term the workflow coins, and the section holding every
term two or more installed texts use. At the commit "[plans] The
spec of the primer's terms section and of the record a session reads before a fix", 39 coined terms
not defined in the primer were used by two or more of the 27 installed texts, 19 of them not used
by the primer, each of which either rival would add to every session's load as a second definition; the spec as
the commit "[review] Repairs of the spec's review: the terms rule awaits the owner twice, and the
subsection holds in any project and routes a contradicting fix to the design skill" left it lists
them, and the count is taken again, per term, by counting the files that
`grep -liw -- '<term>' knowledge-architect/PRIMER.md skills/knowledge-architect-*/SKILL.md agents/knowledge-architect-*.md workflows/knowledge-architect-*.js`
lists, run in the agent configuration's directory.

**Relies on:**

- `design@agent-skills@no-two-installed-instructions-contradict`
- `design@agent-skills@shared-text-fragment`
- `design@agent-skills@statement-names-an-act`

### Every rule on what enters agent-facing text and how a change to it is shaped lives in one section of the agent-configuration skill `##admission-rules-home`

`skill@knowledge-architect-agent-configuration@admission-standard` holds the need test of
`design@agent-skills@statement-names-an-act`, the evidence an addition needs, the lapse rule, the
kind of a gap with the rule on a dispatch an instruction fixes, per
`design@agent-skills@dispatch-fixed-only-on-a-step-property`, the shape of a change with its
instruction count and net growth, the record check, and the outcomes of a need-test failure. Every
actor that writes or judges agent-facing text applies it at the moment it judges: a session writing
such text, a skill that moves text into it, the review axis on agent-facing text, the
agentic-workflow axis's auditors and repair steps, a retrospective's proposals, and an analysis of
received findings. A session writing the text, a skill's move included, and a design discussion that
decides what an agent-facing text will instruct reach it through the agent-configuration skill's
trigger, the second so that the standard, the expectations included, is read before the instructions
are chosen, not after: no design session loads the retrospective skill, and an adopting project's
grounding reads that project's principles, not this repository's. The section is four fragments, the
need test with the outcomes of its failure, evidence and kind, the shape of a change, and the record
check, per `design@agent-skills@shared-text-fragment`, with the record gate and the rule on a text's size cost in the primer, per
`design@agent-skills@record-gate` and `design@agent-skills@context-cost-of-agent-text`, which each
actor's text points to, and each judging actor's
text hosts those it applies whole, so the standard reaches it at its act; the repair steps of the
agentic-workflow axis's saved workflow, general-purpose agents, read it by a pointer, since a prompt
of the workflow can host no fragment. Who decides each outcome the standard names is
`design@agent-skills@admission-standard-routes-no-outcome`. No text restates more than one sentence
of the standard, per `design@agent-skills@restatement-size-test`.

One home keeps the audit, the reviewers, an intake of received findings and the installed skills
from producing an addition that another of them would refuse or reshape, the agreement
`principle@reviews-judge-by-the-writer-s-criteria` states of the reviews and the audits. The home in
the agent-configuration skill stands on the argument below. Maintaining the configuration is the
activity whose skill governs what enters it, per `design@agent-skills@one-skill-per-activity` and
the knowledge table's row "how to perform an activity → the owning skill"; the audit, the reviews
and an intake judge that text and do not own its standard. Where the section lives does not decide
when it is read: each actor's copy of a fragment is read at that actor's own moment.

The nearest rival, the standard kept in the audit skill with the agent-configuration skill pointing
to it, loses on that row; under it, the writer of a project's configuration, the most frequent producer,
reads another subset of the rules than the audit applies. An installed agent holding the standard loses on rule 4 of
`skill@knowledge-architect-agent-configuration@where-text-goes`: a session writing configuration
reads the standard in the main session, which loads a skill and reads an agent's definition only by
opening its file.

The design this decision did not keep: `rejected@agent-skills@admission-standard-in-primer`.

**Relies on:**

- `design@agent-skills@shared-text-fragment`
- `design@agent-skills@one-skill-per-activity`
- `principle@reviews-judge-by-the-writer-s-criteria`

### The admission standard states what each outcome is, and leaves who decides it to the text of each activity that applies it `##admission-standard-routes-no-outcome`

`skill@knowledge-architect-agent-configuration@admission-standard`, the home
`design@agent-skills@admission-rules-home` gives it, holds what each outcome is; who decides it is
each activity's own text, by `primer@question-authority`. So no fragment of the standard routes to
the owner a growth of instructions, a provable gap's fill or an instruction no agent performs, and
none routes an outcome differently by host.

A host applies a fragment whole, per `design@agent-skills@shared-text-fragment`, and a routing that
differed by host would make the fragment name its hosts, so that no host would apply it whole. The
nearest rival, a fragment that routes an outcome to the owner, routes it so in every host, whatever
authority answers that outcome in the host's activity, against `primer@question-authority`.

**Relies on:**

- `design@agent-skills@admission-rules-home`
- `design@agent-skills@shared-text-fragment`
