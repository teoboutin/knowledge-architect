# Agent skills design: The retrospective

## The retrospective

### An unrecognised transcript line reaches this repository through the command's header, the transcript reviewer's report and the retrospective's item on the checker `##unrecognised-entries-reach-upstream`

The header of `klarch transcript` ends, where it names any line or value it does not recognise, with
the line asking for each to be reported as a finding on the checker in the retrospective, per
`design@transcript@transcript-format-tolerated-and-reported`. The transcript reviewer lists each such line
under "Met outside the task", so the session receives it, and the retrospective's item on the
checker, `skill@knowledge-architect-retrospective@what-it-examines`, carries it to the workflow's
file. A reader of the format the harness documents as internal learns of a change only from the
sessions of the projects that use it, which `goal@the-workflow-improves-through-real-use`
relies on.

The route is the owner's choice between two shapes neither of which failed a constraint, over a
standing question of the retrospective, `rejected@agent-skills@retrospective-asks-for-unrecognised-lines`,
which every retrospective of every project would load and answer though most of their sessions
never ran the command. Its cost: it relies on the session carrying the header's line, or the
reviewer's report of it, into its retrospective.

**Relies on:**

- `design@transcript@transcript-format-tolerated-and-reported`

### A retrospective is offered at a moment an event names, never at one the agent judges `##retro-trigger`

The retrospective is offered when one of three events occurs: a branch the session worked on has
merged into the main branch, a plan document has left, or the owner says the session is ending. It
runs only if the owner accepts. A moment named by an event can be followed by any agent where "a
moment it judges right" could not.

### A retrospective is offered at most once per session `##retro-offered-once`

The retrospective is offered once per session, at the first of the moments
`design@agent-skills@retro-trigger` names, and not again at a later one. Offering it once keeps it
from interrupting work.

### A retrospective watches, by a standing question argued on its own, a decision or a goal whose failure only real use shows `##premortem-as-watch-points`

Real use is the test of the workflow, per `goal@the-workflow-improves-through-real-use`, which asks
that what real use shows unclear, missing or wrong in the workflow reach knowledge-architect and
change it. Each standing question of the retrospective that watches a decision or a goal whose
failure would be seen in real sessions before any check could see it has its argument in a head of
its own or in a comment beside the question in the skill's source, and that argument names what it
watches. Each is answered from the session's side: its own transcript, the
briefs it sent and the reports it received, and a subagent's transcript where an answer needs it.

### The retrospective skill states no count of its standing questions `##standing-questions-uncounted`

The retrospective skill never states how many standing questions it asks, so adding one changes no
count.

### A retrospective asks whether the session needed to change an installed file `##retrospective-asks-about-installed-edits`

Every retrospective asks whether the session needed to change an installed file. The
question watches `design@agent-skills@overlay-by-separate-skills`, whose failure would be seen in
real sessions before any check could see it, per `design@agent-skills@premortem-as-watch-points`.

**Relies on:**

- `design@agent-skills@overlay-by-separate-skills`
- `design@agent-skills@premortem-as-watch-points`

### A retrospective names, one line each, the instructions, installed or the project's own, whose slips a review, a check or the session itself caught before the merge, except a slip another text keeps a finding `##caught-slips-named-by-instruction`

