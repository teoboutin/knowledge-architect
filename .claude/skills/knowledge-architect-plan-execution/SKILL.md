---
name: knowledge-architect-plan-execution
description: MUST use whenever a slice of a milestone is about to be implemented or lands, and when the work of a spec starts or lands. Covers carrying a plan document out - the grounding of a slice or of a spec, its design audit with its record search, the code-split scout and the heads its work touches, the sorts of a gap the audit finds, the claims and the reviews of the work, the report on each acceptance criterion and a criterion that fires, the harvest, the move of a landed slice's spec under its milestone's harvested/, and the deletion that ends a plan document's life. Not for writing a plan document, or a converged design into one, which the planning skill covers.
---

# Carrying a plan document out

Scope: carrying a plan document out, from the grounding of each slice of a milestone, or of the
work of a spec, through its landing, to the move or the deletion that ends the document's life.

**Not covered here**, each named where it lives:

- **Writing a plan document**, its sections, its assembly and its reviews, and writing a converged
  design into one, as at a load-bearing gap of a design audit: `skill@knowledge-architect-planning`.
- **The design discussion** a design audit opens: `skill@knowledge-architect-design`.
- **Writing the code** of a step, its claims and its tests: `skill@knowledge-architect-development`
  for the project's Rust code, and the project's own development procedure for any other code.
- **Dispatching the reviewers**: `skill@knowledge-architect-review`.
- **Recording** what a landing establishes: `skill@knowledge-architect-decision-recording` for the
  decisions and the rejected designs, and `skill@knowledge-architect-issue-tracking` for the
  tripwires and the issues.
- **Auditing one aspect of the whole project**, which the design audit of a slice or a spec is
  not: `skill@knowledge-architect-project-audit`.

## Terms `##plan-execution-terms`

The word "plan" alone never names a document: say spec, milestone document, or plan document.
**The owner** is the person whose word closes a fork, and every question `primer@question-authority` reserves to the owner.

| word | meaning |
| --- | --- |
| **plan document** | a spec, a milestone document, or the spec of a slice, each a directory (`skill@knowledge-architect-planning@plans-layout`). Temporary: a spec and a milestone leave when their work lands; a slice's spec is harvested when its slice lands, and leaves with its milestone |
| **plans directory** | docs/plans/ at the project's root, the one directory where a project keeps its plan documents. The checker fixes the path (`skill@knowledge-architect-planning@plans-layout`) |
| **spec** | the plan document of work done in one branch and one PR: the converged design and a concise implementation sequence. Cited `spec@plans@<id>` |
| **step** | one item of an implementation sequence, in a spec or in a slice |
| **slice** | a part of a milestone that is one branch and one PR, with its own spec, a directory inside the milestone's, cited `spec@<milestone>@<slice>` |
| **milestone** | work across several PRs, with design sessions between them. Its plan documents are one directory: the **milestone document**, its `README.md` with the files beside it, and one spec directory per slice. Cited `milestone@plans@<id>` |
| **harvested** | the state of a slice's spec once its slice has landed: its directory moved under its milestone's `harvested/`, frozen there, until the milestone's directory leaves (`skill@knowledge-architect-plan-execution@plan-document-leaves`) |
| **frozen** | no commit modifies the file |
| **item** | a thread, an argument, a criterion or an acceptance criterion, defined in a plan document as a level-three heading ending with its slug, under the section of its kind (`skill@knowledge-architect-planning@spec-contents`) |
| **roadmap** | docs/roadmap.md at the project's root, optional: the order in which the owner wants known work done (`skill@knowledge-architect-planning@spec-or-milestone`) |
| **transcript** | the harness's log of a session, on disk. It keeps the records from before a compaction. A plan document's committed copy of a design discussion's sessions is a file of its `transcripts/` |
| **assembly** | writing a plan document from the discussion's transcript (`skill@knowledge-architect-planning@spec-contents`) |
| **converged** | convergence holds, as loop step 6 of `skill@knowledge-architect-design@discussion-loop` defines it |
| **thread** | one open question or proposal of a design discussion, the unit that carries a state, as `skill@knowledge-architect-design@discussion-overview` defines it; a thread can carry no decision, one or several, as `skill@knowledge-architect-design@threads-and-states` says |
| **criterion** | what proposals were judged against: **binding** rules a proposal out, **weighed** makes failing it a cost the owner rules on |
| **acceptance criterion** | a check on a decision of the plan document, one a thread closed `approved` or `argued` carries, that only the work's built code can apply, and whose firing would show the decision wrong |
| **material** | a finding made after a thread closed that defeats a reason the closure gave, a premise it rested on, or a criterion it claimed to meet, as `skill@knowledge-architect-design@decision-authority` defines it, which says how one is answered |
| **audit** | the reading of a slice's entry, or of a spec, against the tree and the design homes before its work is implemented |
| **harvest** | the recording of what a landing established into the project's durable homes |

## The files of a plan document the work meets `##plan-document-files`

