# knowledge-architect design: This repository's agent configuration

## 6. This repository's agent configuration

### Every finding on the workflow that this repository's own use of it produces stays in this repository, never on GitHub `##workflow-findings-stay-here`

A retrospective writes one file for the project and one for the workflow, and the workflow's file
becomes an issue on knowledge-architect's repository where the owner directs it there, per
`design@agent-skills@retrospective-destination`. Here the project is that repository, so the owner
directs the findings of both files to this repository: each is handled, opened as an entry in its
own issue registers, or closed with no change and the reason. An issue on GitHub would be an entry
in an external tracker beside the registers, against
`principle@the-record-lives-in-the-repository`, and a second home for what is outstanding,
against `goal@records-reach-their-reader`, under which each recorded item has one home.

A project audit sends its findings on the installed text upstream, in a file of the shape of the
retrospective's workflow file, per `design@agent-skills@installed-text-finding-sent-upstream-per-audit`. Here the upstream is this
repository, so such a finding is edited at its source, under `path@agent-skills@content/`, with the
outcomes of a finding on the project's own text, and no upstream file is written: the file would
only carry the findings back to the session that found them. Each repair of such a finding, its
proposal and its check included, is an edit of the installed text, so it passes the standard that
`path@agent-skills@CLAUDE.md` sends every such edit through. The installed text holds no branch for
the project that publishes it: such a branch would serve this repository's use of the workflow for
its own text, and every adopting project's sessions would load it, none applying it. So the root
`CLAUDE.md` states this case, in `instructions@repository-skills`.

An item a session meets outside its task whose fix lies in the installed text or in the checker
goes, in a project that installs the workflow, to the retrospective's workflow file, per
`design@agent-skills@installed-fix-goes-upstream`. Here it takes the rows of
`primer@met-outside-the-task` as an item on the project's own text does, for the same reason: the
workflow file would only carry it back to this repository. The root
`CLAUDE.md` states this case beside the other, in `instructions@repository-skills`.

A retrospective reports no finding in the project's file on an occurrence an issue entry already
records or whose fix the session already made, per
`skill@knowledge-architect-retrospective@what-it-examines`. Here the workflow file's findings are
handled as the project's, so the same rule holds for the workflow file: an
issue entry or a fix here is the workflow's own, and a finding on it would only carry back to this
repository what it already holds. The root `CLAUDE.md` states this case beside the others, in
`instructions@repository-skills`.

The rule over a list of the first three members above, which no goal ranks: the owner's ranking.
The rule admits all four.

**Relies on:**

- `design@agent-skills@retrospective-destination`
- `principle@the-record-lives-in-the-repository`
- `design@agent-skills@installed-text-finding-sent-upstream-per-audit`
- `design@agent-skills@installed-fix-goes-upstream`

### Each finding of a workflow file this repository receives, and of its own retrospective project file, gets one of three outcomes, in a committed analysis that leaves when its last outcome is carried out `##committed-findings-analysis`

A workflow file that this repository receives, written by a retrospective or by a project audit's
agentic-workflow axis, from its own sessions or from a project that uses the workflow, and the
project file of this repository's own retrospective, are each analysed finding by finding under
`skill@knowledge-architect-retrospective-intake`, with what `skill@klarch-retrospective-intake`
adds, in a file of `path@knowledge-architect@docs/retrospective-reports/` named by the received
file's stem, the home and the life `design@agent-skills@committed-intake-analysis` gives every
project's analysis of its own file. Each finding gets one of three outcomes: handled now, opened as
an issue, or no change with the reason. The session decides and reports the outcome the argument
from the goals and the record settles, and the owner rules on an outcome only where
`goal@the-owner-decides` gives the owner its question, as the installed intake
does in every project, per `design@agent-skills@intake-outcome-authority`, since what real use
changes in the workflow is decided as that goal says, per
`goal@the-workflow-improves-through-real-use`. The installed intake's fourth
outcome, sent upstream, does not apply, since this repository is the upstream, per
`design@knowledge-architect@workflow-findings-stay-here`. A finding handled now that grows into a
design discussion has its outcome rewritten to name the plan document or the issue that carries it,
so the file still leaves.

The file is the record of the outcomes, each with its ground, the session's decision or the owner's
ruling, so every finding of a received file reaches an outcome that history keeps, per `goal@the-workflow-improves-through-real-use`. Its nearest
rival, the ledger of outcomes in the message of the commit that handles the first finding, fails
on a file whose findings all end in no change: that commit changes no file, and the rebase merge
drops a commit that changes no file, per
`design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`.

**Relies on:**

- `design@agent-skills@committed-intake-analysis`
- `design@agent-skills@intake-outcome-authority`
- `design@knowledge-architect@workflow-findings-stay-here`
- `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`

### This repository's intake tallies the caught slips of received workflow files by instruction, and opens an issue on the delivery of one that recurs `##received-caught-slips-tallied`

`skill@klarch-retrospective-intake@received-analysis` gives the answer on caught slips of a received
workflow file one section, with one `Default` and one `Outcome` line and no analysis per line. Each
line, verified against its file, becomes a row of `issue@agent-skills@caught-slips-are-tallied-by-instruction`,
with the file's stem and the version its file names, or an instance of an issue that already records
that instruction's delivery or collects instances of the act it governs. An instruction whose rows
come from two received workflow files or more, none older than the last change of where it is
delivered, recurs, and the intake opens an issue of kind `design` on its delivery and moves its rows
there. The lines of this repository's own project file that name its own instructions take the
installed intake's rule, with the same issue as their tally.

The slip rule, `design@agent-skills@caught-slip-is-no-finding`, keeps a caught slip's one evidence,
its recurrence at one instruction, only if something counts the lines per instruction; how an
intake counts them, over files, with a row older than its instruction's last change of delivery set
aside and an issue opened on a recurrence, and why the count brings back no firing on a slip, is
`design@agent-skills@caught-slips-named-by-instruction`. This intake already keeps such a series,
the review-cost counts, so the tally is a second series kept the same way, in one issue of
agent-skills. A row of a received workflow file carries the version of knowledge-architect its file
names, since a workflow file names no main commit, per
`design@agent-skills@version-line-names-the-main-commit`. An issue that already records the
instruction's delivery, or collects instances of its act, is the one home of that evidence, so a
row goes there.


**Relies on:**

- `design@agent-skills@caught-slip-is-no-finding`
- `design@agent-skills@version-line-names-the-main-commit`
- `design@agent-skills@caught-slips-named-by-instruction`