Every retrospective asks which instructions, installed or the project's own, a review, a check or
the session itself caught the session not following, one line each naming the instruction's
section, and nothing else: in the workflow's file for an installed instruction, in the project's file
for one of the project's own. A failure that reached the main branch, and a caught failure that
the slip rule keeps a finding, are named as that finding alone, not here. The question watches the delivery of those instructions, per
`design@agent-skills@premortem-as-watch-points`. `goal@the-workflow-improves-through-real-use` asks
that what real use shows wrong in the workflow reach knowledge-architect and change it, and the
lapse rule of `skill@knowledge-architect-agent-configuration@admission-standard` makes the
recurrence of a lapse at one point of delivery the evidence that an instruction is delivered at the
wrong moment. A caught slip is no finding, per `design@agent-skills@caught-slip-is-no-finding`,
so this answer is the channel by which
its recurrence reaches the intake that can move the instruction: this repository's for an installed
one, and the project's own for one of the project's, which applies the same lapse rule, per
`design@agent-skills@intake-shares-the-admission-standard`. Each intake counts the lines per
instruction, as rows of one issue entry: a project's intake those of its project files, with each
file's main commit, and this repository's those of received workflow files, per
`design@knowledge-architect@received-caught-slips-tallied`. A line carries the instruction alone,
which is what the lapse rule reads, so an intake gives its lines no analysis. "Recurs" takes its
plainest reading in the lapse rule, more than one occurrence, so no threshold is invented: an
instruction whose rows come from two files or more recurs, and the intake opens an issue on its
delivery and moves its rows there. An issue opened on the first caught slip of each instruction
loses on the lapse rule, under which one lapse is no evidence. Recurrence is counted over files,
one per retrospective of one session, not over branches, since the workflow file of a project that
pins the checker names no branch, per `design@agent-skills@version-line-names-the-main-commit`; a
project's intake counts its project files the same way, so that a project's own caught slips follow
the rules of installed ones. A row older than the last change of its instruction's delivery is set
aside before an issue opens, since an intake that opens work on a finding without checking whether
it is already repaired records work already done, as
`rejected@agent-skills@retrospective-finding-straight-to-issue` measured. The count fires no
tripwire and judges no decision wrong: it feeds the lapse rule, which moves where an instruction is
delivered, so it does not bring back `rejected@agent-skills@recurrence-of-slips-fires`, whose count
would fire a tripwire on the review of the work doing its job. The nearest rival,
`rejected@agent-skills@caught-slips-left-uncounted`, the slip rule with no such answer, would filter
the recurrence out in the consuming project, against that goal.

**Relies on:**

- `design@agent-skills@premortem-as-watch-points`
- `design@agent-skills@caught-slip-is-no-finding`
- `design@agent-skills@intake-shares-the-admission-standard`
- `design@agent-skills@version-line-names-the-main-commit`

### A retrospective asks whether the session wrote a reference or a path without backticks because no checked form expresses it `##retrospective-asks-about-pointers-without-backticks`

Every retrospective asks whether the session needed to write a reference or a path without
backticks because no checked form expresses it. The question watches
`principle@plain-text-is-no-repair`, whose failure would be seen in real sessions before
any check could see it, per `design@agent-skills@premortem-as-watch-points`. It is the one channel
by which a checked form missing from the checker, met in a consumer project, reaches this
repository, since the consumer's own entry for it is not citable here.

**Relies on:**

- `principle@plain-text-is-no-repair`
- `design@agent-skills@premortem-as-watch-points`

### A retrospective asks whether an installed rule about code or about a split proved too hard or too strict, or was followed against the work's interest `##retrospective-asks-about-rules-on-code-and-splits`

Every retrospective asks whether an installed rule or guideline about code or tests, or about
splitting the project into Components, its code into modules or a design home into subjects, proved
too hard or too strict, or was followed against the work's interest. The question watches
`goal@the-workflow-leads-to-better-code`, which aims what the workflow says about code and tests at
code of better quality, and `goal@projects-are-split-into-modular-units`, which makes one purpose
per unit a direction and fixes no rule of splitting, per
`design@agent-skills@premortem-as-watch-points`: the default shape, the default criteria, the module
guidelines and the subject standard that serve them are learned from use, per
`design@agent-skills@default-code-shape`, `design@agent-skills@component-criteria-are-guidelines`,
`design@agent-skills@module-split-guidelines` and `design@agent-skills@subject-split-standard`.

**Relies on:**

- `design@agent-skills@premortem-as-watch-points`

### A retrospective watches the division of work with agents from both sides: work the session carried that an agent could have, and an agent that came back unfinished or with a report the session could not act on `##retrospective-watches-the-division-of-work`

Every retrospective asks whether the session carried work an agent could have carried, and whether
a dispatched agent came back unfinished or with a report the session could not act on without
redoing the work. The two questions watch `design@agent-skills@work-divided-by-judgement`, whose
failure would be seen in real sessions before any check could see it, per
`design@agent-skills@premortem-as-watch-points`; the second also brings the evidence
`issue@agent-skills@dispatched-agents-write-their-report-as-they-work` waits for. The set is these
two, since each watches one direction of that head's failure, and both leave together if it is
reversed.

**Relies on:**

