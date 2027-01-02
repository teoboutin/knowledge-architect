# What happened when work was delegated

Incidents and counts from sessions of this project, thaum and Ventus between
October and December 2026, under earlier instructions. They come from
retrospective reports, transcripts and issues since closed. They show what
can go wrong. None gives a rate. For what the harnesses do, see
`grounding-area@harnesses@native-agents`.

## A report can pass every check over a list nobody finished `subject:unread-work-lists`

### Two of 25 searchers on 5 December 2026

Each searcher had to grade every entry of a list, 102 and 123 KB long for
these two. They opened it with a shell command. The harness returned a 2 KB
preview and the path of the whole output, which neither opened. They saw
about 40% and 30% of their lists and graded every entry.

The check compared each quotation with its entry and passed both reports.
A search can find a quotation without anyone reading the entry. Neither
searcher was near its context limit, and others read lists of that size
whole. Only comparing the transcript with the file showed the gap.

### The same reading later cost a reviewer part of its role

Three of five reviewers of a plan on 22 December 2026 opened their role with
the shell, although told to use the file reader. One lost about 15,000
characters from the middle before reading it properly.

## Requirements hide among minor verdicts `subject:requirements-overlooked-in-long-search-reports`

### What 144 light verdicts were asking for

An agent compared 144 verdicts of the kind “respect this” with the finished
work. Seventeen asked for something nobody had done, 94 were answered and 33
asked for nothing. In another search a session read about 230 such lines in
full and still left two requirements unanswered. Summaries dropped them, and
one assurance given for a whole list hid the rest.

Tracking each requirement separately went wrong the other way. A change to
one condition opened 32 items, and two of them changed the work. See
`git show 5f883f650^:crates/orchestration/docs/design.md`.

## A search cannot know what the work becomes `subject:searches-overtaken-by-the-work`

### Twenty-five reports from 7 November to 7 December 2026

A review found a constraint that an earlier search had set aside or never
weighed. In nearly all, part of the work had been added or changed since.

| How the work changed | Example |
| --- | --- |
| The owner chose another shape than the one searched | A search judged the session's default for a new crate. The owner picked the alternative, and a constraint on the order of irreversible steps no longer fitted. |
| A settled question moved without becoming a new one | A command moved to the maintenance tool and exported a function for one caller. An existing design argued against exactly that. |
| A review or an audit added a step | A check added to a slice made a design subject false. |
| Text was written at the end | Design arguments and leads contradicted entries nobody had reopened. |

A second search cost one command at the time. Nobody ran it, because no new
subject had been opened. The cases are listed in
`git show 3073f9161:crates/orchestration/docs/open-issues/a-record-search-misses-what-is-added-after-it.md`.

### Following citations misses what survives in prose

When this project replaced its ledger of work in December 2026, broken
citations led to most of the affected text. An argument that still prescribed
how to create the removed ledger had no citation to break. Integration
review found it. In one comparison, 28 of 37 open issues citing changed
paths lay outside the lists prepared for the searchers. None changed a
decision.

## Rounds of reviewers can stall `subject:stalled-reviews`

### One review by seven readers on 17 December 2026, and trials around it

- **An order nobody needed.** Readers ran one after another. One asked for
  evidence three times and blocked the two behind it, which never ran. Only
  the transcript reading depended on the others.
- **Evidence discovered one request at a time.** One reader needed the
  history and another the logs of earlier runs. Each asked only after its
  previous request had been met.
- **A second attempt repeats its findings.** Eleven findings became eighteen,
  at least nine of them restatements. Asking for what is new or changed, and
  which finding it replaces, worked.
- **“I did not run it” reported as a gap.** In a documentation review two
  readers listed untested runtime behaviour, which the change never claimed.
- **Readers left the assigned material.** One listed the parent directory.
  Instructions do not isolate.

## Reports get lost on their way to the reader `subject:agent-reports-can-get-lost-on-the-way`

### Before agents wrote their own files

| Who kept the report | What happened |
| --- | --- |
| The main session, told to save it whole | It saved condensed copies or none in 7 of 12 sessions. |
| A script reading the harness's files | It failed in two of five sessions, giving empty reports or the wrong text. |
| The agent, which also replied with the whole text | Twenty-three reports, about 316 KB, passed through one session on 25 November 2026. |
| Nobody, beyond the conversation | One report was lost when its container restarted. |

Parallel searchers who shared a scratch directory in October 2026 overwrote
one another's files, and one repeated its work. Every role now writes a
`report.md`, so two agents given one directory would replace each other's
report without any error.

### What the assignment says decides whether a file is written

On 30 December 2026 an investigator searched the briefs and tool calls of the agents with our roles in three projects since 28 December. Every role asks for a `report.md`, and
Claude Code tells agents to write no report files.

| The assignment | Wrote the file | Did not |
| --- | --- | --- |
| Named the report file | 71 | 0 |
| Gave only a scratch directory of the pool | 9 | 0 |
| Gave neither | 19 | 34 |

Of the last 34, 29 are of one project. It is a match of texts and no trial. The reports that were looked at arrived whole in the reply, so what it cost was room in the context of the main session.

## Assignments written by hand go wrong in known ways `subject:assignment-mistakes`

### Slips reported in November and December 2026

- **Paths.** A substitution of `TARGET` also matched inside `CARGO_TARGET_DIR`
  and corrupted seven assignments. Every reviewer noticed.
- **Permissions.** An assignment allowed a command that the role forbids. The
  agent followed its role.
- **Assertions about the project.** Assignments stated what the tree
  contains, which the reviewer was there to find out.
- **Evidence withheld.** A reader was judged on evidence nobody had told it
  existed.
- **The caller's view returned as a finding.** A report that seems to confirm
  what the caller thinks may repeat an assumption of its assignment. Read the
  two side by side.

One idea was never tried. Whoever verifies a report could annotate it with
the original assignment in hand.

A program that assembled assignments avoided the first and introduced
another. It took a portion of the record from a working tree with
uncommitted edits while the reader's checkout was at a commit.