The layout of a plan document's directory, and what each of its files holds, is
`skill@knowledge-architect-planning@plans-layout`. These of its rules bind the work:

- **Every file under a milestone's `harvested/` is frozen, and out of the walk**: the checker reads
  it for the items it defines alone, so an item it defines still resolves from inside its
  milestone, and a live item that reuses one of its ids is reported. **No commit modifies a frozen
  file, or adds one other than by the move that harvests a slice**, which adds each of its files
  unchanged; a commit may delete one. No check reports such a commit: the review before a merge
  does, by its standing-state axis.
- The checker constructs the anchor `plans` at docs/plans/, one anchor per spec directory and one
  per milestone directory. A slice's directory is no anchor: its milestone is the anchor of every
  file under the milestone's directory. A file or a directory directly under docs/plans/ outside
  this layout is a finding, and so is a directory under milestones/ with no `README.md`.
  `cargo klarch index` writes every `index.md`, and `cargo klarch check --fix` writes them once the
  first three phases of the check find nothing, then runs every check. For a commit of part of the
  working tree, `cargo klarch index --staged` writes them into git's index from what is staged, and
  `cargo klarch check --staged` checks what the commit will record.
- **A `README.md` reaches the files beside it by relative navigation links**, such as
  `[deliberation](deliberation.md)` and `[the discussion's search](search/discussion-1.txt)`, and an
  item of `deliberation.md` by its item reference. The milestone document links each live slice's
  spec as a navigation row, `[<slice title>](<slice>/README.md)`. The checker resolves a relative
  link only in a `README.md` or an `index.md`, to a target under its own directory, so a slice's
  `README.md` reaches its milestone's `deliberation.md` through item references alone. No file of a
  plan document's directory is cited by a `path` reference.
- **A plan document is cited by its kind**, never by its path: `spec@plans@<id>`,
  `milestone@plans@<id>`, `spec@<milestone>@<slice>`. A `path` citation of one is refused. A whole
  plan document may be cited from anywhere but a goals home, and its citations dangle when it leaves
  (`skill@knowledge-architect-plan-execution@plan-document-leaves`). **A harvested slice is cited from
  inside its milestone's directory only**: a citation of it, or of an item it defines, from
  anywhere else is refused, and its repair names the milestone.

## Working a slice, and the work of a spec `##working-a-slice`

The work of a spec follows this procedure too, as its paragraph "The work of a spec" says.

**Where the owner's word is awaited.** A default the plan documents list as awaiting the owner is
built as they write it until the owner rules on it, and its branch merges once the owner has, per
`primer@question-authority`. A scope change listed there does not start
before its ruling. A load-bearing gap of point 2 is not such a default, even where the message
that puts it to the owner names one: it stops the part of the slice point 2 says.

1. **Ground**: the Component's `CLAUDE.md`, its design home, its `rejected` home; then the
   milestone's `README.md` entire, then the slice's `README.md`, and the items of a
   `deliberation.md` that either cites where a shape's argument is needed. The issues and the
   tripwires, of every anchor, reach the audit through its search: it reads those its selection
   holds, and its seed review reads the trigger, the re-entry point and the firing clause of every
   other one.
