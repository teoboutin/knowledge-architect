# Agent skills design: The audit method

## The audit method

### Reading a whole project on one aspect is an activity with an installed skill of its own, and a review stays the reading of a diff `##audit-is-an-activity`

A project audit reads every entry or text of a corpus on one axis and brings what fails into line,
under `skill@knowledge-architect-project-audit`, which holds the method, the outcomes and one
section per axis; a repair of agent-facing text is judged by the standard of
`design@agent-skills@admission-rules-home`. Its artifact is a repaired record across the project,
where a review's is a verdict on one branch, so the two hold different standards: what a diff owes,
and what the whole record owes. The nearest rival, a whole-project mode of the review skill, would
hold both standards in one text. A skill per axis would restate the method in each, where the axes follow one methodology and so
are one activity, per `design@agent-skills@one-skill-per-activity`: the method is generic and each axis
gives only its corpus, its dispatch and its outcomes, per `design@agent-skills@audit-method`. Every review reads a
diff, so without an audit a drift between two heads no branch touches is read by no step of the
workflow, against `goal@documentation-stays-consistent`. The goals are the
exception: their review of the whole set reads the whole project on one aspect and runs inside
goal-setting, since its methodology is goal-setting's and an activity is its methodology, per
`design@agent-skills@goal-set-review-in-goal-setting`; the argument above, two standards in one
text, does not reach one standard that serves a draft and a whole set.


**Relies on:**

- `design@agent-skills@one-skill-per-activity`
- `design@agent-skills@audit-method`

### An audit's method holds for every axis, each axis giving its own dispatch `##audit-method`

The method of `skill@knowledge-architect-project-audit@audit-method` holds for every axis. An axis
gives what varies: its corpus and what is read beside it, its dispatch, its drafts, its outcomes,
and how its findings are classified as on old or new text. Its dispatch, its drafts and the reading
of them are its saved workflow's, per `design@agent-skills@audit-axis-runs-a-workflow`, and each
pass is one run of it, with one more on the application where the axis judges it, per
`design@agent-skills@one-run-pass`. Each agent writes its drafts in a
scratch directory of its own and edits nothing else, and nothing an agent proposes is applied before
a reading by the session confirms it, per `design@agent-skills@synthetic-evidence-not-built`. A
quotation or an attribution of the owner is confirmed against the question it answered, as well as
against its words.
The items that need the owner's word go on one list per pass, labelled `F<n>`, in the pass's report
file, per `design@agent-skills@committed-audit-report`. The edits are applied and their diff read
whole. How passes follow one another is
`design@agent-skills@audit-passes-repeat-while-the-count-falls`.

The reading guards against a quotation of the owner verbatim but taken from the answer to another
question, which the first audit of the design-record axis on this repository showed. The rival that
keeps the design-record axis's groups and calibration sample in the method, a later axis adjusting
them as an exception, would state a rule that one of its axes breaks whole: the agentic-workflow
axis shares no corpus out, per `design@agent-skills@workflow-axis-lenses`. The groups and the
sample are the design-record axis's dispatch, per `design@agent-skills@design-record-axis-dispatch`.
No point of the method serves an axis with no saved workflow: every axis has one, and a new axis is
designed with its own. The rival that keeps such points for a future axis keeps text no session
follows, since the fallback for a harness without the tool is the script's own steps.

**Relies on:**

- `design@agent-skills@workflow-axis-lenses`
- `design@agent-skills@audit-axis-runs-a-workflow`

### Fresh agents re-check each pass of an audit, and passes repeat while the violations left fall, until the owner stops them, a finding whose issue holds no reason to wait counting as a violation left `##audit-passes-repeat-while-the-count-falls`

After a pass's edits, the axis's saved workflow runs again, given the kept list and the commit the
previous pass audited, and its findings start the next pass. Passes repeat while the violations
left fall from one pass to the next, until the owner judges what is left small enough. A violation
left is a finding of a re-check that a reading confirms and that is on no kept list, unless an issue
entry records it and holds a reason to wait, as the outcome table defines one, per
`design@agent-skills@recorded-finding-waits-only-on-a-reason`: a finding whose issue holds none is still to repair. Which of them the count reads is `design@agent-skills@convergence-count-scope`. A
pass where that count does not fall goes to the owner as a question, with the counts, and starts no
pass on its own. The stop rule, a convergence with a count left small enough in place of a fixed
threshold, is the owner's ranking, which no goal ranks; the owner reported judging that an agent asked to
find a defect nearly always finds one, in prose above all.

The rival, a lighter method with no re-check, lost on real audits, whose commits
`git log --grep='design-record axis'` finds: in the first audit of the design-record axis on this
repository, the re-check of each pass found violations the pass had missed or made.

