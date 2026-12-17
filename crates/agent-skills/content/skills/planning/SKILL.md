---
name: knowledge-architect-planning
description: MUST use when the shapes of a design discussion that expects its full path settle, before its record search, to write the draft the search reads, and when a design discussion has converged and its work needs a spec or a milestone, in the same session as the convergence; when a converged design is written into an existing plan document; and before editing the roadmap. Covers the draft the design grounding's search reads, the plan document vocabulary (spec, milestone, plans directory, roadmap), choosing between a spec and a milestone, the roadmap, the directory layout, what each file of a plan document's directory holds and the fixed sections, plan items and their citations, assembly from the discussion's transcript with the partition of its decisions, and the committed transcript with its removal step, cutting the work into steps and slices, the splits and the heads the work needs, the admission of acceptance criteria, and the reviews of a plan document. Not for carrying a plan document out — a slice's or a spec's work, its design audit, the harvest and the leaving — which `skill@knowledge-architect-plan-execution` covers.
---

# Planning

%% This skill is one activity.
Scope: turning the converged design of a discussion into a plan document that a later session
implements. It begins in the session of a discussion on its full path, once its shapes settle, with
the draft its record search reads, and it re-enters where a converged design is written into an
existing plan document, such as at a slice's design audit.

**Not covered here**, each named where it lives:

- **The design discussion** that produces the converged design:
  `skill@knowledge-architect-design`. On its full path, it ends at convergence and the premortem,
  its causes and the acceptance criteria it proposes named, and hands off to this skill, which
  admits the criteria; its
  bounded path writes no plan document.
- **Carrying a plan document out**: a slice's or a spec's work, from its grounding and its design
  audit to its harvest, and the move or the deletion that ends the document's life:
  `skill@knowledge-architect-plan-execution`.
- **Writing the code** of a step, its claims and its tests: `skill@knowledge-architect-development`
  for the project's Rust code, and the project's own development procedure for any other code.
- **Dispatching the reviewers**: `skill@knowledge-architect-review`.

## Terms {{slug:planning-terms}}

{{fragment:plan-terms.md}}

## When this skill starts {{slug:when-planning-starts}}

%% The draft: `design@agent-skills@design-hands-off-to-planning`; it is no ledger, per
%% `rejected@agent-skills@ledger-written-during-discussion`.
**On the full path of a design discussion, once its shapes settle and before its record search.**
Write the draft the search reads, as loop step 1 of `skill@knowledge-architect-design@discussion-loop`
asks, in your scratch space, with the sections of a spec that carry the design: what the work is,
what is already decided, the threads as they stand, the decided design as proposed, and the losing
alternatives. It is held to fewer constraints than a plan document, since the checker reads no
scratch file. The search's findings revise it, and a later thread extends it, as that loop step
says. It is never read as the discussion's state, and never the source of the plan document.

**The plan document: in the session where the discussion converged, before that session ends.** The discussion's
ledger, every thread with its state and its argument, lives in that conversation and in the
harness's transcript of it, which the assembly of `skill@knowledge-architect-planning@spec-contents` reads. A plan document written from memory in a
later session is written from a summary, and a summary loses exactly the losing arguments and the
conditions of each closure.

## A spec or a milestone {{slug:spec-or-milestone}}

| the work | its plan document |
| --- | --- |
| one branch, one PR | a spec |
| several PRs, with design sessions between them | a milestone |

Propose which one, with the reason, and let the owner rule. A spec whose work turns out to need
several PRs becomes a milestone: at that moment the spec is split into the milestone document and
one spec per slice, by the rule of `skill@knowledge-architect-planning@spec-contents`, on a branch
of its own once the spec has merged, as `skill@knowledge-architect-planning@plan-reviews` says.

**Work that is known but not designed is not a plan document.** It is a `todo` issue, or a
`deferred` one if an event gates it (the default kinds; a project that declares its own kinds uses
the nearest), in the owning anchor's issue register, with its leads in the
entry. The plan document that schedules it closes that issue in the commit that adds the plan
document, so the work is listed in one place at a time. `{{command}} issues --kind todo` lists
what is known and undesigned. There is no record of landed work: history lists what landed.

**The roadmap orders known work, and holds nothing else.** docs/roadmap.md at the project's root
is optional. Each row cites an issue entry, `issue@<anchor>@<id>`, or a whole plan document,
`spec@plans@<id>` or `milestone@plans@<id>`, in the order the owner wants the work done. An
unordered section may follow. **The order is the owner's**: a row is added or moved on the owner's
word. Three edits need no word, because the row keeps pointing at the same work, or that work is
done:

- the commit that adds a plan document closes the issue it schedules, and rewrites that issue's row
  to cite the plan document;
- the commit that deletes a plan document removes its row: the work landed;
- the commit that closes an issue with no plan document scheduling it removes its row: the work is
  done.