2. **The design audit.** Read the slice's entry and every decided shape it depends on against the
   code as it stands and against the design homes. List every gap: a shape the code refutes, a
   passage of a specification the entry did not read, a name the entry uses that the code does not
   have, a consequence the entry did not see, and **a standing entry the slice's planned code bears on**:
   a tripwire whose firing condition, or a `deferred` issue whose trigger, the planned code meets, and an issue of any kind the slice's code touches, closes, makes worse or depends on. A cause of the milestone document's premortem whose firing condition the planned
   code meets bears on it too: read it in the milestone document, since no register holds it before
   the harvest. Run the
   record search by the steps below, with as its work the milestone's `README.md` and the slice's
   `README.md`, and no other file, the subject `slice-audit`, `--seeds-from` the slice's
   `README.md`, as its planned files the files of the project that the slice's Builds name, the
   files its work will change or create, and `--since` the commit that last changed the slice's
   `README.md`, `git log -1 --format=%H -- <slice>/README.md`; for a spec, as its work and
   `--seeds-from` the spec's `README.md`, the subject `spec-audit`, as its planned files the files of
   the project that its steps' Builds name, and `--since` the commit that last changed it.
   `deliberation.md`, `search/` and `transcripts/` are never the search's work: the decided design
   carries every condition the search checks. `--seeds-from` takes as seeds the design entries and
   the declared-register entries the `README.md`'s section "What is already decided" cites, so a
   seed the seed review doubts is a gap of that section, sorted as the other gaps below.

   **The record search** reads a selection of the project's record against a piece of work. The
   selection is computed by `cargo klarch worklist` from the search's **seeds**, the entries the work
   rests on or may change, each read with the entries that cite it and those it cites, and from its
   **pull-ins**, entries read alone. Its searchers, `agent@knowledge-architect-record-searcher`, each
   read whole the entries of one agent directory and give each a verdict. Run each command below
   yourself, from the project's root, and read what it prints: a command that exits 2 did not run, but
   where search step 5 says otherwise, and its last lines say why, an argument to repair among them.
   `<scratch>` below is a new directory of your scratch space, outside the project.

   **Edit nothing in the project's tree from the first step until the check of search step 5 passes**:
   the seed reviewer and the searchers read the tree while they work, so an edit made meanwhile reaches
   some of them and not others.

   1. **The title listing.** Run `cargo klarch worklist --titles <scratch>/titles`, with a `--seed` per
      seed, a `--planned` per planned file or a `--component` per Component, and `--seeds-from` at a
      design audit, as the occasion gives them. It writes `titles.md`: the seeds, numbered; the entries
      the search will read, each with the numbers of the seeds that select it; and every other entry,
      each by its title, an issue with its trigger and its re-entry point and a tripwire with its
      firing clause.
   2. **The seed review.** Dispatch one `agent@knowledge-architect-seed-reviewer`, with the files of
      the work, the path of `titles.md`, the occasion, and a new directory of your scratch space as its
      own. It judges on the listing alone and returns the seeds it doubts, each with its reason and the
      entries reached through that seed alone that still bear on the work; the entries the search would
      miss, each with what in the work meets it and whether the work changes it; and what it met
      outside its task. A reviewer that returns no lists is dispatched again: the search does not go on
      without them, since what it would have named is then missed with no report. Check each claim
      against the listing and the work as you check your own, then rule:
      - an entry the search would miss is a pull-in, read alone; make it a seed only where the work
        changes it, since a seed brings its neighbours into the search;
      - a doubted seed you gave with `--seed` and drop leaves the search, and each entry the reviewer
        names as reached through it alone and still bearing becomes a pull-in; a doubted seed you keep
        stays, and so does one `--seeds-from` gives, whose doubt the skill of the occasion rules on.
   3. **The work list.** Run `cargo klarch worklist --out <scratch>/search`, with a `--work` per file of
      the work, a `--subject` per subject, a `--seed` per seed, a `--pull-in` per pull-in, the same
      `--planned`, `--component` and `--seeds-from` as search step 1, and `--since` at a design audit.
      It prints one line per agent directory, `agent-<n>`, and its notices.
   4. **The searchers.** Run the saved workflow `knowledge-architect-record-search`, with the `args`
      `search`, `<scratch>/search`, and `agents`, every `agent-<n>` search step 3 printed. It
      dispatches one searcher per agent directory, in parallel, and returns per agent whether it wrote
      its report, or its report as `reportText` where the harness refused every write of it, and as
      `silent` each agent that returned nothing. Write each `reportText` whole and verbatim into its
      `<scratch>/search/agent-<n>/report.md` through a shell redirect, `cat > <path> <<'<delimiter>'`,
      with a delimiter the text holds on no line of its own: the harness can refuse a file named
      `report.md` written with the file tool. A text the harness cut short fails the next check, like a
      silent agent's empty report, and goes back with the others.
   5. **The check.** Run `cargo klarch worklist --verify <scratch>/search`. Exit 0: every report passes,
      and it wrote the outputs below. Exit 1, or exit 2 on a line of a report it cannot parse: each
      line that names the `report.md` of a directory `agent-<n>` is a finding on that report. Run the
      workflow again with `agents` the agents whose reports fail and `findings`, per agent, its lines,
      verbatim, as one text; then the check again. A check that stops on a line it cannot parse judges
      no report after it, so a later run can name a report the earlier one did not. Each report goes
      back at most twice: where one fails a third time, or the check exits 2 on anything but a report,
      the search fails, and you report it so, with the check's output. Repair no report yourself: its
      verdicts are its searcher's judgement.
   6. **The outputs.** The check writes into `<scratch>/search`:
      - `verdicts-<subject>.md` per subject: under `## Act verdicts`, each verdict you must reason over
        to act on, with its entry's text and every reference to it; under `## Light verdicts`, each
        `constrains` or `touches` verdict with the action `respect` or `none` and no `owner-question`,
        which asks the work only to keep within the sentence it quotes, as its line with its quotation
        and its reason;
      - `generated-lines.md`, one line per entry given a verdict other than `unrelated`, a seed's
        marked `(seed)` and a pull-in's `(pull-in)`, or, at a design audit, `gaps.md` and
        `fit-lines.md` in its place;
      - `closing-sections.md`, every report's `## Decided` and `## Met outside the task`.

      Read the verdict files yourself, or hand them to agents you dispatch: read each act verdict with
      its entry, and run `cargo klarch show <reference>` on a light verdict whose line looks like a
      downgrade. Check each verdict as you check your own claims, then act on it by its action, as the
      skill of the occasion says. Put each `owner-question` to the owner as `primer@question-authority`
      says. Carry each item of `closing-sections.md`, and each the seed reviewer met outside its task,
      into your own sections.

   **Where you cannot run the saved workflow**: inside an agent, which holds no `Workflow` tool; where
   the permission mode refuses the run; or without an opt-in for that tool, which a standing
   authorization in the user's or the project's instructions gives. Then dispatch at search step 4 one
   `agent@knowledge-architect-record-searcher` per agent directory yourself, in parallel, each with the
   prompt that the function `briefs` of the script of the saved workflow
   `knowledge-architect-record-search` builds for it, read from the script, and act on what each
   returns as search step 4 says; at search step 5, dispatch each agent whose report fails again the
   same way, with the prompt `briefs` builds from its findings.

   The search's check writes, beside the verdict file of its subject, `gaps.md`, each verdict other than `constrains` and
   `unrelated`, with its entry's text: read it, and sort each verdict into the sorts below as a gap;
   a `constrains` verdict is a fit. A gap whose entry `gaps.md` marks `changed-since` is on an entry
   the spec's design could not have read in its current text, since its file changed after the
   spec did. The audit's record is `fit-lines.md`, whole, the line of each
   entry given a verdict other than `unrelated`: in the message of the audit's commit, or, where the
   audit applies nothing in place, in the message of the slice's first commit; and, in that same
   commit, copied as `search/design-audit-<n>.txt` beside the audited `README.md`, the slice's or the
   spec's, `<n>` the next number of the design audits that `search/` holds. Nothing else the search wrote is committed, `gaps.md` included. A firing found at the audit is
   ruled before the code is written, where one found only by the review of the harvest reopens the
   harvest.
   Dispatch `agent@knowledge-architect-code-split-scout`, as its description says, with the
   `README.md` of the slice or of the spec as its work, since it reads the code from a point of view
   apart from yours: it judges the units that work writes into. Read the
   notices of the search's own `cargo klarch worklist` run as the record side of
   `skill@knowledge-architect-plan-execution@splits-and-heads` reads them, over the audit's area.
   The scout reports signals and decides nothing: weigh each signal and each notice, and decide
   whether and how to split as the sorts below decide any gap, since each one the planned steps do
   not take is a gap, listed with the other gaps in the audit's commit message. The scout's report
   stays in your scratch space.
   Dispatch `agent@knowledge-architect-design-record-auditor` over the
   heads the slice's or the spec's work or harvest touches, as
   `skill@knowledge-architect-plan-execution@splits-and-heads` says, since the record moves
   between the plan's writing and its work: each head it finds non-conformant that no planned step
   conforms is a gap. Sort each gap:
   - **Applied in place.** The gap has one answer the document's decisions already imply, or is a
     choice among shapes the document rules out all but one of. Apply the answer in place, in the
     milestone document or the slice's spec, wherever the shape it changes is written. Commit the
     amended documents and `search/design-audit-<n>.txt` alone, with a subject that names the slice's design audit in those words,
     and a message listing each finding: the gap, the answer and the decision it follows from, and
     the lines of `fit-lines.md`. Where the slice's first change sets what the per-commit gate
     requires, the amended documents end in that change's commit, committed with it or folded into
     it before the review, per `primer@branch-commits`, and its message carries the audit's subject
     and list. Earlier audits are found with
     `git log --grep='design audit'`.
     **An answer that relaxes a ruling of the owner, or turns it from its direction, is a scope
     change even when it is the one answer the document implies.** It is applied with the
     others, and also listed as a default awaiting the owner. A premise
     the session supplied to such a default is checked before the owner rules on it, per
     `primer@owner-word-premise`.
   - **A change to the slices.** An audit that finds the work needs another slice, or a slice split
     or reordered, writes each new slice's spec with its harvest row, adds the slice to the
     implementation sequence and the order rationale, and moves into its spec the design it takes
     from other slices, so that each shape keeps one home. It changes a sequence the owner ruled on, so it is a scope
     change, listed and ruled as above.
   - **A choice between shapes.** The gap is a choice between two or more shapes, none of which the
     document rules out, and it defeats no decided design: the rest of the slice does not rest on
     it. It is put to the owner in the form of the paragraph after these sorts, as a default
     awaiting the owner, built as written, and the branch merges once the owner rules, per
     `primer@question-authority`.
   - **Load-bearing.** The gap is material, or needs a ruling the document marks as the owner's.
     Record it in the slice's spec as open at the audit, with the discriminating fact, stop the
     part of the slice that rests on the decided design the gap defeats or on the ruling the
     documents reserve to the owner, and open a design session with the owner under
     `skill@knowledge-architect-design`. The rest of the slice is built on the decided design as
     it stands.
     - A gap whose ruling the document marks as the owner's, and whose shapes can be stated in
       full, each with its consequence, takes the form of the paragraph after these sorts, and waits
       for the ruling.
     - A gap that defeats a reason, a premise or a criterion a thread closed `approved` or `argued` rests on needs the
       full session. Its converged design goes into the milestone's documents under
       `skill@knowledge-architect-planning`, loaded then, by the rule of
       `skill@knowledge-architect-planning@spec-contents`, on a branch of its own merged before the
       part that stopped, and owes the reviews of `skill@knowledge-architect-planning@plan-reviews`,
       which says how the slice's branch then moves onto the main branch.

     The part that stopped resumes from the ruling or the converged design.

   A choice among shapes that can be stated in full, each with its consequence, is put to the owner
   in one message, with a default; several such gaps go in one question, each under a label,
   `Q<n>`, since each is written in place as a thread with its slug. The slice's documents exist, so
   the ruling is not left to a commit message as the bounded path would leave it: it is written in
   place in the milestone's documents by the rule of
   `skill@knowledge-architect-planning@spec-contents`, as a thread attributing the owner's ruling as
   `skill@knowledge-architect-plan-execution@owner-attribution` says,
   like the audit's other answers, and the audit's commit lists it among its gaps. It is no
   converged design session, so it owes no new review of
   `skill@knowledge-architect-planning@plan-reviews`.