The design this decision did not keep: `rejected@agent-skills@audit-without-calibration-or-recheck`.

**Relies on:**

- `design@agent-skills@recorded-finding-waits-only-on-a-reason`

### The convergence count of an audit reads only the violations left on text the previous pass also read `##convergence-count-scope`

A violation left is on old text when the previous pass also read its words and no commit after the
one that pass audited changed them; a move, a reflow or a rename leaves text old. Any other is on
new text, the previous pass's repairs among it. The stop rule of
`design@agent-skills@audit-passes-repeat-while-the-count-falls` reads the count on old text. A
violation left on new text takes its outcome like any other, and decides nothing about convergence.
Each axis's section says how its findings are classified.

The count reads old text because each pass's repairs write new text, and the agents find defects in
new text at least as readily as in old. On the fifth pass of the agentic-workflow axis on this
repository, 30 of its 38 findings sat on words the branch that built the axis had written, 14 of
them by the change that made a pass one run, classified by `git blame -w -C` on each defect's line
at the commit audited, with the diffs read by hand where blame and the words disagreed. The plan
document of that work holds the classification, and
`git log --diff-filter=D --name-only -- docs/plans/` finds it. A count over the whole corpus then
compares two corpora, and measures how much text the last pass wrote more than how much defect is
left. The nearest rival, the plain count with its fall judged over its context, was argued by hand
at each firing, with the same explanation each time. Dropping the count for the owner's judgement
alone drops the convergence signal the stop rule reads.

The design this decision did not keep: `rejected@agent-skills@plain-confirmed-findings-count`.

**Relies on:**

- `design@agent-skills@audit-passes-repeat-while-the-count-falls`

### A pass of an axis is one run of its saved workflow, from its preflight to its report, with one more run to judge its application where the axis has one `##one-run-pass`

One run dispatches every agent of the pass and delivers one report, and the session reads nothing
between its steps. The saved workflow is their one home, per
`design@agent-skills@audit-axis-runs-a-workflow`. For the agentic-workflow axis the steps are the
preflight, the auditors' drafts, the verify step of `design@agent-skills@verifier-in-the-run`, the
dedup into the confirmed findings, the cluster and the merge into causes, the repair proposals and
their checks, per `design@agent-skills@root-cause-repair`, the cross-check, and the report. For the
design-record axis they are the preflight, a setup agent, the auditors' drafts, the calibration of
`design@agent-skills@calibration-in-the-run`, the verify step, the checks of
`design@agent-skills@created-heads-checked-in-the-run`, the cross-check, and the report. Every step
writes its files in the run's scratch directory, so the session can open any draft, grouping or
proposal the report cites. The run sets itself up inside it: the listings the agents read, and a
worktree of its own for each agent dispatched alongside others, a slot of the project's pool, as
`skill@knowledge-architect-review@review-invariants` asks; an agent that runs after another may work
in its worktree, as a verifier works in its auditor's. The preflight takes them, with one
`klarch worktree take`, where the script names the agents from its own table; where the agents
follow from what the preflight lists, as the design-record axis's groups do, a setup agent takes
their slots once the script has cut them; and the agentic-workflow run's check step takes the slots
of its checks through the agent that sets them up.

The cross-check and the report are one agent each, two in all. One cross-check agent, not several:
it reads every proposal against the others, so an agent that reads only a part of them cannot map
the findings that edit one paragraph or one slug. One report agent, since the report is one file. A
cross-check agent apart from the report agent, over one agent that does both, which no goal ranks:
the owner's ranking. The owner reported, without certainty, that one agent doing both would degrade
the result of each. The
cross-check maps the findings that edit one paragraph or one slug, and proposes each finding's outcome for the session to decide; in the
design-record axis it also lists each tripwire and issue an edit would leave false, read whole. The
report quotes what the session needs to discuss each finding with the owner and act: the refuted
drafts with their reasons, the run's counts, each finding or cause with its quoted evidence and
verdicts, its edit before and after, its check and a proposed outcome, the overlap map, a draft of
the owner list, and what the run did not decide.

After the run the session verifies the report, per
`design@agent-skills@session-verifies-the-report`. The run ends
at its report, and the application is the session's, per
`design@agent-skills@apply-stays-with-the-session`. The design-record axis then runs its workflow
once more on the application, in the mode `application`, per
`design@agent-skills@application-judge-in-workflow`: the owner's ruling and the session's
application sit between the two runs, so no single run can hold both.