- `design@agent-skills@work-divided-by-judgement`
- `design@agent-skills@premortem-as-watch-points`

### A retrospective asks whether a returned conclusion proved wrong after its independent verification, or was verified again where no skill asked `##retrospective-asks-about-verified-conclusions`

Every retrospective asks whether a returned conclusion proved wrong after its independent
verification, or was verified again where no skill asked. The question watches
`design@agent-skills@at-least-one-independent-verification`, whose failure would be seen in real
sessions before any check could see it, per `design@agent-skills@premortem-as-watch-points`.

**Relies on:**

- `design@agent-skills@at-least-one-independent-verification`
- `design@agent-skills@premortem-as-watch-points`

### A retrospective asks whether a review, the owner or a later step found an entry bearing on the work that the record search had not returned, and why the search missed it `##retrospective-asks-about-missed-entries`

Every retrospective asks whether a review, the owner or a later step found a register entry bearing
on the work that the record search had not returned. The question watches the record search,
`design@agent-skills@record-searched-before-the-work` with the bound of
`design@query@worklist-bound-is-40000-words`, and the selection it reads, per
`design@agent-skills@search-reads-a-selection`, whose recall in real use no measurement stands behind yet, under
`goal@records-reach-their-reader`, which asks that a recorded item reach the work it bears on, per
`design@agent-skills@premortem-as-watch-points`. In a consuming project a missed entry is caught by
that project's review and stays there, so the question is the one channel by which a miss reaches
this repository; its four causes tell a searcher's judgement, and an entry outside the selection
that the seed review did not pull in, from an entry or a part of the work that came after the
search, the last of which `issue@agent-skills@a-record-search-misses-what-is-added-after-it` records
instances of.

**Relies on:**

- `design@agent-skills@record-searched-before-the-work`
- `design@agent-skills@premortem-as-watch-points`

### A slip caught before the merge is no finding of a retrospective, and is named only in the answer on caught slips, unless another text makes it a finding `##caught-slip-is-no-finding`

A slip is a failure to follow an instruction that exists and is clear, which the review of the
session's own work, a check run on it, or the session itself caught before the merge. A retrospective
reports it as no finding: it is named in one line of the answer on caught slips,
`design@agent-skills@caught-slips-named-by-instruction`, and nowhere else, whatever cause in the
text the session names. A slip that reached the main branch is a finding. A case another text makes
a finding stays one, named as that finding alone: a misstated ruling of the owner that the
retrospective's paragraph on such a ruling makes a finding, per
`design@agent-skills@misstated-ruling-rated-by-what-it-changes` and
`design@agent-skills@ruling-read-by-its-direction`, and a case that the standing question on a
pointer written without backticks or the one on a mechanical task names also a finding. A failure
the owner caught is no slip: it stays a finding through the read-back of what the owner corrected,
unless it is a minor misstated ruling, which the paragraph on such a ruling makes no finding once
caught before the merge, per `design@agent-skills@misstated-ruling-rated-by-what-it-changes`.
The rule reaches findings alone: the answers to the standing questions stay as they are, so the
question on a missed entry keeps its channel, per
`design@agent-skills@retrospective-asks-about-missed-entries`.

The word slip is that of `design@agent-skills@slip-is-no-firing`, widened to a slip the session
itself caught: a failure the session catches in its own work is the procedure of that work working
as much as one a review catches, and a finding on it costs each intake a reading as much. Watching
lapses through findings reports only those a review caught, at a volume each intake pays to read,
and the one lapse that justifies a change of text is a recurrence at one point of delivery, per the
lapse rule of `skill@knowledge-architect-agent-configuration@admission-standard`, which the answer
on caught slips carries, one line per slip; how an intake counts that recurrence, and why the count
fires no tripwire, is `design@agent-skills@caught-slips-named-by-instruction`. The nearest rival,
`rejected@agent-skills@caught-slip-kept-as-finding-by-its-cause`, keeps a caught
slip a finding where the session names its cause in the text; that cause admits nearly every lapse
of a rule of the primer, so it lowers the volume each intake reads by almost nothing.

**Relies on:**

- `design@agent-skills@caught-slips-named-by-instruction`

### No standing question of the retrospective watches the primer's delivery by an import line `##no-question-watches-the-primer-delivery`