3. **Claims, tests, implementation, gates, commits**, per the project's development procedure. The
   commits name each claim of the spec with its test and its outcome, how the test was shown to fail
   against a wrong implementation, and of any claim whose test cannot yet do so, why not. A claim
   that holds over every site of a corpus is tested by reading the corpus: a phrase search is a lead,
   which misses a phrase split over a line break and a site written in other words. Who carries
   the implementation, the session or an agent it dispatches, is judged as
   `primer@dispatching-work` says.
4. **Review of the work at its checkpoints**, per `skill@knowledge-architect-review`, at the
   moments the skill of the activity that produced it names, such as each checkpoint of
   `skill@knowledge-architect-development` for code. It is not the review before the merge, which
   point 6 holds. A repair lands as `skill@knowledge-architect-review@what-review-leaves` says.
5. **The report** on each acceptance criterion judged at this slice, as
   `skill@knowledge-architect-plan-execution@acceptance-criteria` says.
6. **The harvest**, per the harvest row of the slice's spec, and, at the milestone's last slice, the
   harvest row of the milestone document itself, which this harvest completes before the
   milestone leaves: the decisions and the losing
   alternatives under `skill@knowledge-architect-decision-recording`, then the premortem's causes, judged and
   written as `skill@knowledge-architect-decision-recording@ruled-tripwires` says, and the issues under
   `skill@knowledge-architect-issue-tracking`. Load `skill@knowledge-architect-decision-recording`
   before the harvest writes into a design home: it delivers what earns a head and how it is shaped, the thread's slug and its
   mapping included. The row names what is judged; the entry tests and the tests for a losing
   alternative decide whether each decision and each alternative earns an entry,
   `skill@knowledge-architect-decision-recording@when-recording-happens` whether its work has landed,
   the rules on a head's shape
   decide how the decisions are cut into heads, and they govern where the two disagree: an item of the row the tests or that section exclude is named in the harvest's commit,
   with the test or the rule it fails. Where a design home is a directory, a new subdocument is
   linked from its README. A head the harvest touches that the plan's list did not name owes, in the
   harvest, what `skill@knowledge-architect-decision-recording@head-writing` says a head that list
   missed owes, and is named in the harvest's commit as missed by the list. **The harvest's review is the review before the merge**, as
   `skill@knowledge-architect-review@review-axes` defines it and says what it owes: the harvest
   writes the record the decision-record, routing and standing-state axes judge, so the review of
   point 4 cannot see it.