A row whose entry left without its edit above dangles, and `{{command}} check` reports it, so the order
cannot go stale unnoticed. An illustration of the shape:

```markdown
# Roadmap

## In order

1. `milestone@plans@<id>`
2. `issue@<anchor>@<id>`

## Unordered

- `issue@<anchor>@<id>`
```

## Layout {{slug:plans-layout}}

```
docs/plans/
├─ README.md               what the directory holds
├─ specs/
│  ├─ README.md
│  ├─ index.md             generated
│  └─ <id>/                a spec
│     ├─ README.md         the document the searches read
│     ├─ deliberation.md   its Threads and Arguments
│     ├─ search/           the generated lines of its searches
│     └─ transcripts/      the trimmed transcripts of its design discussions
└─ milestones/
   ├─ README.md
   ├─ index.md             generated
   └─ <id>/                a milestone
      ├─ README.md         the milestone document
      ├─ index.md          generated: its slices, live and harvested
      ├─ deliberation.md
      ├─ search/
      ├─ transcripts/
      ├─ <slice>/          the spec of one live slice, laid out as a spec
      └─ harvested/
         └─ <slice>/       the spec of a landed slice, frozen
```

%% The layout and the anchors: `design@agent-skills@milestone-is-a-directory`; the files beside a
%% README: `design@agent-skills@discussion-record-apart`; the frozen files under `harvested/`:
%% `design@model@a-harvested-slice-is-frozen`; guarded by the review alone:
%% `design@check@a-frozen-file-is-guarded-by-the-review`.
%% A README holds the document because the checker resolves a relative link only there.
**What each file of a plan document's directory holds**, a slice's directory included:

| file | holds | owed |
| --- | --- | --- |
| `README.md` | the document the searches read: every section of `skill@knowledge-architect-planning@spec-contents` but Threads and Arguments | always |
| `deliberation.md` | the sections Threads and Arguments, whose items record the argument of the discussion | where the document has a thread or an argument |
| `search/discussion-<n>.txt` | the generated lines of the record search of its n-th design discussion, as `skill@knowledge-architect-planning@spec-contents` says | where that search ran for this document |
| `search/design-audit-<n>.txt` | the fit lines of its n-th design audit, as `skill@knowledge-architect-plan-execution@working-a-slice` says | where that audit ran |
| `transcripts/<n>.txt` | the trimmed transcript of its n-th design discussion, as `skill@knowledge-architect-planning@spec-contents` says | where that discussion reached a convergence checkpoint on the full path for this document and the harness kept its transcript |

`<n>` is a number counted from 1, with no leading zero: a discussion's search file and its
transcript take the same number, and the design audits are numbered apart.

- The checker refuses any other file or directory in a plan document's directory; a milestone's
  directory admits besides its generated `index.md`, its slice directories and `harvested/`. A
  spec written as one file, `docs/plans/specs/<id>.md`, is a finding whose repair names the
  directory.
- The checker reads `README.md` and `deliberation.md`. It never parses a `.txt` file, so a
  reference, a slug or a commit SHA in `transcripts/` or in `search/` is no citation and raises no
  finding.
{{fragment:plan-layout-rules.md}}
- **The plans directory holds plan documents and nothing else**, except its `README.md` files and
  generated indexes, which keep its homes in the tree while no plan document is open. A document with
  another lifetime, such as a record of how far a subject is implemented or a survey that outlives
  its work, has its own home. If none fits, ask the owner before writing it anywhere.
- **A plan document defines items, and no design entry** (`skill@knowledge-architect-planning@spec-contents`). A plan's name is the anchor of its
  items, so it is not the name of a Component, of a location or of a reserved anchor, `plans`,
  `elsewhere` or `*`, and one name is not used under both homes.

## What a spec holds {{slug:spec-contents}}

**Written for a session that did not witness the discussion.** That is the standard every section
is held to, and the reviews of `skill@knowledge-architect-planning@plan-reviews` check it.

**The sections of a spec of specs/ and of a milestone document are fixed: level-two headings with
these titles, in this order**, Threads and Arguments in `deliberation.md`, every other in
`README.md`. A slice's `README.md` owes the five sections of its entry instead, and carries of the
sections below only those its slice fills, "What is already decided" where the slice has entries
to seed its audit's search; its threads and arguments are in its own `deliberation.md`.
`{{command}} check` reports a section a document owes as missing or out of order. A section a document owes and has nothing to hold says
so in one line rather than being omitted, so a reader can tell an empty section from a missing one.