No standing question of the retrospective watches the primer's delivery by an import line,
`design@check@primer-import-line`. `goal@only-needed-instructions` asks that the workflow state
only what an agent needs, and the question is not needed: a session without the primer fails where
the owner sees it, with no references and no registers, and a question that watches the delivery
returns lapses, none reporting a primer missing from a context, by the count of
`rejected@agent-skills@primer-delivery-watched-by-a-question`. The lapses reach this repository
through the answer on caught slips, `design@agent-skills@caught-slips-named-by-instruction`. The
doubt that another provider or harness may not load the primer is recorded in
`rejected@agent-skills@head-rules-in-decision-recording` and
`rejected@check@session-start-hook-primer`.

**Relies on:**

- `design@check@primer-import-line`
- `design@agent-skills@caught-slips-named-by-instruction`

### No issue and no rejected design waits on a later count of the lapses retrospectives report `##no-lapse-after-count-awaited`

No issue and no `rejected` entry waits on an after-count: a count of the lapses or slips reported in
the retrospective files of a later batch or release, compared with an earlier count. Such a count is
too hard to put in place, and the slip rule, `design@agent-skills@caught-slip-is-no-finding`, leaves
none to take: a caught lapse is no finding, and its line names its instruction alone. The owner
reported that the volume of consumers would never give statistically meaningful data. A delivery
that fails shows as a slip that reached the main branch, reported as a finding, or as the recurrence
of an instruction in the tally of caught slips. The nearest rival, a count of the repair commits of
`design@agent-skills@review-cost-counts`, counts every kind of repair, not one kind of lapse, so a
fall in it could not be attributed to a new delivery.

**Relies on:**

- `design@agent-skills@caught-slip-is-no-finding`

### A tool or a procedure a session set up or changed is reported in the retrospective's workflow file, with the part the session finds generic `##tool-report-moment`

The retrospective asks whether the session or one of its subagents set up or changed a tool or a
procedure that makes the project's development more efficient or the project better, and has the
answer name, for each, what it does, the part the session finds generic and the part particular to
the project, and whether the version the session used ships the generic part. It is answered in the
workflow's file, whatever the session judges of the tool's worth.
`goal@generic-tools-and-procedures-are-shipped` asks that the generic part of such a tool be
shipped once knowledge-architect's owner takes it in, and the owner can take in only what reaches
the owner; the choice is the owner's, per `goal@the-owner-decides`, so the session reports and does
not filter.

The workflow's file is the one installed channel from a consuming project to this repository. Each
rival loses on the route it lacks: the project's file goes to the project's own intake, and only a
fix of the installed text or of the checker leaves it, per
`design@agent-skills@installed-fix-goes-upstream`, which a tool to ship is not; a review axis at the
merge leaves its findings in the project; a primer instruction to report a tool when it is set up
has no file to write into before the retrospective runs. A project's improvement of a shipped tool
reaches the same file, per `design@agent-skills@upstream-tool-loop`. The cost is that of
`rejected@agent-skills@retrospective-asks-for-unrecognised-lines`: every retrospective loads the
question, though most sessions set up no tool. That design lost because a route costing nothing
existed, the command's header; no such route exists for a tool set up in a project, so the load is
accepted. A report is lost when no retrospective runs, the loss
`design@agent-skills@installed-fix-goes-upstream` accepts for an item met outside the task, and so
is a tool set up after the retrospective of its session ran, since a retrospective is offered once
per session, per `design@agent-skills@retro-offered-once`.

**Relies on:**

- `design@agent-skills@installed-fix-goes-upstream`

### A retrospective counts what each branch merged in its session cost in review and in correction `##review-cost-counts`