A pass is one run because the main power of a saved workflow is to organize several complex steps
into one complete result, such as a report, as ready as possible for the main session to discuss
with the owner and then act on, with the least burden on the main session; and verification by the
session is necessary, but not in the middle of the workflow's steps.
The nearest rival, the steps run as separate runs with a reading by the session between each, lost
on the pass of the agentic-workflow axis that ran so: the session's sort refuted 3 drafts, each a
refutation a verifier given the audit's earlier commit messages can make, its reading of 23 repair
proposals sent none back, by the session's own account, which no file records, and the readings
cost the session most of its context. The
plan document of that work holds the measurement, and
`git log --diff-filter=D --name-only -- docs/plans/` finds it.

The design this decision did not keep: `rejected@agent-skills@three-runs-per-pass`.

**Relies on:**

- `design@agent-skills@audit-axis-runs-a-workflow`
- `design@agent-skills@apply-stays-with-the-session`

### After each run, the session verifies the report before the owner list goes out `##session-verifies-the-report`

After the run the session verifies the report, as the axis's section of the audit skill says, since
the owner list goes out under its responsibility, a verification beyond the verifiers' independent
one, which the minimum of `design@agent-skills@at-least-one-independent-verification` admits: the report whole, every finding the report marks
as plausible or as bearing on a ruling of the owner or on a tripwire, against its draft, and a
sample of the refuted drafts, with what the axis adds: every repair proposal in full for the
agentic-workflow axis; the calibration's readings, every check and a sample of the conforming drafts
for the design-record axis. Each sample is the session's to choose by judgement, over a sample
chosen by a rule the skill states, which no goal ranks: the owner's ranking. The owner list, the owner's word and the application follow.

The rival that has the session read every draft again after
the run lost on the measurement of `design@agent-skills@one-run-pass`, since the verifier makes the
refutations that the session's sort made. The design this decision did not keep:
`rejected@agent-skills@session-rereads-every-draft`.

**Relies on:**

- `design@agent-skills@one-run-pass`
- `design@agent-skills@at-least-one-independent-verification`

### A report step of an audit workflow writes its report through the shell, and returns it as text only where the harness refuses that write `##refused-report-returned-as-text`

The five report steps of the three saved workflows, the pass's report in each and the report of the
judgement of an application in the design-record and tripwire workflows, write their report to a
file of the run's scratch directory with a shell redirect and return its path. Where the harness
refuses that write, the step returns the report whole in its `text` field, with its path empty, and
the run's result carries it as `reportText`, with `report` null. The harness refuses a subagent's
file tool on a report file by its name and lets a shell redirect write it, as
`design@agent-skills@report-written-through-the-shell` measured, and whether a dispatched agent may write
at all is the harness configuration's, which no installed text sets, so a pass delivers its report
under a configuration that refuses the write.

The argument turns on the harness's behaviour. In a tripwire audit of thaum, the harness refused the
report agent the write of its report file, and the report survived only in that agent's transcript.
The nearest rival, the report always returned as text, loses to a cut result: a run's result
returned as text can reach the session cut, since the harness shortens a long result to a part of
it, and the cut text carries "truncated <n> chars", which
`grep -rhoE 'truncated [0-9]+ chars' ~/.claude/projects` finds in the sessions' transcripts. A
harness that delivered every result whole would reopen the rival. The record searcher returns its
report as text on the same refusal, per `design@agent-skills@one-record-searcher`.

**Relies on:**

- `design@agent-skills@report-written-through-the-shell`

### Every count an audit run holds is computed by its saved workflow, never taken by an agent's reading `##run-counts-computed-by-the-workflow`

Each of the three saved workflows computes, from the preflight's entries and the steps' returns,
every count its run holds that its report states, and the report step's brief carries those counts
and tells its agent to copy them as given. The counts built are the entries listed, per kind and per
Component or per anchor; the drafts of record, counting each group's own entries alone, so an entry
of the shared sample counts once; the verifiers' sums and the groups or auditors whose verifier
returned; the causes, the proposals and the checks; and, in the judgement of an application, the
entries listed, the verdicts returned and the failing. The agent counts what the run does not hold,
which its brief names: the agentic-workflow audit's drafts, its findings after dedup and the
instructions each proposal adds and removes; for a re-check, the counts the record of an audit asks
of a pass, the owner-list one as the cross-check proposes it; and what a run restarted from its files
no longer holds.

It serves `goal@tasks-a-tool-does-better-are-the-tool-s` without the command or the
library function the goal names for a task: a count the run holds is no task the workflow asks of a
session, and computing it in the script removes the agent's reading, where a command would leave the
session one more step. A count the run holds follows,
with no judgement, from the run's own entries and returns, so the saved workflow that every
installing project runs takes it the same way each time, and no session or agent takes it again. In
a design-record audit of thaum, the report agent took the counts of heads, of rejected entries and
of Components by reading, and they were false, the total right; the session copied them into the
report file and a commit message, and a reviewer caught them. The nearest rival, the session
counting again under `primer@verify-before-relying`, keeps a task with no judgement done by reading,
the way the false counts were taken, where the script already holds each count exactly. The same
reason is stated at the count block of each of the three workflows, which names this head in words.