| section | holds |
| --- | --- |
| Status and audience | what the document is for; when it leaves, citing `skill@knowledge-architect-plan-execution@plan-document-leaves` rather than restating it; that where it and a design home disagree on a point its section "What is already decided" does not list as reversed or rewritten, the design home wins; that every name it uses is defined in it or exists in the code; that where the owner's word is awaited, `skill@knowledge-architect-plan-execution@working-a-slice` says what waits; and the message where the discussion begins in each session it spans, as the assembly below says |
| How the work is done | in a milestone document: a pointer to `skill@knowledge-architect-plan-execution@working-a-slice`, with an instruction to read it whole before each slice, and any addition the milestone's work needs. In a spec: one line naming `skill@knowledge-architect-plan-execution` |
| Names | every project shorthand the document uses, expanded to the file, function or command it names |
| What the work is | what exists today at each site the work touches; what is outside the work and why, each exclusion naming the work or the decision that owns it |
| What is already decided | the recorded decisions the design rests on and does not argue again, as references; and each recorded decision the work reverses or rewrites, with every text the reversal will repair, as the repair bullet of `skill@knowledge-architect-decision-recording@reversal-check` finds them, those `{{command}} show` lists as referencing it and those a grep of its wording returns (a tripwire, an issue, a restatement in a `CLAUDE.md` or a skill, a README, a comment), and the step, slice or harvest that judges or updates each; the heads its work or its harvest will touch without reversing or rewriting them, as `skill@knowledge-architect-planning@cutting-steps-and-slices` lists them; and a link to each discussion's `search/discussion-<n>.txt` |
| Criteria | one item per criterion, ``### <criterion> `##<id>` ``: its kind, its source and its satisfaction |
| Threads | in `deliberation.md`: one item per thread, ``### <resolution> `##<id>` ``: who proposed it and in which message, its final state, the arguments that moved it, the section that carries its shape, and the owner's ruling that closed it, attributed, with its message, or, for a thread closed `argued`, the argument that closed it; and each default labelled `D<n>` the owner ruled on it, with its label and the ruling |
| Arguments | in `deliberation.md`: one item per argument of the discussion, ``### <argument> `##arg-<n>` ``: its message, who gave it, the threads it bears on, and its key words, the session's verbatim and the owner's attributed |
| New names, in one place | every new name the design uses (a type, a function, a field, an event, a bound, a counter) in one fenced block with the file it goes in; a name that exists in the code is listed as existing |
%% The line per decision: `design@agent-skills@decision-recorded-in-one-line`.
| Decided design | one subsection per thread closed `approved` or `argued`: the shape and every condition its closure set, the argument, and each decision it carries in one line: its statements, its nearest rival and the fact that defeated it |
| Mapping tables | one table per total function the code will need, over its whole domain: which existing thing becomes which new thing. Empty when the work needs none |
| Losing alternatives | every ruled-out thread, every thread withdrawn with its defeating reason, and every superseded thread under the thread that absorbed it, each with the thread it lost to and the fact that decided it |
| Readings | where the work reads an external specification the project implements: each reading it makes, and where it is recorded. Empty for work that reads none |
| Premortem | each cause, the thread it stresses, and its verdict: survives into a named claim, criterion or guard; converted into a named clause of the design; named as a cause for the harvest to judge as a tripwire; becomes an acceptance criterion; becomes a claim of the step that builds it; or fired and the thread reopened |
| Acceptance criteria | one item per criterion, ``### <criterion> `##<id>` ``, as `skill@knowledge-architect-planning@acceptance-criteria` says |
| Implementation sequence | in a spec, its steps; in a milestone document, its slices, each linked to its spec, whose own steps it holds (`skill@knowledge-architect-planning@cutting-steps-and-slices`). Concise: what each builds and what it fails alone on, and, in a spec, each step's Claims, as a slice's entry states them |
| Order rationale | one sentence per pair of adjacent steps or slices |
| Defaults awaiting the owner | each default a reviewer's finding or the author's judgement produced that `primer@question-authority` gives the owner, labelled `D<n>`, with the thread it bears on, until the owner rules: a ruled default moves into the item of that thread, as the Threads row says |
| Harvest | what lands where and when: each row names what it harvests, each thread among it, the durable home each of its decisions lands in, and the mapping of the thread to its entries that `skill@knowledge-architect-decision-recording@head-writing` asks for. In a spec, its rows; in a milestone, each slice's row in that slice's spec, and the row of the milestone document itself in it |
| Later consequences | what each later piece of work adds or replaces, so a later reader knows what was deliberately left |

%% The split, a slice's own rows in its spec, and the Names exception:
%% `design@agent-skills@milestone-split-by-lifetime`.
**A milestone's design is split across its documents from the start, by lifetime.** The milestone
document and one spec per slice are written together, in the session that converged. A milestone
document that held every slice's design would be read whole at every slice's grounding, and grows
with every slice the milestone has.

- **A slice's spec is frozen when its slice lands, so it holds what only that slice builds**: the slice's
  entry (`skill@knowledge-architect-planning@cutting-steps-and-slices`) and its steps, then, in the sections above, the items of its own threads and the arguments only
  they use, in its `deliberation.md`, its decided design, its mapping tables, its losing alternatives, the acceptance
  criteria it judges and its harvest row. It also holds what concerns that slice alone: each row of
  "What is already decided" whose repair or update the slice carries, each default its audit or its
  review raises on its own threads, and what exists today at the sites only it touches. These
  sections are not ordered against the entry's.