7. **The slice's spec is harvested** in a commit of its own, after the review before the merge has
   read the tip that holds it, as `skill@knowledge-architect-plan-execution@plan-document-leaves` says. The
   same commit deletes from the milestone document what the slice built, rewriting none of it: the
   decided design the harvest row names, its lines of New names, in one place, its rows of "What is
   already decided", its premortem causes the harvest judged, and "What the work is" at the sites
   no remaining slice touches. A passage that also states what is still to be built, such as "What
   the work is" at a site a later slice touches, or a heading that names both, keeps only that part,
   amended in place where the landing changed it. Where a text left in the milestone relied on what
   is deleted, it cites the heads the harvest wrote in its place; no list of what the slice landed is
   written. The same commit adds to each later slice's spec, in its own "What is already decided",
   the heads it builds on that the spec does not cite yet, since that section seeds its audit. The
   deletion waits for this commit because the review before the
   merge reads the milestone document as the harvest left it.

**The work of a spec** takes the same points once, for the whole spec, on the one branch of its work:

- point 1, the grounding;
- point 2, the design audit, only when the work does not start in the session where the discussion
  converged, or when commits other than those of the branch that wrote the spec have landed on the
  main branch since the spec was written. Otherwise the session goes straight to the work, since the
  design was read against the tree as it stands;
- point 3, the claims and checks of each step;
- point 4, the reviews at the checkpoints of its steps;
- points 5 and 6, the report and the harvest, in the commits that land the work;
- point 7, the deletion of the spec's directory, in a commit of its own after the review before the
  merge, as in `skill@knowledge-architect-plan-execution@plan-document-leaves`.