### The session applies the repairs the owner approves, and no saved workflow does `##apply-stays-with-the-session`

A run of an axis's saved workflow ends at its report. The session applies the edits the owner
approves, itself or through agents dispatched on disjoint files, and reads the whole diff before
each commit, as `skill@knowledge-architect-project-audit@audit-method` says.

The nearest rival, a second saved workflow that applies the approved repairs, lost on the merges
the application needs. In the two applications that agents made on the agentic-workflow axis on
this repository, the repair of passes 2 and 3 and that of pass 4, the applying agents merged edits
that several repairs made to one paragraph, six times, three in each, by their reports, which no
file records. A workflow would make those merges against a tree that may have moved since the run
read it. Two applications are the evidence, so the decision is held loosely.

### An audit axis's steps live in a saved workflow of its own, their one home for any harness, and its section of the skill keeps what the session needs to verify the run's report `##audit-axis-runs-a-workflow`

An axis's saved workflow holds its dispatch, the prompts of its steps and their order, and covers
that axis alone. It ships in the installer's namespace, and the harness runs it by the name its
`meta` declares, per `design@agent-skills@saved-workflow-name-is-its-file-stem`. The axis's section
of the audit skill names the workflow and the `args` it takes, and keeps what the session needs to
verify a report and write the owner list: the axis's corpus, its rules, what the session's
verification reads, and its outcome table. The axis's agent states the standard its steps judge by,
and no dispatch. A session whose harness does not list the workflow dispatches its steps by hand,
in the script's order, with the script's prompts, read from the script. The agentic-workflow axis
runs `knowledge-architect-agentic-workflow-audit`, the design-record axis
`knowledge-architect-design-record-audit`, and the tripwire axis
`knowledge-architect-tripwire-audit`.

The shape is the generic shape of every audit axis: each axis has its own workflow, which produces
a report ready to discuss and act on, and the project audit skill stays concise. The workflow is
delivered as a file of .claude/workflows/, named with the installer's prefix, which keeps it in the
installer's namespace.

The argument turns on the behaviour of Claude Code's Workflow tool, read in its description and its
authoring reference and measured by probes, which the message of the commit "The agentic-workflow
axis's script ships as a saved workflow in the installer's namespace" records. The tool runs only
on an explicit opt-in, such as the
owner invoking a skill whose instructions tell the session to call it, or asking for a saved
workflow by name. A script reads no file and takes its inputs in `args`. A saved workflow runs by
the name its `meta` declares, only from a file directly under the workflows directory, and the
harness lists it with the skills. So the order of the steps and every agent's inputs are fixed by
the script and versioned with it, and the session copies nothing to run it; a script in a fenced
block, passed to the tool inline, would sit in a skill as text no session needs to read. The rival
that keeps the steps in prose beside the script, or in one markdown file per axis for a session
without the tool, keeps two homes for one moment, and one drifted: a repair prompt of the script
narrowed what the skill's prose said, "the homes merged into one", to "the section of the skill
that owns the moment". That the checker reads markdown and no JavaScript bears on references, and
the script cites none. A file per axis stays available for reading guidance that is not a step.
The rival of one workflow auditing every axis at once lost: it audits all axes of the project at
once and produces a single report, which is too large a scope.

`goal@serves-one-kind-of-project` asks every target project's agents to run
under `claude`, and a second provider waits for a change of that ask, per
`issue@check@configuration-for-several-agent-providers`; the defeat of the rival below, a skill
written for the Workflow tool alone, was argued before that ask, on its failing in every other
harness, and is to be argued again, per `issue@agent-skills@heads-argued-from-another-harness`.
A saved workflow is a mechanism of that harness, which every target project's agents run under: it
is particular to no target project, which `goal@every-target-project-can-adopt-it`
excludes, and it is no instruction from outside what knowledge-architect provides and what the
project adds, which `goal@agents-get-a-complete-workflow` excludes. The owner reported, a
judgement of expected use, that the owner personally uses only Claude Code and does not really
expect anyone else to start using the workflow, beyond the owner's own use in more projects than
thaum. The cost of shipping them: each saved workflow is listed in every session of
every project that installs the workflow, one that never audits included.

The designs this decision did not keep: `rejected@agent-skills@manual-fallback-file-per-axis` and
`rejected@agent-skills@workflow-script-inline-in-skill`.

### Each audit pass commits a report file holding its evidence and the owner's rulings, on every axis, but no content of the machine-local instruction file, and the file leaves once its outcomes are carried out `##committed-audit-report`