- **The milestone document holds what crosses slices or outlives one**: the status, how the work is
  done, the names, what the work is, the criteria, every item that more than one slice's
  document cites, in the milestone's `deliberation.md` for a thread or an argument, the premortem, the implementation sequence with each slice linked to its spec,
  the order rationale, the defaults awaiting the owner, the harvest row of the document itself and
  the later consequences. A section whose content lives in the slice specs says so in one line.
- **An item cited from the milestone document, or from more than one slice's spec, lives in the
  milestone document.** A slice's spec that held it is frozen once harvested, so the item could no
  longer be amended in place when a later slice's landing changes it. A citation from the
  milestone's Names or New names, in one place, counts for none: a name follows its design into the
  slice's spec.
- A design session held at a slice's audit writes its design into that slice's spec, and what it
  decides for later slices into theirs.

%% The clause and its reason: `design@agent-skills@discussion-record-apart`.
**Every condition of a decided thread is in the decided design of a document the search reads**,
the `README.md` of the spec, of the milestone or of the slice; `deliberation.md` holds only the
argument. A slice's design audit searches the record with the two `README.md` files as its work
(`skill@knowledge-architect-plan-execution@working-a-slice`), so a condition written only in
`deliberation.md` is one that no search checks the record against.

**Content rules.**

- **No untested code snippet is presented as authority.** An implementer forces an authoritative
  snippet into the code at any cost and copies its comments verbatim. A snippet of code in a plan
  document is labelled as an illustration of a shape. An interface the work decides, such as a
  command line, its flags or an output format, is no snippet: it is stated as text in the decided
  design. A detailed step-by-step implementation plan, if one is
  ever written for a less capable implementer, covers a bounded amount of work and opens by saying
  that its content rests on assumptions and may be wrong.
- **A statement about existing code is a claim, not a hypothesis.** It is checked against the tree
  before it is written, as `primer@verify-before-relying` asks, in its subsection "Verify a claim
  before writing it". Only the unbuilt half of a plan document is a
  bet.
- **A correction is applied in place**, with no correction log and no issue: the document leaves
  when its work lands, so a log would be history in a file that keeps none. The commit says what
  was corrected.
- **A plan document holds no history**: no account of its review rounds, its audits or the reviews
  of its work, whose commit messages hold them, and no copy of an issue already closed, which it
  cites by the subject of the commit that closed it, keeping only a fact its work needs. Each slice's audit gives the search
  the milestone's `README.md` as its work, so every agent of every audit reads such text again.

**Items.** A thread, an argument, a criterion and an acceptance criterion are items: a
level-three heading under the section of its kind, the statement first and the slug last,
``### <statement> `##<id>` ``. The section gives the kind: Threads `thread`, Arguments `argument`,
Criteria `criterion`, Acceptance criteria `acceptance`. Every level-three heading of those four
sections is an item, and a slug anywhere else in a plan document defines nothing.

%% Arguments are never harvested as entries, so a content slug would cost a name for each of dozens
%% of statements, for nothing; the numbers are assigned at assembly, and the discussion mints none.
%% A milestone's documents and its slices', harvested ones included, share one namespace, per
%% `design@model@plan-items-by-section`.
- An id is in the grammar `[a-z0-9]+(-[a-z0-9]+)+`. A thread keeps the slug the discussion minted.
  An argument is numbered `arg-1`, `arg-2`, …, in order of appearance and never reused, in one sequence
  across the documents of a milestone's directory, its harvested slices included, which share one
  namespace.
- An item is cited `<kind>@<anchor>@<id>`, where the anchor is a spec's id, or the milestone's name for
  an item of the milestone document or of any of its slice specs, live or harvested, and only from inside its own plan document, a milestone's documents counting as one: the spec's directory, or the milestone's directory. From anywhere
  else, a commit message and a design head included, the plan document is cited whole, a harvested
  slice's milestone in its place, and an item or a slice is named beside it as #<id>, a name, per
  `primer@where-knowledge-goes`.

**A path the plan document's work will create** is cited `planned@<anchor>@<path>`, under the rules of a
`path` reference: the anchor that will hold it, a trailing `/` for a directory. The form is legal
in the plans directory only. `{{command}} check` reports it once the target exists, and the commit
that creates the file converts it to `path@<anchor>@<path>` in the same change.