For each branch merged in its session before it runs, the retrospective counts what the workflow
would have spared had it worked better. `goal@agents-get-a-complete-workflow` asks the workflow to
raise the efficiency of the agents' work, and a review round, a repair or a correction is efficiency
lost; no other instrument counts them. The counts are three today: the review rounds, each dispatch
of one or more reviewers counted once, the commits that repaired a review's findings, a repair
folded into an earlier commit counted as one, and the times the owner corrected work that departed
from a recorded decision. A round is counted, not a reviewer, since the series carried from before
the question counts rounds, and a count in another unit would not compare with it. `design@agent-skills@review-cadence` names these counts as the measure of
whether its dispatches are too many; a round counts a review whatever its number of axes, so that
measure reads the rounds beside the axes each report names. They are counted per merged branch, never per pull request or CI run, since the
installed text requires neither, per `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`.
A repair is counted whether appended or folded, since `skill@knowledge-architect-review@what-review-leaves`
folds a repair that would leave an earlier commit failing, and a count of commits alone misses it.
The counts are answers in the workflow's file, so the series reaches this repository, where
`issue@agent-skills@the-review-cost-counts-are-not-compared-yet` holds it.

**Relies on:**

- `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`

### A retrospective reports an instruction followed at a cost that neither the result nor its reason needed `##needless-instruction`

An item of a retrospective is **needless** when following an instruction cost work that neither the
session's result nor the instruction's stated reason needed, a fourth kind beside unclear, missing
and wrong, in the fragment the retrospective and the intake host, per
`design@agent-skills@shared-text-fragment`. `goal@only-needed-instructions` asks that the workflow
state only what an agent needs, and none of the three other kinds reports an instruction whose cost
no result needed, so real use, the test of `goal@the-workflow-improves-through-real-use`, otherwise
reports nothing of that kind against that goal. The nearest rival, the agentic-workflow axis of the audit, finds statements no act needs
by reading the text, and cannot see what following one cost in use.

A needless item is the evidence of one task at one moment, so its repair is weighed as
`design@agent-skills@one-session-cost-weighed-before-removal` says. The removal itself takes the
causes of a repair that already exist, of `design@agent-skills@root-cause-repair`, a structure the
work did not need or a rule written for one interaction; an instruction agents perform passes the
need test of
`design@agent-skills@statement-names-an-act`, so a needless finding is never routed as an
instruction no agent performs. A cost that a rule about code, tests, or the split into Components,
modules or subjects of a design home imposes on purpose is reported under the standing question on those rules of
`design@agent-skills@retrospective-asks-about-rules-on-code-and-splits`, where its cost is weighed against its reason.

### A retrospective's files go where the owner directs, and nothing of them leaves the machine before the owner's reading and word `##retrospective-destination`

The owner reads both files verbatim and may edit them. The workflow's file can become a public
issue on another repository, and a finding written in a session can carry the project's content, so
nothing of either file leaves before the owner has read it. On the owner's word, and where the owner
directs, the workflow's file becomes an issue on knowledge-architect's repository, through `gh` or
by the file and the address, and the project's file goes to an intake, per
`design@agent-skills@project-file-goes-to-an-intake`. The repository is the workflow's own
upstream, the one name of a project the shipped text holds.

### A kept finding of a retrospective's project file is analysed by an intake before it becomes an issue `##project-file-goes-to-an-intake`

The project's file goes to an intake, `design@agent-skills@intake-skill-home`, which analyses each
finding before anything changes in the project, since the analysis finds what
a direct entry would record wrongly: a finding already repaired, already recorded, resting on a
false premise, or proposing a fix that would reverse a recorded head. The direct path is
`rejected@agent-skills@retrospective-finding-straight-to-issue`, with the measurement that
defeated it.

### The intake of a retrospective's findings is an activity with an installed skill of its own, apart from the retrospective `##intake-skill-home`

`skill@knowledge-architect-retrospective-intake` analyses a project's own retrospective files
finding by finding, writes the analysis, and decides each finding's outcome as
`design@agent-skills@intake-outcome-authority` says. The retrospective writes the files; the intake takes them later, on the owner's
word. `goal@agents-get-a-complete-workflow` names the intake among the
workflow's activities.