The file is `docs/audit-reports/<YYYY-MM-DD>-<axis>-pass-<n>.md` at the project's root, the axis
named by its section's slug, per `skill@knowledge-architect-project-audit@record-of-an-audit`. The
session writes it after its reading of the pass: the run's report as its verification left it. The
owner list closes it, each item ending with a `Default` line
and an `Outcome` line, which the owner writes, or the session writes with the owner's words
verbatim. The file is committed with every `Outcome` line before any edit of the pass is applied.
The commit that carries out its last outcome, or a later commit of the same branch, deletes it, and
its message names it by its path. Each pass's commit message keeps the counts and one line per
outcome. The primer's knowledge table carries its row for every project, per
`design@agent-skills@knowledge-table-home`. A review of the audit's branch is told each report file
the branch added and deleted, with the commit that holds it, since a reviewer of the branch's tip
does not see a file the branch deleted. Neither the file nor the pass's commit message holds the
content of a finding on the machine-local instruction file, which the agentic-workflow axis reads:
each says only that the file was read and how many of its statements were repaired, per
`design@agent-skills@committed-text-names-the-local-file`.

A working file of the session is lost with its scratch directory, and the evidence of a pass, its
drafts and their quoted texts, was needed after a pass of the agentic-workflow axis, to classify its
findings again as on old or new text. The nearest rival, the commit messages alone, keeps the
outcomes and loses the evidence, and a commit that records rulings and changes no file is dropped by
GitHub's rebase merge, as `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`
measured. History grows by the report's size at each pass, and the tree by nothing once the file
leaves. The scope, every axis, over the agentic-workflow axis alone, whose pass is where the
evidence was needed: the session ranked the evidence of every axis kept above the history's growth
by one report per pass of the other axes, which no goal ranks.

The design this decision did not keep: `rejected@agent-skills@commit-messages-as-audit-record`.


**Relies on:**

- `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`
- `design@agent-skills@committed-text-names-the-local-file`

### Every finding of an audit takes exactly one outcome of its axis's table `##audit-outcomes`

Every finding takes exactly one outcome, from the generic table of
`skill@knowledge-architect-project-audit@finding-outcomes` as its axis's section fills it: applied
in the branch, put to the owner, sent upstream, an issue entry, or nothing. An edit that changes no
ruling of the owner is applied in the audit's branch: a rewording, a tense, a reference, a split
that moves no word of the owner, a rejected alternative repaired in place, a factual error, a
pointer whose target exists under another name, a drifted restatement deleted or brought back to its home, once the record gate of
`design@agent-skills@record-gate` is applied to it again, an
instruction read two ways reworded to the reading a design head or another instruction states. An
approval or an argument attributed in a head is removed in the branch, and a fork's choice is
recorded with the provenance of its ranking, per
`design@agent-skills@fork-choice-names-whose-ranking-it-was`, since each repair removes a false
ground and relaxes nothing. An entry that fails every test of its register is removed in the
branch and listed in the report by the test it fails: a head or a `rejected` entry, per
`design@agent-skills@session-removes-an-entry-that-fails-its-tests`, and a tripwire the
standard or its lifecycle removes, per `design@agent-skills@session-removes-an-excluded-tripwire`. A
change that relaxes or turns a ranking or a report a head attributes to the owner, per
`design@agent-skills@ruling-read-by-its-direction`, the removals
`design@agent-skills@session-removes-an-entry-that-fails-its-tests` leaves to the owner, an
intent of the owner cited as a
ground, drafted as a goal where it states a purpose, a scope or a ranking, which side of a
contradiction wins where no design head, goal or source settles it, a verdict where a rule reads two
ways and no record states the reading, a head in the wrong Component and a conflict with a goal go
to the owner, per `goal@the-owner-decides`, under which each choice the agents make on a question
that is the owner's reaches the owner, and `design@agent-skills@questions-go-to-their-authority`;
any finding no case names goes there too. In the agentic-workflow axis, an instruction read two ways
goes to the owner where nothing recorded states the reading meant, and is applied where a design
head or another instruction states it; a statement placed against the shape of a change is applied
where its repair moves text inside one text and changes no instruction, since the same session loads
it either way, and goes to the owner where it moves text between two texts, needs a new skill,
places text that serves an activity no skill covers, or moves text a head places where it is, which
`design@agent-skills@root-cause-repair` makes a decision. A predicted gap, per
`design@agent-skills@behaviour-additions-need-real-use`, becomes an issue on the project's own text
and is sent upstream on the installed text. A finding on the machine-local instruction file takes
its outcome from the same table, "applied in the branch" read as applied in the file, in place,
since no branch holds the file, and "put to the owner" where the table puts it; none becomes an
issue entry, a finding the table sends there being put to the owner instead, per
`design@agent-skills@committed-text-names-the-local-file`. An unneeded statement, per
`design@agent-skills@statement-names-an-act`, takes the outcome of the table of
`skill@knowledge-architect-agent-configuration@admission-standard`: deleted in the branch where it
carries no instruction, moved to a `%%` comment of the installed source where only its maintainer
reads it and it passes the record gate, and, where it is an instruction no agent performs, a decision, which the audit's outcome
table routes: deleted where the record settles that its act is no longer wanted, and otherwise put
to the owner. A review applies the same table, so the two judge one statement alike, and routes the
decision by `primer@question-authority` to the same two outcomes. A provable gap is filled in the
branch, from the fact it names, per `design@agent-skills@behaviour-additions-need-real-use`. Work
too large for the branch and a finding the owner defers each become an issue. A finding outside the
axis takes the first case of `primer@met-outside-the-task` that applies. A finding on the kept list
takes no action. A finding that an issue entry records takes no action only where the entry holds a
reason to wait, per `design@agent-skills@recorded-finding-waits-only-on-a-reason`. A finding on the
installed text is sent upstream, per
`design@agent-skills@installed-text-finding-sent-upstream-per-audit`, and no outcome leaves a
confirmed finding to judgement, per `design@agent-skills@confirmed-finding-never-left-to-judgement`.