%% Argument boundaries are a judgement made once, at assembly, and the transcript reviewer judges
%% none: a boundary drawn differently loses no argument. The rival, arguments marked in each round
%% of the discussion, makes the extraction exact at a cost paid every round.
**Assembly from the transcript.** The plan documents of one discussion record the whole of it:
each thread in the document that carries it, with its proposer, its final state, the arguments on
each side, every argument it uses included, the owner's rulings with their message, and its
relations. An argument that threads in two plan documents use, a milestone's documents counting as
one, is in both, since an item is cited only from inside its own plan. An answer of the owner on a
reading or a fact is recorded with its source, as `primer@labelled-items` says. It is assembled from the transcript, not from memory. Dispatch a
subagent that extracts every session the discussion spans, a resumed session included, as
`agent@knowledge-architect-transcript-reviewer@extract-transcripts` says, read whole, and from the
extraction takes the delta tables, the owner's messages and the arguments; the design
skill's per-round delta is the draft it reads. The transcript reviewer then checks the document
against the same lines. Where one argument ends and the next begins is decided at
assembly, and the transcript reviewer of `skill@knowledge-architect-planning@plan-reviews` checks that no argument was lost. The status section quotes, for
each session the discussion spans, the message where the discussion begins in it, so that a
reviewer reads the same sessions: each is found by that message, never by a session identifier,
as `skill@knowledge-architect-review` says, and the document names no file of the transcript
directory, whose path holds the session identifier and the machine's home directory. An item cites
a message of the owner, or the reply to it, by the committed transcript and the line number that
`{{command}} transcript show` prints before the message, as "transcript 1, L7", with the session's
position in the file where the file holds more than one session, as "transcript 1, session 2, L40":
the number is the message's line in the harness's session file, so another extraction of the same
session prints it again. A message no committed transcript holds, such as a ruling given after the
last checkpoint, is cited by the subject of the commit that records it. No table of the rounds is
written: the transcript holds every message whole. Where the harness keeps no
transcript, assemble from the conversation, and say so, and why, in the commit that adds the
document.

%% Where the decisions are partitioned, and its rival:
%% `design@agent-skills@decisions-partitioned-where-the-deliberation-is-recorded`.
**The decisions each thread gave are partitioned at the assembly**, by the step below, with the
rivals the discussion argued, read in the extraction: each decision takes its line in the decided
design, as its row says, and its home and the thread's mapping to its entries in the harvest row.

{{fragment:decision-partition.md}}

%% The entry verdicts the partition gives are judged by the entry tests, hosted here:
%% `design@agent-skills@one-home-for-head-rules`.
{{fragment:function-and-contract.md}}

{{fragment:head-entry-tests.md}}

{{fragment:new-member-routing.md}}

%% The verbatim words in a committed transcript: `design@agent-skills@committed-transcript` and
%% `design@agent-skills@attribution-replaces-quotation`; attributions in the items:
%% `design@agent-skills@only-underivable-premise-attributed`;
%% the generated lines alone committed: `design@agent-skills@plan-commits-the-generated-lines`;
%% rulings cited by their message: `design@agent-skills@plan-records-the-exchange`.
- **The owner's words are attributed in the items**, as `skill@knowledge-architect-planning@owner-attribution` says, each citing its
  message.
%% A discussion's search takes its transcript's number so that one number finds both; the rival,
%% numbering the searches on their own, breaks that, and so would a second search of one discussion
%% taking a number of its own. The numbered names: `design@model@plan-document-directory`.
%% Verdict outcomes as arguments: `design@agent-skills@search-record-kept-per-occasion` and
%% `design@agent-skills@verdicts-reach-the-conformance-review`.
- **The discussion's record search** leaves, of what `{{command}} worklist` writes, only
  `generated-lines.md`, copied after `{{command}} worklist --verify` passes, as
  `search/discussion-<n>.txt` beside the `README.md` of the document whose draft the search read,
  `<n>` the number the discussion's transcript takes, or, where it commits none, the next number
  that no transcript and no discussion's search file of that document takes. A second search
  inside the same discussion, for a thread opened after the first, appends its
  `generated-lines.md` to that file, after a line naming that search. Its verdict files,
  `shown.md`, its agent directories, `agents.txt` and `work.txt` stay in the scratch space: their
  quotations go stale as the record changes. The outcome of each verdict other than `unrelated`,
  which the design skill states in the round after the search, is an argument like any other of
  that round: the answer the discussion gives, that the design respects it, or that it stays open,
  where the design-conformance review reads it beside the generated lines. The condition a verdict
  set is in the decided design, as every condition of a decided thread is.