The two produce different artifacts, two files outside the project and an analysis inside it,
which makes them two activities by the dispatch rule of
`skill@knowledge-architect-agent-configuration@where-text-goes`. They also run at different
moments. The owner's account of the practice: an intake runs on the owner's word, nearly never
right after the retrospective unless a finding is critical, usually in a fresh session with no
memory of the work, on several files at once and on a later branch. The intake applies again while
its outcomes are carried out, on branches the retrospective's trigger does not name. So the
retrospective offers no intake at its own end: the project's file waits where its files went until
the owner hands it to an intake. The nearest
rival, a section of the retrospective that avoids describing twice how the report is read, loses
on that practice: a session with no session to examine would load the procedure for examining one,
and every retrospective offer would load the intake. The intake hosts the report's format and the kinds of a defect as fragments the retrospective
hosts too, so each is written once, hosts the expectations fragment as the retrospective does, per
`design@agent-skills@expectation-set-bounds-scope`, and points to the retrospective's form for citing
a finding; `design@agent-skills@one-skill-per-activity` admits it, since an agent reads another skill only at a step that points to it. A project adds to the intake through a skill
of its own, per `design@agent-skills@overlay-by-separate-skills`.

### A project's intake analyses only its own retrospective file `##intake-takes-the-project-file`

The installed intake takes the project's file of a retrospective, and resolves nothing of the
workflow file of the same retrospective; it writes to that file only under the outcome of
`design@agent-skills@installed-fix-goes-upstream`. The workflow file goes upstream, per
`design@agent-skills@retrospective-destination`.

A consuming project does not do the workflow's own job: what real use shows unclear, missing or
wrong in the workflow reaches knowledge-architect and changes the workflow there, per
`goal@the-workflow-improves-through-real-use`. The checks that judge a workflow finding,
whether it still applies, whether it is already recorded, whether its fix reverses a recorded head,
read the workflow's history, design homes and rejected alternatives, which a consuming project does
not hold. The nearest rival, a triage of the workflow file in the project before it is sent, would
judge in the consuming project findings whose checks need that history. The retrospective's own
filter, a slip caught before the merge named in one line, per
`design@agent-skills@caught-slip-is-no-finding`, needs no history, and keeps the recurrence of a
caught slip reaching this repository.

**Relies on:**

- `design@agent-skills@retrospective-destination`
- `design@agent-skills@caught-slip-is-no-finding`

### A finding whose fix lies in the installed text or in the checker is sent upstream, added to the workflow file or to the issue that carries it `##installed-fix-goes-upstream`

A finding of the project's file whose fix lies in the installed text or in the checker takes the
outcome "sent upstream". Where the retrospective's workflow file is not sent yet, the finding is
added to it, with the next number of its letter, its id and the project file's each naming the
other. Where the issue that carries the workflow file exists and can be edited, its body is edited
and a comment names the added finding, so that those who follow the issue see it. Where neither
applies, a new issue carries it. Two premises are assumptions, not measured: that the author of an
issue can edit its body, and that a body edit notifies nobody where a comment does. Nothing leaves
before the owner has read it, per `design@agent-skills@retrospective-destination`.

The set is closed to the two: the installed text, which the project never edits, per
`design@agent-skills@overlay-by-separate-skills`, and the checker it pins are the text and code a
project takes from the workflow without owning them, and the workflow's repository, which the
outcome reaches, maintains both and nothing else. The three other outcomes each lose such a
finding: handled now, it has
nothing the project can edit; as an issue, it sits in the project's register, where it cannot
close and which the upstream cannot cite, per `design@agent-skills@retrospective-asks-about-pointers-without-backticks`; as
no change, it is dropped. The audit sends its findings on the installed text upstream for the same
reason, per `design@agent-skills@installed-text-finding-sent-upstream-per-audit`. Adding a finding to a workflow file not yet sent
is the session's, since the file stays on the machine and the owner reads it whole before it leaves;
editing the issue that carries it, or opening a new one, is a publication, the owner's, per
`goal@the-owner-decides`.

An item a session meets outside its task whose fix lies there takes the same route, per
`primer@met-outside-the-task`: it goes to the workflow's file of the session's retrospective, and
the project's table of outcomes gives it neither a fix nor an issue entry, for the reason above. What
the project adds to the installed text or to the checker, a skill of its own or a check its own
build adds, is the project's own text and code, and an item on it takes the table's rows. The
route is stated in the primer because the primer is the one text every session holds when it meets
such an item, where the retrospective, the intake and the audit reach only a session that runs one
of them; the owner saw sessions spend time and effort deciding where such an item goes, and some
open it as an issue entry of the project. The route for such an item is the owner's: the owner
chose the retrospective's workflow file as its destination, and chose for now to accept that the
item is lost when no retrospective follows over a shape that writes it down before a retrospective
runs, which no goal ranks: the owner holds the retrospective optional, run only on the owner's
word, per `design@agent-skills@retro-trigger`, and sent only on it, so that it is imposed on no consuming project, and had no better shape in view. A
report of `design@agent-skills@tool-report-moment` carries the same loss. The
issue entry that `primer@where-knowledge-goes` asks for beside a pointer no checked
form expresses is still opened in the project, since that pointer must sit beside a reference the
project's checker resolves; the gap it records goes upstream all the same. The route is a
paragraph after the primer's table, not a row of it: the table gives an item its first matching
row, so a row after row 1 would never reach an item that bears on the current work, and the item
would go upstream only when it does not.