Most findings of the design-record axis are text edits, so they are applied at once: the owner
reported expecting most such findings to need no delay, since they are mostly text edits, unless
some entries have major issues that bear on the project's goals, for example. The nearest rival,
each finding parked as an issue entry and repaired by later work, loses on that report: the findings
it parks are text edits the audit's branch makes at once.

**Relies on:**

- `design@agent-skills@committed-text-names-the-local-file`
- `design@agent-skills@questions-go-to-their-authority`

### A finding that an issue entry records takes no action only where the entry holds a reason to wait, and otherwise its repair closes the issue `##recorded-finding-waits-only-on-a-reason`

A finding of an audit that an issue entry records takes no action only where the entry holds a
reason to wait: it records the owner's deferral; its trigger, or a `design` issue's re-entry point,
names an occasion other than a pass of the axis that has not occurred; or a pass of the audit opened
it for a finding it did not repair. Otherwise the finding takes the outcome its axis gives it, per
`design@agent-skills@audit-outcomes`, and its repair closes the issue in the commit that applies it;
a finding put to the owner keeps its issue open until the ruling. So an older debt that a change
opened as an issue, one no plan document plans or one that touches a head a plan's list missed, its
trigger the next pass of the design-record axis, per `design@agent-skills@existing-heads-on-touch`,
is repaired by that pass. The rival, no action on every recorded finding, leaves each such debt
until someone works its issue; the reasons to wait keep an audit from repairing an issue that waits
on purpose, a later discussion included.

**Relies on:**

- `design@agent-skills@existing-heads-on-touch`

### A finding of an audit on the installed text is sent upstream, in one file per audit in the shape of the retrospective's workflow file, and never edited in the installing project `##installed-text-finding-sent-upstream-per-audit`

A finding on the installed text is never edited in a project that installs it, per
`skill@knowledge-architect-agent-configuration@installed-files-never-edited`. It is sent upstream,
in one file per audit, written when the audit stops from the report files of its passes, in the
shape of the file in which a retrospective sends the workflow's findings, so it reaches the project
that publishes the workflow by the same route, per `design@agent-skills@retrospective-destination`.
A finding of the interaction of the installed text and the project's own is split into its side on
each text, each side with one outcome, so a finding still takes exactly one, per
`design@agent-skills@audit-outcomes`. The installed text holds no branch for the project that
publishes the workflow, which edits the installed text at its source by its own instructions.

**Relies on:**

- `design@agent-skills@audit-outcomes`
- `design@agent-skills@retrospective-destination`

### No outcome leaves a confirmed finding to judgement, so an installed instruction read two ways is repaired even where every act it allows is acceptable `##confirmed-finding-never-left-to-judgement`

No outcome leaves a confirmed finding to judgement. Each installed instruction says what it requires
plainly enough to follow without guessing what it means, per
`design@agent-skills@no-two-installed-instructions-contradict`, so an instruction that a
reading confirms is read two ways is repaired, even where every act it allows is acceptable. What no
instruction covers is left to judgement on purpose, per
`goal@only-needed-instructions`, and is no finding. The rival outcome, a finding
of two readings left to judgement where no text rules either act out, leaves such an instruction
standing, against that head. Its cost stands: each repair writes new text, which
`design@agent-skills@convergence-count-scope` counts apart and
`design@agent-skills@repair-proposals-audited` reads before the repair lands.