%% The file and where it is filed: `design@agent-skills@committed-transcript`; which discussions get
%% one: `design@agent-skills@transcript-of-a-design-discussion-alone`; its end by `--to`:
%% `design@agent-skills@transcript-ends-at-the-last-checkpoint`; an agent's report enters through
%% the session's message that relays it, which `show` never cuts, so no `--full`: the nearest rival,
%% `--full`, prints every injected text whole, each skill a session loads among them, into a file
%% kept for the owner's words; the end options:
%% `design@transcript@show-bounds-by-the-owner-s-typed-text`.
- **The transcript of each design discussion that reaches a convergence checkpoint on the full
  path** is committed as `transcripts/<n>.txt` beside the `README.md` of the document it produced
  or rewrites, `<n>` the next number of that `transcripts/`: a discussion that rewrites one slice
  is filed under that slice, and one that rewrites several slices or the milestone's `README.md`
  under the milestone. The file holds, for each session the discussion spans in order, the output
  of `{{command}} transcript show <session> --from "<opening words>" --redact`, without `--tools`
  and without `--full`, from the message where the discussion begins to the owner's word on the
  last checkpoint table the discussion showed before the commit that adds or rewrites the plan
  document: the one `skill@knowledge-architect-design@threads-and-states` shows before the
  hand-off to planning, or, where a plan review reopens a thread before the branch merges, the
  checkpoint that follows the reopening, the same discussion's file then extracted again. The last
  session's command ends at that message of the owner, as
  `{{command}} transcript show <session> --from "<opening words>" --to "<words of the owner's word on the checkpoint>" --redact`:
  `--to` ends after the first line the owner typed, after the first line printed, that holds the
  words, so choose words that occur only in that message, or give `--to-line <n>`, `<n>` the line
  number `{{command}} transcript search` prints for it. A report of an agent that an item uses
  reaches the discussion through the session's message that relays it, which `show` prints whole.
  Confirm each session by its opening words and use the exact listed
  handle, including any harness prefix. Check that the redacted excerpt
  contains the checkpoint before relying on it. Keep tool evidence out
  of the committed discussion.
  The file goes in that commit. The discussion that produced the document is one; a later one that
  reaches a checkpoint, such as a design session opened at a slice's or a spec's design audit or a
  rediscussion of a milestone before a slice's turn, is another. A discussion the harness kept no
  transcript of, an implementation, a design audit that reopens nothing, and a material finding
  settled on one word of the owner commit none. A ruling given after the last checkpoint is in no
  transcript, so its attribution in the items is its whole record.
%% The removal step: `design@agent-skills@transcript-removal-step`; no word of the owner before the
%% push: `design@agent-skills@transcript-pushed-with-the-branch`. What `--redact` replaces, and that it
%% replaces no token: `design@transcript@show-redacts-private-data` and
%% `design@transcript@secrets-left-to-the-reading`; the order of its last three rows:
%% `design@transcript@email-then-terms-then-hostname`; its counts line:
%% `design@transcript@redaction-counted-last`; its user-level file:
%% `design@transcript@user-level-redaction-file`.
- **Before that commit, read the transcript whole and remove** every credential and token, the
  pasted material the owner marks, and any private data `--redact` left. `--redact` replaces the
  project's roots with `<project>`; where the owner's user-level file, `redact.toml`, sets
  `paths-outside-project = true`, every other path outside the project with
  `<outside the project>`; the home directory with `~`; another user's home with `<home>`; the
  user name in a path with `<user>`; every e-mail address with `<email>`; each term of
  `redact.toml` with `<redacted>`; and the hostname with `<host>`. Its last line, which the file
  keeps, counts them; it replaces no token, no credential and nothing else.

## Attributing the owner {{slug:owner-attribution}}

%% A plan document's items attribute the owner's words, so planning hosts the attribution rules:
%% `design@agent-skills@one-home-for-head-rules`.
{{fragment:attribution.md}}

## Cutting the steps and the slices {{slug:cutting-steps-and-slices}}

The tests below hold for the steps of a spec and of a slice, and for the slices of a milestone,
unless one names the slice alone.

**Each step must be able to fail without another step's new machinery entangled in the
failure.** Every other test here serves that one.

- **The first step lands the mechanism empty and measures it.** No content that uses it, no
  observable change against the instruments the Component already has, and its cost measured against a recorded baseline where the Component has one. Every later failure is
  then a failure of the content and not of the mechanism.
- **Order by dependency.** A step that needs a mechanism comes after the step that proves it.
- **A step touches at most one subsystem it did not build.** Two subsystems in one step are two
  failure surfaces with one name.
- **The last step consumes**: the measurements, the report, the harvest.
- **A step whose trees cannot pass the tip's checker alone** lands in the commit of the step that
  makes them pass, per `primer@branch-commits`. The tests above still decide where the steps are
  cut; only their commits are joined.
- **One branch and one merge per slice**, each merged before the next slice begins, and reviewed
  before the merge. A step is no unit of the history: how many commits it takes, and what other
  commits the branch carries, such as the commit of its own a fix met outside the task takes, is the
  implementing session's to judge.

{{fragment:plan-splits-and-heads.md}}

A slice's entry is five level-two sections of its `README.md`, with these titles, in this order, and
`{{command}} check` reports one missing or out of order. Fixtures, where it applies, sits between
Claims and Audit subjects, and is not checked:

- **Builds**: what the slice lands, by name.
- **Claims**: each with the test that could refute it, and how the test is shown to fail against a
  wrong implementation. A claim whose instrument does not exist names the instrument the slice
  lands first.