**Relies on:**

- `design@agent-skills@retrospective-destination`
- `design@agent-skills@overlay-by-separate-skills`
- `design@agent-skills@retro-trigger`

### The intake's session decides each finding's outcome by authority, and puts to the owner only what the owner holds `##intake-outcome-authority`

The session decides each outcome as `primer@question-authority` routes it, per
`design@agent-skills@questions-go-to-their-authority`: what the goals, the record, the code and
the sources settle is the session's, recorded in the finding's `Outcome` line with its ground; a goal
to change, a fact only the owner holds, a fork, a contradiction no argument resolves and a
publication are the owner's, each an owner item whose line stays pending until the owner rules.
"Handle now" or "an issue" is the session's by the rule the review and the audit apply: the
finding's work lands in the intake's branch, or needs a branch of its own. It serves
`goal@the-owner-decides`, under which agents decide what the record settles, so a
question the record answered is not the owner's: at the intakes of this repository, about 6 rulings in 7 approved the
session's default. Of the 356 `Outcome` lines of the 60 analyses deleted from
`path@knowledge-architect@docs/retrospective-reports/` up to commit 6f75bc98, 305 begin with
"approved" or "accepted", taken again with:

```sh
git log 6f75bc98 --diff-filter=D --name-only --format='C %H' -- docs/retrospective-reports/ \
  | awk '/^C /{c=$2;next} NF{print c,$1}' | grep -v README \
  | while read c p; do git show "$c^:$p"; done \
  | grep -E '^\s*[-*]?\s*\*\*Outcome' | sed -E 's/.*\*\*Outcome:?\*\*:? *//' \
  | grep -ciE '^(approved|accepted)'    # and without the last grep, wc -l for the 356
```

About 25 of the other lines, by a reading of each, brought an argument, a fact, an intent or a new
shape; those keep their moment, since the analysis is read before the merge. The nearest rival, a batch
confirmation of every default, keeps the question with the owner, and a word that hands judgement
over is no ground, per `rejected@agent-skills@delegated-decision-state`. The incumbent, the owner's
ruling owed on every finding, is `rejected@agent-skills@owner-rules-each-intake-finding`.

The analysis keeps its shape, one section per finding with its evidence and its `Default` and
`Outcome` lines, and the summary in the conversation says of each line who holds it, so that the
owner sees every finding and its kind and can bring a fact, an argument or an intent to any of them
before the merge, as `goal@the-owner-decides` asks of every decision the agents
make. The session weighs such an
addition as any other, per `design@agent-skills@intent-through-goals-not-overrule`.

**Relies on:**

- `design@agent-skills@questions-go-to-their-authority`

### An analysis of a project's retrospective file is committed at once, its owner items ruled before the branch merges, and leaves with its last outcome `##committed-intake-analysis`

The analysis is one file per analysed file in docs/retrospective-reports/ at the project's root,
which no checked form names, per
`issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check`,
named by the analysed file's stem, a row of the primer's knowledge table, per
`design@agent-skills@knowledge-table-home`. Each finding's section ends with a default and its
outcome, the session's decision or the owner's ruling, except a section that points to a cluster
analysed in another file, which takes the outcome given there, so that one outcome is given once and
cannot differ. The file is committed as soon as it is written, the owner items pending; the work
proceeds on every default but a part that rests on a goal to change, a contradiction or an action
that cannot be undone; an owner item's outcome counts as carried out only once it is ruled, so the analysis cannot leave
while one is pending; and the branch that
holds the analysis merges once no `Outcome` line is pending, per
`design@agent-skills@default-ruled-before-merge`, whose rival, the wait for every ruling, interrupts
the work and makes a default no default. The issues its outcomes open are opened and the findings
handled now are handled, in the commits their routes need; the commit that carries out its last outcome, or a later commit of the same branch,
deletes it. The skill fixes no order of those commits, per
`goal@only-needed-instructions`.