**Relies on:**

- `design@agent-skills@no-two-installed-instructions-contradict`

### One adversarial verifier per auditor tries to refute that auditor's drafts inside the run `##verifier-in-the-run`

The verifier is the axis's own auditor under a verify brief, per
`design@agent-skills@audit-agent-per-axis`, in its auditor's worktree. It checks every quotation
against the tree, a quotation or an attribution of the owner against the question it answered, and
that what a draft describes exists. It marks known a draft whose finding an issue entry records only
where it has read the entry whole and found a reason to wait in it, per
`design@agent-skills@recorded-finding-waits-only-on-a-reason`, since the issues listing shows none, and kept a draft on the
kept list. The audit's saved workflows count as known the drafts so marked, by the field each
verifier returns. It marks a finding that a ruling's premise has proved false as
bearing on that ruling, and leaves it to the session. Its verdict per draft is verified, refuted or
plausible, with a reason, and a refuted draft is kept with its reason, for the session's sample. It
reads the kept list, the issues listing, the commit messages of the audit's earlier passes and the
report file of every earlier pass of its axis, of any audit, so it can make the refutations that
rest on the rulings already taken. The report files are found by their path, which names the axis,
since one git range cannot hold two audits of the axis without every commit between them.

In the agentic-workflow axis, each auditor's drafts go to its verifier as soon as the auditor
returns, and the verifier splits a finding of the interaction of the installed text and the
project's own into its two sides, per `design@agent-skills@workflow-auditor-agent`. In the
design-record axis, the verifiers start after the calibration, which needs every group's drafts,
and each judges again, under a reading the calibration proposes, its group's drafts that reading
bears on, per `design@agent-skills@calibration-in-the-run`. A design-record verifier judges only
the draft of record of a sample entry, its own group's; it reads a sample of the drafts that find
their entry conforming, at least one, and where one is wrong it reads again that auditor's other
drafts on the same rule; and on a re-check it classifies each finding as on old or new text.

One verifier per auditor reads the corpus once per auditor and sees that auditor's drafts together,
so the drafts that share a wrong draft's class are read by the same agent, against the same
corpus, in one verify step. The nearest rival, one verifier per draft, reads the whole corpus once
per draft: at the fourth pass of the agentic-workflow axis on this repository, 63 drafts against 16
auditors. The plan document of that work holds the measurement, and
`git log --diff-filter=D --name-only -- docs/plans/` finds it.
A verifier's verdict is the independent verification of each draft, per
`design@agent-skills@at-least-one-independent-verification`, and nothing a verifier passes is
applied before the session's verification, per `design@agent-skills@session-verifies-the-report`.

**Relies on:**

- `design@agent-skills@at-least-one-independent-verification`
- `design@agent-skills@audit-agent-per-axis`
- `design@agent-skills@recorded-finding-waits-only-on-a-reason`

### An audit runs on an occasion whose own work needs the record read under the rules, never on a period `##audit-triggers`

The owner's request is the main occasion. A version that changes the rules recorded content must
meet names, in its Migration entry, the section that brings a project's record to them, by its
title, verbatim: an audit axis's section of `skill@knowledge-architect-project-audit`, or the
goal-setting skill's review of the whole goal set,
`skill@knowledge-architect-goal-setting@whole-set-review`, per
`design@knowledge-architect@changelog-entries`. `skill@knowledge-architect-setup@moving-the-pin`
lists each Migration entry that names such a section and opens an issue for each, which holds the
owed audit until the owner schedules it, per
`design@agent-skills@owed-audit-waits-for-the-owner-s-schedule`, but an axis whose whole corpus is
empty, which would read nothing; `skill@knowledge-architect-setup@existing-documentation` runs the
design-record axis at the end of the work that moves a project's documents into the homes. Each
occasion is one whose own work needs the record read under the rules. The rival, a periodic audit,
has no evidence for a period, and `design@agent-skills@behaviour-additions-need-real-use` asks for
one.

A change under which every record that met the old rules still meets the new ones names no section,
since an audit at the pin move would find nothing to bring into line; any other change of those
rules names it, however rare the case it makes fail, since no other occasion brings an adopting
project's record to the new rules, per `rejected@agent-skills@head-repaired-only-when-touched`. The
rival, an exception for any change with no recorded content that fails it, loses because the record
an adopting project holds is not this repository's, and no occasion but the entry brings it to the
rules.