Where a point names the milestone's or the slice's `README.md`, the work of a spec reads the spec's:
its defaults, its threads, its harvest row, and the design audit its commit subject names.


## Attributing the owner `##owner-attribution`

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

## Splits and heads the work needs `##splits-and-heads`

At a design audit, a split or a head the planned steps do not take is a gap, sorted as
`skill@knowledge-architect-plan-execution@working-a-slice` says; these rules decide it, and the steps
that carry it.

**A split the work needs is a step before the work or the harvest that needs it**, or, in a
milestone, a slice of its own where the move is large: never left to the implementer. A split
signal over code the work does not write, which the discussion weighs and the work does not take,
becomes an issue or none as loop step 1 of `skill@knowledge-architect-design@discussion-loop` says.

- **The record side.** Run `cargo klarch worklist --out <dir>`, `<dir>` a new directory of your
  scratch space outside the project, with `--work` each `README.md` of the plan document that its
  design audits will take, since the threshold of its notices is the bound less the words of the
  work, and `--seed` each head the harvest names, and one head of each subject the harvest only adds
  heads to, since the command weighs a subject's notice only where its selection holds one of the
  subject's heads, and then over the whole subject. Of the notices it prints, keep each one on the cluster of a design subject the harvest
  writes into, a subject holding a head the harvest names; a notice on a remainder or on the goals
  of a cluster names no subject of the harvest. Each subject so kept, and each subject whose heads
  the harvest will make answer questions about parts that change apart, is split by the subject
  standard of `skill@knowledge-architect-decision-recording@current-design`, in a step before the
  harvest that writes into it.
- **The code side.** A split of a module or of a Component that the discussion decided is a step
  before the work that needs it.
- **A move lands in commits that hold the move alone**, each of which builds and passes the
  project's checks before it is pushed, since a commit before a branch's tip may be built by no
  other run. Then search the prose of the tree for each old path of a module the move changes, matching
  across a line break, and re-point what names it: the search is a lead, since a path named in
  other words escapes it. Leave
  a quotation as it was quoted.

**A head the plan's work or its harvest touches is brought to the rules on design heads before the
change that touches it**, so that the change writes into a head that already conforms, and the
review judges the change rather than the head's older defects. A head is touched where a step or the harvest changes its text without
reversing or rewriting its decision; re-pointing a reference does not touch a head, nor does adding
a `**Relies on:**` list of references the head's body already cites, as
`skill@knowledge-architect-decision-recording@head-writing` says.

- **The list.** The section "What is already decided" of a spec lists the heads its work or its
  harvest will touch, each as a reference, apart from the decisions it reverses or rewrites; the list is drawn
  from a search, not from memory, per `primer@verify-before-relying`: of the heads that
  `cargo klarch show` lists as citing each decision the work changes, and those a grep of the changed
  rule's wording returns in the design homes of every Component, it keeps each whose text a step or
  the harvest will change, and a list that keeps none names the search it ran; in a milestone, each
  slice's spec lists those its own work or harvest will touch, since its design audit takes them as
  seeds.
- **The judgement.** Once the list exists, dispatch `agent@knowledge-architect-design-record-auditor`
  as a drafter, never the design-record axis's saved workflow, which audits the whole record, since
  the auditor reads the heads from a point of view apart from yours. Its brief names the commit it is
  dispatched at and its slot, taken at that commit with `cargo klarch worktree take` and released
  once the drafts have their outcomes, as `skill@knowledge-architect-review@review-invariants` says,
  its group, the listed heads one by one, a group label and a draft file named by each head's slug,
  and the scratch directory `take` printed for it; a list of more than 60 heads is cut into groups of consecutive heads whose sizes differ by at
  most one, none above 60, one auditor each, and a shared sample of about five listed heads, from
  different Components where the list spans several, is added to every group; once every group has returned, one auditor briefed to
  calibrate compares the sample's verdicts and proposes each reading, which you confirm before
  acting on a draft it bears on; a rule whose text admits both verdicts, where no argument from the
  goals and the record ranks the two readings, goes to the owner, per `primer@question-authority`. Where the list holds a single group, its sample is none.
  Verify each draft that proposes a change against the head's text, then route it as the next
  bullet says, whatever outcome the draft proposes.
- **The conforming step.** Each head a verified draft finds non-conformant gets a step that brings it
  to the rules of `skill@knowledge-architect-decision-recording@what-earns-a-head`,
  `skill@knowledge-architect-decision-recording@head-shape` and `skill@knowledge-architect-decision-recording@head-writing`, read whole, before the harvest, or,
  for a head a step writes into, before that step's commit or in that step, or, in a milestone, a
  slice of its own where the work is large, such as a head bundling many decisions,
  each with its citing sites to read. An edit that writes no
  new argument and changes no word of the owner, a move to the Component that
  `skill@knowledge-architect-decision-recording@owning-component` settles included, is the step's
  work. An edit that must write what the head's argument does not hold, a missing argument, the
  constraint it takes from a goal, or a member or a citation its argument does not cover, is a
  decision: it goes to `skill@knowledge-architect-design`, and the step waits for it. An
  edit that would relax or turn a ranking or a report the head attributes to the owner
  goes to the owner as one proposal, as `skill@knowledge-architect-decision-recording@head-writing`
  says. Each head a split, a merge, a rename, a move or a retitle of the step creates is judged
  alone, by the auditor briefed to check, before the step's commit: its brief names, in place of a
  group's verdicts and drafts, the text of each such head as the step writes it, and a check file in
  a scratch directory of its own.