It takes the shape of the audit's report file, `design@agent-skills@committed-audit-report`, whose
argument holds here: the commit messages alone keep the outcomes and lose the evidence each ruling
was given on. A home each project chooses loses too: the skill could name no path, and the primer's
last row, to ask the owner, would fire at the first intake of every project.

**Relies on:**

- `design@agent-skills@default-ruled-before-merge`
- `design@agent-skills@committed-audit-report`

### An intake marks the received project file it analysed once the analysis leaves, and moves it where the owner's instructions name a place `##received-file-marked`

Once every outcome of an analysis is carried out and the analysis leaves, the installed intake
writes a line at the head of the received project file: that it was analysed, that every outcome
was carried out, and the `git log` command that finds the analysis. It then moves the file where
the owner's instructions name a place for handled files, and otherwise leaves it where it lies; it
never deletes one. The mark is the owner's rule; the move answers the owner's practice of keeping
handled files apart from pending ones: a marked file left among pending ones can still be handed to
an intake, since only the owner's directory tells a session which files are handed to it. A deleted
file loses the other side of an interaction finding, which a later intake reads. The installed text
names no directory, since the retrospective writes its files where the owner directs, and a fixed
one would be a convention of one setup, where
`goal@every-target-project-can-adopt-it` has the workflow hold nothing
particular to one target project;
where the owner keeps them is a fact the owner's own instructions hold. A directory of received files can hold files an earlier intake
analysed, which only the history of docs/retrospective-reports/ at the project's root tells apart, a
path no checked form names, per
`issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check`; the mark tells it
apart where the file stays among them.

### A retrospective's project file names the project's main commit, which its workflow file names only where the project builds the checker from source `##version-line-names-the-main-commit`

The version line of the project's file names the main commit the session's tree contained when its
work began, as the session's first look at the tree reported it, the branch the session worked on, and whether the tree held uncommitted changes, beside the version of
knowledge-architect both files name. No commit of the branch is named, since a merge that rewrites
the branch's commits leaves it pointing at nothing, and no commit of the main branch after the
merge is named either: it holds the session's own work, so the intake would read the blamed text
with the session's repairs in it, and a rebase merge can replace it. The intake reads the blamed text at that commit
before reading it on the main branch, so the reason is respected at the retrospective's version
line and at the intake's check of whether a finding still applies.

Naming the commit stands on the owner's weighing, hedged, that the small saving of time and effort
it gives everyone is worth it, at no cost. It is absent from the workflow file because that
file may become public and holds nothing of the project beyond what a finding needs, per the
retrospective's rule on its two files, the upstream has no use for a consuming project's commit,
and the intake that reads the commit reads the project's file.

### The intake judges a fix of agent-facing text by the standard every writer and judge of that text applies `##intake-shares-the-admission-standard`

`skill@knowledge-architect-retrospective-intake` judges a finding's fix by
`skill@knowledge-architect-agent-configuration@admission-standard`, read whole where it shapes a
fix, and by its lapse rule where it judges a finding's kind: the need test, the evidence an
addition needs and the kind of a gap, the lapse rule, the repair by cause with its instruction
count and net growth, and the record check. This repository's intake of received files, which
follows the installed one, judges by the same standard. What admits a finding is the intake's own: a real
session behind each finding.

The evidence that admits a
finding differs between an audit and the intake: the intake has a real session behind each
finding, as `design@agent-skills@behaviour-additions-need-real-use` asks of an addition, and an
audit never has one. The worth of a fix and its shape do not differ, since both decide edits to the
same text at the same cost; who rules on their growth does, per
`design@agent-skills@audit-net-growth`, since an intake's findings are bounded by real use. The standard's home is the agent-configuration skill, per
`design@agent-skills@admission-rules-home`, and the intake hosts its four fragments, with the rule on a text's size cost, which the step that shapes a fix and the check of a
finding's kind point to, before any edit is written.