A change to the default criteria of a Component names no section, since no project's work needs its
record read under them at the pin move. A head's reasoning over the criteria, per
`design@agent-skills@component-head-reasons-over-each-criterion`, is read when a split or a merge of
its Component is weighed, and that work applies the criteria as they stand, so a pass of the
design-record axis, which reads every entry of the record, brings nothing that occasion does not. A
head left reasoning over criteria that changed is the cost the repair on touch of
`rejected@agent-skills@head-repaired-only-when-touched` names, a record left under the old rules,
taken here because the one occasion that reads that reasoning brings it to the criteria. The rival,
a Migration entry naming the design-record axis, costs every adopting project a pass over its whole
record for the few paragraphs it would change, and has a project re-argue each Component's existence
when no split or merge is weighed.

The entry cites no section, since no changelog holds a reference, per
`design@knowledge-architect@changelogs-hold-no-citation`. The title is verbatim because the session
that moves the pin matches the entry to a section by its words alone, and an entry worded otherwise
than the title is a trigger that match misses. Two rivals lose. A category of its own, such as
`Audit`, cannot hold the trigger: one entry is both a Migration, what the project must change in
its own files, and the trigger of the section that makes the change, and an entry sits under one
category. A structured field of the entry, checked against the shipped sections, is specific to
this repository: the grammar of an entry is compiled into the checker for every project, per
`design@model@changelog-entry-categories`, and would carry a field that one project uses.


**Relies on:**

- `design@agent-skills@behaviour-additions-need-real-use`
- `design@knowledge-architect@changelogs-hold-no-citation`
- `design@model@changelog-entry-categories`
- `design@knowledge-architect@changelog-entries`

### An owed audit waits in its issue for the owner's schedule, and the session that merges the pin move asks whether to run it, with no default `##owed-audit-waits-for-the-owner-s-schedule`

The pin move opens one issue for each audit or review a Migration entry owes, per
`design@agent-skills@audit-triggers`, and runs none of them; each runs when the owner schedules it,
in a branch of its own started from the main branch once the pin move has merged, and the session
that merges the pin move asks the owner, in the message that reports the merge, whether to run each
one next, naming its issue, with no default. Until an audit runs, the project's record keeps working
under the installed text, since the pin move makes every other change its Migration entries name,
and a pass of an axis is work of its own, beside the pin move's mechanical migrations.

The owner reported that adopting projects never run such an audit at the pin move, and hold it in
an issue run at the owner's discretion. Thaum shows it,
`path@elsewhere@thaum/docs/open-issues/agentic-workflow-audit-owed.md`, owed since 0.8.0 at a pin of
0.11.0; ventus holds such an issue,
`path@elsewhere@ventus/docs/open-issues/tripwire-audit-after-0-11.md`, for an axis whose corpus
there is empty. The owner also reported, in thaum, that the pin move should have asked to run the
owed tripwire audit: a merge that names no owed audit leaves it to a reading of the issue list that
no occasion schedules.

Two rivals lose. The pin move running the audit puts a pass of an axis, work of its own, inside a
change of mechanical migrations, at a moment the project's record needs no audit to keep working.
The question put with a default to run the audit next,
`rejected@agent-skills@owed-audit-offered-with-a-default`, schedules the audit against the owner's
schedule: a default put to the owner is built unless the owner stops it, per
`primer@question-authority`, so an owner who does not answer gets the audit run next, while only the
owner weighs when the project needs it.

**Relies on:**

- `design@agent-skills@audit-triggers`

### Each audit axis has an installed agent of its own, which carries the axis's standard `##audit-agent-per-axis`

The agent's definition reaches a subagent from its first token, so the axis's standard does not
depend on what a brief asks it to read, and a second axis adds an agent rather than a branch inside
one text. Its read-only rule is in its body, since its tools include a shell. The rival, one
generic auditor briefed to read the axis's section of the skill, puts the standard behind a read the
brief must ask for.

The design this decision did not keep: `rejected@agent-skills@one-generic-auditor-agent`.

### A project audit repairs the whole record at once, on each occasion an audit runs `##audit-repairs-the-whole-record`

Beside the repair of a head a change touches, `design@agent-skills@existing-heads-on-touch`, a
project audit brings every head and every rejected alternative to the rules at once, under
`design@agent-skills@audit-method`, a change that relaxes or turns a ranking or a report a head
attributes to the owner going to the owner on one list, on the occasions of
`design@agent-skills@audit-triggers`. Its premise is the owner's report, a judgement of expected
use: with the changes then made to the conditions and the shapes of decision records, the owner
reported expecting that projects migrating at the next pin would need to bring their design homes
to them, a need each later change under which recorded content that met the old rules can fail the
new ones renews. A repair on touch never
reaches a head no change touches. The rival, the repair on touch alone, leaves a project's record
under the old rules after its migration.

The design this decision did not keep: `rejected@agent-skills@head-repaired-only-when-touched`.