## Acceptance criteria at the work `##acceptance-criteria`

An acceptance criterion of a plan document names the decision it guards, the step or the slice that
judges it, and the observable that fires it, as `skill@knowledge-architect-planning@acceptance-criteria`
says.

- **At each landing**, the messages of the commits that land it report on every criterion judged
  there, one line each, naming it as #<id> beside a citation of the whole plan document, per
  `skill@knowledge-architect-planning@spec-contents`: the decision guarded, fired or not, and the evidence.
- **A criterion that fires** leaves the document at once, as a reopened decision: its firing opens
  a design discussion with the owner on the decision it guards, under
  `skill@knowledge-architect-design`. There, the measurement says whether the decision failed, the
  argument settles the shape that replaces it where it can, and the owner rules its forks. The part
  of the work that rests on that decision waits for the discussion, and the rest goes on. A
  criterion is judged by its observable,
  wherever the observation was made: one that a later review or test shows firing after a landing
  reported it as not fired is reported as fired in the next landing commit, which names the earlier
  report as superseded.
- **When the document leaves**, the landing that deletes it reports on every criterion once more.
  One that did not fire and recurs at later work is judged as a cause by the standard below, and
  written as `skill@knowledge-architect-decision-recording@ruled-tripwires` says, or, where an
  entry already guards the same premise, folded into it. One that is spent, or that the standard
  drops, is deleted with the document.

The standard a recurring criterion is judged by:

A tripwire watches one premise of a recorded decision: a failure that would show the decision
wrong and that nothing else in the project reports. Most causes a premortem names are not that,
and are not written.

**A cause becomes a tripwire only when all four conditions hold.**

1. **The failure is silent.** Every procedure that meets it counts it as success: the tests and
   gates pass, no work is stopped by it, no review reports it as a defect of the decision, and no
   request names it. A failure that fails a test or a check, stops the work that meets it, or
   arrives as a request for what the decision refused reaches the decision without a tripwire.
   Where a script could compute the firing, write that check instead: in the work, where its scope
   admits the check, and otherwise as a `todo` issue that names it. A check of the work being
   built is no tripwire: it is that work's acceptance criterion where its firing would show a
   decision wrong and it meets conditions 1, 3 and 4, and otherwise a claim of the step that builds
   it. A check that can be written only after another event, such as the end of a migration, is a
   `deferred` issue whose trigger is that event.
2. **The evidence lands where tripwires are read.** It is in the tree, the history, an audit
   report, or a retrospective file the intake receives. Evidence that exists only in a session's
   transcript, or only in what the owner sees while driving a session, reaches no occasion that
   reads the tripwires.
3. **The evidence is what the decision says must not happen.** A clause that counts what the
   decision instructs or endorses fires on the decision working.
4. **A number has a basis.** A bound in the firing clause comes from a measurement or an argument
   the decision's record carries, its head, or its plan document before the head is written, and
   exceeds the noise of the instrument that takes it. Otherwise the clause names the event,
   specific enough that two readers agree whether it occurred: "it gets slow" names none.

**The owner's word admits no tripwire alone.** A cause the owner proposes, or one derived from the
owner's words, is judged by these conditions like any other, and a tripwire that fails them is not
kept, whoever proposed it. A ruling of the owner that a tripwire restates, such as a bound or an
exception, lives in a design head, which the tripwire cites.

**A slip is no firing.** A slip is a failure to follow an instruction that the review of the work
itself, or a check run on that work, reports. A clause on how sessions follow an instruction never
fires on a slip, however often slips recur in separate pieces of work, since each slip is that
procedure working, and the failures it misses are what the clause can watch. The clause fires only on a failure that passed the procedures of its own work and
that a later procedure reports, such as an audit, the review of a later branch that reads the text
without having written it, or a retrospective file the intake receives. A clause that watches
whether an earlier procedure catches what it exists to catch, or what a decision gives in real use,
is outside this rule. Where a clause fires on both a slip and something more, strike the slip.

**A doubt keeps the cause, briefly.** A cause that no condition clearly excludes and that the
conditions do not clearly admit is recorded with a short horizon. A wrong keep costs reading until its horizon; a wrong drop loses the evidence for
good, unless the owner would see the failure anyway, by using the project or by carrying work with
its agents: then a wrong drop costs little, and a cause in doubt may be dropped. That weighs a
doubt only; it never drops a cause the four conditions admit.

