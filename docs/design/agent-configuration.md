# knowledge-architect design: This repository's agent configuration

## 6. This repository's agent configuration

### Every finding on the workflow that this repository's own use of it produces stays in this repository, never on GitHub `##workflow-findings-stay-here`

Here the upstream is this repository. The owner directs four cases to the same local
procedure. Handle both retrospective files here, repair an audit finding on common guidance
at its source under `design@methodology@instruction-admission`, route incidental tool and
guidance defects as local findings and omit a retrospective finding already fixed or recorded
here. Sending an upstream file back to ourselves duplicates evidence and splitting the backlog
across GitHub and our registers violates `design@knowledge-architect@the-record-lives-in-the-repository`
and `goal@discover-and-use-project-knowledge`. The project guidance gives the working procedure.

**Relies on:**

- `design@knowledge-architect@the-record-lives-in-the-repository`
- `design@methodology@instruction-admission`

### Each finding of a workflow file this repository receives, and of its own retrospective project file, gets one of three outcomes, in a committed analysis that leaves when its last outcome is carried out `##committed-findings-analysis`

A workflow file that this repository receives, written by a retrospective or by a project audit's
agentic-workflow axis, from its own sessions or from a project that uses the workflow, and the
project file of this repository's own retrospective, are each analysed finding by finding under
intake guidance, with what `path@agent-config@intake.md`
adds, in a file of `path@knowledge-architect@docs/retrospective-reports/` named by the received
file's stem, the home and the life intake guidance gives every
project's analysis of its own file. Each finding gets one of three outcomes: handled now, opened as
an issue, or no change with the reason. The session decides and reports the outcome the argument
from the goals and the record settles, and the owner rules on an outcome only where
`goal@owner-direction-and-authority` reserves the question for the owner, as the shared intake
does in every project. The shared intake's fourth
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

- `design@knowledge-architect@workflow-findings-stay-here`
- `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`

### This repository's intake tallies the caught slips of received workflow files by instruction, and opens an issue on the delivery of one that recurs `##received-caught-slips-tallied`

`path@agent-config@intake.md` gives the answer on caught slips of a received
workflow file one section, with one `Default` and one `Outcome` line and no analysis per line. Each
line, verified against its file, becomes a row of `issue@methodology@caught-slips-are-tallied-by-instruction`,
with the file's stem and the version its file names, or an instance of an issue that already records
that instruction's delivery or collects instances of the act it governs. An instruction whose rows
come from two received workflow files or more, none older than the last change of where it is
delivered, recurs, and the intake opens an issue of kind `design` on its delivery and moves its rows
there. The lines of this repository's own project file that name its own instructions take the
shared intake's rule, with the same issue as their tally.

A caught slip alone warrants no finding. Counting by instruction and excluding rows
older than a change in delivery preserves evidence of recurrence without treating a
single corrected act as a defect. This intake already keeps such a series,
the review-cost counts, so the tally is a second series kept the same way, in one issue of
methodology. A row of a received workflow file carries the version of knowledge-architect its file
names, since a workflow file names no main commit, per
the retrospective report format. An issue that already records the
instruction's delivery, or collects instances of its act, is the one home of that evidence, so a
row goes there.

### Support Claude Code and Codex through the same project operations `##supported-clients`

The supported main sessions are Claude Code and Codex. Maintain each alone
and together under `goal@supported-agent-harnesses`. Only the owner initiates
work to support another harness. A client that can run the CLI can try the
operations without creating a support commitment.

A main session must receive project instructions, run the pinned command,
read project files, obtain independent workers and bring judgements back
to the owner. The shared entry and operations supply discovery, guidance,
execution and recovery. Independently installed native skills, nested agent
dispatch, remote control and host-specific orchestration are unnecessary.
Keep CLI and MCP as equal routes. A shell alone reaches all operations,
and direct calls let a session continue when an MCP client cannot start
a server or obtain permission. MCP avoids shell pipelines and can convey
typed arguments. Neither route prevents truncation.

Keep the ordinary interactive client. Requiring a replacement host would
couple use of the project's knowledge to another UI, sign-in path and
remote access story. Use the provider's own local session and credentials.
Distinguish support for an interactive main client, transcript access
and worker execution. A supported main session can use another backend
for independent workers. Main support alone promises neither native
worker continuation nor reliable journal association. Verify these
capabilities separately before offering them. Never infer authority to use a provider or to spend
quota from the presence of its transcript. Follow
`design@harnesses@worker-selection` and `design@harnesses@adapter-boundary`.

**Relies on:**

- `design@harnesses@worker-selection`
- `design@harnesses@adapter-boundary`