- **Fixtures**, where the Component drives its tests with authored content: each written in the
  vocabulary that exists, or naming the addition it makes. A fixture that needs something the
  vocabulary cannot express is a finding against the design, not a note for the implementer.
- **Audit subjects**: the files, decisions and specification passages the slice's audit is already
  known to have to read.
- **Fails alone on**: the one or two observations that tell this slice's failure from every other
  slice's.
- **Premises that expire**: where the slice relies on something a later slice or change ends, what
  ends it, and the criterion or guard that watches it.

## Acceptance criteria {{slug:acceptance-criteria}}

An acceptance criterion is a bet about a decision the work is built on, where a claim is a bet about
the work itself: firing a criterion reopens the decision, not the step. It lives in the plan
document of the work that can judge it, in its acceptance criteria section, and in no file of its
own. One of the bounded path, which has no plan document, is in its commit message, per
`skill@knowledge-architect-decision-recording@three-homes`. Each acceptance criterion of a plan
document names:

- the decision it guards, as a reference to the thread that carries it, with the decision named
  where that thread carries more than one;
- the step or the slice that judges it;
- the observable that fires it.

**A check proposed before the work has a plan document is a lead, not a criterion.** It stays in
the work's `todo` or `deferred` issue, among its leads, and the design session judges it: it
becomes a criterion of the plan document, or it is dropped. It fires nothing while it is a lead.
Evidence that bears on it before the design session is an issue entry of its own, an
`observation` or a `defect` by what it establishes, which the work's issue names.

%% Written as a criterion in every plan document, the reviews' expected result would become the
%% habitual criterion, in place of a specific one that is harder to find.
**The result a scheduled review is expected to give is not a criterion.** Passing the reviews that
every plan document and every slice owes is the baseline. A criterion names an observable specific to
the decision it guards; listing "the reviews pass" in every plan document would stand in for the
specific criterion that is harder to find.

%% `design@agent-skills@criterion-ruled-at-reopening`; a recurring criterion,
%% `design@agent-skills@acceptance-criteria-in-the-document`; the conditions a criterion meets,
%% `design@agent-skills@criteria-test-silent-premises`; the step claim,
%% `design@agent-skills@completeness-check-is-a-step-claim`.
**An acceptance criterion is admitted only where it meets conditions 1, 3 and 4 of the standard
below.** The standard ranks it, so no criterion is put to the owner, wherever it is
proposed: at the premortem, at the assembly, by a review or at an audit. Its observable is worded
by the agent, and a rewording is listed in the turn's "Decided" section, per
`primer@decided-section`.

**A check whose firing would show the work unfinished is a claim of the step that builds it**, with
its test, which the spec-conformity review judges. It is no criterion, since a review or a test
already reports it.

Where the basis of a number in a criterion leaves a range of values, the choice among them is a
fork: the session lists its value under the defaults awaiting the owner, and
`skill@knowledge-architect-planning@owner-attribution` records the value with the provenance of its ranking: the session's where the
owner approved it, the owner's where the owner set it.

The four conditions of the standard:

{{fragment:tripwire-admission.md}}

## Reviews of a plan document {{slug:plan-reviews}}

%% The rule and its reasons: `design@agent-skills@plan-merges-alone-before-its-work`.
A plan document is committed first, on a branch of its own that holds nothing else, and that
commit is what the reviewers read; it closes each issue the document schedules, as
`skill@knowledge-architect-planning@spec-or-milestone` says; a repair lands as
`skill@knowledge-architect-review@what-review-leaves` says. **It is merged before any of its work
begins, and its review is the review before that merge**, as
`skill@knowledge-architect-review@review-axes` defines it: no second review follows it. The work,
a spec's or a milestone's first slice, begins on a branch of its own once the document is merged;
work found unbounded on the bounded path keeps the code already written on its branch, which is
moved onto the main branch once the document is merged, as
`skill@knowledge-architect-design@decision-authority` says. A plan document on the main branch keeps the work done meanwhile from drifting from it, and a
commit of its work that changes what the per-commit gate checks never shares its branch, where
`primer@branch-commits` would judge the document's commit by the changed checker.

It is read again after its decided design changes, by a design session that converges or by a ruling of the
owner, as at a load-bearing gap of a design audit. **Once merged, a plan document changes on its
work's branch only by what `skill@knowledge-architect-plan-execution` writes there**: a design
audit's answers written in place, a change to the slices and the owner's ruling on a choice between
shapes among them, the harvest and the document's leaving. **A revision of its decided design that a
converged design session writes goes on a branch of its own**, reviewed and merged as the document
was, before the part of the work that rests on it, and so does the milestone document of a spec
split into a milestone, as every plan document does. The work's
branch is then moved onto the main branch by
`{{command}} history move-commits --onto <the main branch>`, its plan run then `--apply`. A change
made in answer to its review, a default written in included, is a repair, reviewed again only as
`skill@knowledge-architect-review@what-review-leaves` says. Its reviewers are **fresh, never a fork**: a fork inherits the discussion and reads the document as its
author. Dispatch them through `skill@knowledge-architect-review`, with the invariants that
skill lists, the blind brief included, on every axis of its table whose condition holds, among them
these four:

- `agent@knowledge-architect-cold-implementer-reviewer` reads the document as the implementer of its
  work, or of a milestone's first slice, and reports every place where it cannot act: undefined names,
  shapes without enough detail to write, procedure gaps, ambiguities, and what it would have to
  reconstruct from a conversation it did not see. It also applies the readiness checks below.
- `agent@knowledge-architect-code-claims-reviewer` verifies every statement the document makes about
  the code as it stands, and reports each as confirmed, wrong or imprecise, with the evidence.
%% `design@agent-skills@plan-read-against-the-record`.
- `agent@knowledge-architect-design-conformance-reviewer` reads the document against the project's
  record: the goals, the design heads and the rejected designs of every Component it touches.
  It reports a shape, an acceptance criterion, a default, a step or a harvest row that contradicts
  a goal, that contradicts or widens a head the document does not list as reversed or rewritten,
  or that brings back a rejected design, and reads beside them the verdict files of the discussion's
  record search, whose directory its brief names, the entries that search left out, and the
  document's `search/discussion-<n>.txt` files, reporting a verdict the document leaves unanswered,
  and labelling "left out by the search" a finding on an entry the search did not read. A conflict with a goal goes to the owner.
- `agent@knowledge-architect-transcript-reviewer` reads the discussion's transcripts and checks that
  everything the discussion established that must outlive it is in the document or has another
  durable outcome, and that no ruling of the owner is recorded reversed, relaxed or turned from its
  direction. Dispatch it on every assembled document twice, alone and first, then alone and last,
  as `skill@knowledge-architect-review@review-axes` says, and name in its brief the sessions the
  assembly read, with the message where the discussion begins in each.

%% The `D` label of a default: `design@agent-skills@ruled-items-labelled`. The verification of a
%% finding: `design@agent-skills@at-least-one-independent-verification`.
**What their findings become.** Check each finding against the tree, or against the transcript,
before acting on it. A material finding is answered as
`skill@knowledge-architect-design@decision-authority` says, read whole, and the answer is written
into the sections it touches. **A default the record, a measurement or a source settles is the session's decision**: it
is written into the sections it touches with its ground, takes no label, is not listed under the
defaults awaiting the owner, and is reported in the turn's "Decided" section, per
`primer@decided-section`, where the owner can contest it. A
default that `primer@question-authority` gives the owner, a fork among them, is listed under the
defaults awaiting the owner, with the thread it bears on and a label, `D<n>`, numbered as
`primer@labelled-items` says. A ruled default leaves that list for the item of the thread it bears
on, in `deliberation.md`, with its label and the ruling, since the sections it was written into
cite it by its label. A
finding that is a gap with one answer is applied in place, except that **a gap whose one answer
relaxes a ruling of the owner, or turns it from its direction, is a scope change**, as at the design
audit. A finding that is wrong is dropped, with
the reproduction that showed it wrong kept in the commit message. A scope change is put to the
owner, listed under the defaults awaiting the owner. A default that rewords a goal is drafted as its
own item under `skill@knowledge-architect-goal-setting@drawing-out-intent`, never ruled with the
other defaults. A refinement within a ruling's direction,
stricter, more detailed or reworded, and a wording better than the one the owner was shown, are no
findings, except in a goal, which binds outright: a goal that rules out what the owner has not ruled out knowingly is a finding, per rule 4 of `skill@knowledge-architect-goal-setting@goal-or-not`, and goes to `skill@knowledge-architect-goal-setting@drawing-out-intent`.

**The readiness checks**, applied by the author before dispatch and by the cold implementer after.
This list is their one home; the reviewer reads it here.

- every name the document uses is defined in the names sections or exists in the code;
- every total function the code will need is a mapping table;
- every condition of a decided thread is in the decided design of a `README.md`, never in
  `deliberation.md` alone;
- every fixture is expressible in the vocabulary that exists, or names its addition;
- a milestone document points to `skill@knowledge-architect-plan-execution@working-a-slice`;
- every number is a measurement with its instrument, or a default marked as the owner's;
- every premise a later step or change ends is stated with its guard;
- every statement about the code names the file and the function, and its truth is the code-claims
  reviewer's to establish;
- every acceptance criterion names the decision it guards, the step or slice judging it and the
  observable that fires it;
- every thread maps to a section, and each decision it carries to a harvest home;
- every text referencing a decision the work reverses or rewrites is named, with the step, slice or
  harvest that judges or updates it;
- every section the document owes by `skill@knowledge-architect-planning@spec-contents` is
  present, and an empty one says so.