The entry is a level-two heading in the tripwires home of the Component that owns the decision,
naming the decision and the premise it watches, its slug last:

```markdown
## Guarding `design@<anchor>@<id>`: <the premise watched> `##<slug>`

**Fires when:** the event, or a count with its basis.
**Response:** reopen the decision by its reference, or open an issue of a named kind.
**Re-entry:** an occasion that holds the evidence.
**Watches until:** the occasions after which the cause, unfired, no longer will.
```

**Watches until** names the first occasions that exercise the decision, so that a command over the
history counts them from the commit that wrote the line: commits on the main branch that change a
named path or the guarded head's text, release tags, audit reports of an axis, specs and
milestones deleted at their landing, a slice's spec moved under its milestone's `harvested/` being
none, or one event the tree shows, such as the first issue a consumer of an
interface opens; never an occasion that only a session's transcript holds. A relocation, a commit
whose added lines are exactly the lines it removes, is no occasion, since it exercises no decision.
Its length is the writer's judgement, short for a cause kept on a doubt, and no count is kept in the
entry.
`standing` is for a guarantee whose failure stays silent and permanent, with the reason in the
entry.

## When a plan document leaves `##plan-document-leaves`

**A spec or a milestone is deleted, its whole directory, in a commit of its own, once its last
harvest is complete and the review before the merge has read the tip that holds it, and that
commit's message cites it by its kind**, `spec@plans@<id>` or `milestone@plans@<id>`, which
resolves against the commit's parent. The reviewers of that review, the transcript reviewer's
search included, read the document in the tree they judge, and a mapping a harvest row states is in a
tree `git log -G` reads.

**A slice's spec is harvested when its slice lands**: its directory is moved under its milestone's
`harvested/`, `git mv <milestone>/<slice> <milestone>/harvested/<slice>`, in a commit of its own
after the review before the merge has read the tip that holds it, whose message cites it as
`spec@<milestone>@<slice>`, which resolves against the commit's parent. The move changes nothing in
the slice's files: from that commit on they are frozen, and they leave with the milestone's
directory. The same commit re-points the milestone document's link to the slice, to
`harvested/<slice>/README.md`, writes the milestone's `index.md` again with
`cargo klarch index`, which lists the slice as harvested, and repairs each citation of the slice, or of an item it defines,
from outside the milestone's directory, as the paragraphs below say of a leaving document's
citations, since the checker refuses them once the slice is harvested.

The milestone leaves once its last slice has landed and every default it lists is ruled: in a
commit that deletes its directory, the last slice's spec with it, or, where a default is still
unruled then, after the last slice is harvested, in the commit that records the last ruling.

Before deleting a plan document or harvesting a slice:

- every harvest row of the document is done;
- every acceptance criterion has been reported on, and has become a tripwire or left (`skill@knowledge-architect-plan-execution@acceptance-criteria`);
- what the document established is in the design homes and the registers; what stayed a guess
  leaves with it;
- each of its later consequences is in the issue entry or the plan document of the later work it
  names, or in a `todo` issue opened for it where that work has neither, or a `deferred` one if an
  event gates it;
- every default the document lists as awaiting the owner is ruled, since a choice the owner has not
  made must not stay on the main branch, per `primer@question-authority`;
- its row of the roadmap, if it has one, is removed (`skill@knowledge-architect-planning@spec-or-milestone`).

**A citation of the leaving document from another plan document dangles**, and so does a
citation of a harvested slice from outside its milestone. The session that meets
it, the one deleting the document or harvesting the slice, or the one rebasing the citing
document's branch onto that commit, does two things in one commit:

- it removes the citation from the citing document;
- it opens a `question` issue in the root's issue register, under
  `skill@knowledge-architect-issue-tracking`: does the citing document still hold now that the
  leaving document's work is built, accounting for deviations or other unplanned happenings? It is
  answered by reading the citing document against what the leaving document harvested. The
  issue cites the citing document, so it cannot outlive it, and its `Why it matters` cites the
  leaving document's harvested design entries, since the leaving document no longer exists. For a
  milestone, its next slice's audit reads the issue.

A milestone's own documents count as one plan document: a harvested slice's spec still resolves
from inside its milestone's directory, so its milestone document and its sibling specs keep their
citations of it, and no `question` issue is opened.

Any other citation of the leaving document, from an issue, a design head or a `CLAUDE.md`, dangles
too, and `cargo klarch check` reports it: the deleting or harvesting commit repairs each, as
`skill@knowledge-architect-issue-tracking` says of a sentence whose reference dangles, and an issue whose
subject was the leaving document closes with it.

A reader who needs the deliberation later finds a harvested slice's under its milestone's
`harvested/` while the milestone is open, and every deleted document's in history:

```sh
git log --diff-filter=D --name-only -- docs/plans/         # every deleted plan document's files, with their commit
git show <commit>^:<path of the file>                       # a file as it stood before deletion
```
