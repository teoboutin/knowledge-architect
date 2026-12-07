# Deliberation of the spec on structured findings

The threads and the arguments of the design discussion of `spec@plans@structured-findings`. Every
message number, `L<n>`, is the label `[L<n>]` of a message of transcript 1, the committed transcript
of that discussion, in this spec's `transcripts/`, not a line of the file. An argument is cited by its item, `argument@structured-findings@arg-<n>`.

## Threads

### The checker's commands return an outcome, which one renderer prints `##findings-rendered-once`

- **Proposed by:** the owner, L5, who asked that findings be collected first and printed all at
  once in a later call, so that the check pass is pure. The shape, an outcome value and `render`
  for the checker's commands, is the session's, L194.
- **Final state:** approved, L564, with two conditions: the outcome carries the list of the
  checker's sources, and `create` calls `check`'s `render`.
- **Arguments:** `argument@structured-findings@arg-1`, `argument@structured-findings@arg-5`,
  `argument@structured-findings@arg-6`, `argument@structured-findings@arg-13`,
  `argument@structured-findings@arg-14`, `argument@structured-findings@arg-84`,
  `argument@structured-findings@arg-131`, `argument@structured-findings@arg-132`.
- **Carried by:** "The checker's commands return an outcome, and `render` prints it once" of the
  section "Decided design".
- **Ruling:** the owner agreed with the thread at L213, and confirmed the checkpoint table that
  holds its conditions at L567.

### A finding's kind is no string identifier `##finding-kind`

- **Proposed by:** the owner asked for a kind among the finding's data, L5; the shape, a pair of
  string identifiers `Kind { check, name }`, is the session's, L194.
- **Final state:** ruled out, L564: a renamed string identifier fails silently, as
  `is_generated_finding` shows today, where the variant of an enum fails to compile.
- **Arguments:** `argument@structured-findings@arg-2`, `argument@structured-findings@arg-7`,
  `argument@structured-findings@arg-15`, `argument@structured-findings@arg-16`,
  `argument@structured-findings@arg-49`, `argument@structured-findings@arg-65`.
- **Carried by:** "Losing alternatives".
- **Ruling:** the owner proposed an enum with a `Custom` variant in place of the string kind, L213;
  the thread closed on that proposal and on the argument above, and the owner confirmed the table
  at L567.

### A finding is an enum, one variant per kind, whose text is built at render from its bricks `##finding-shape`

- **Proposed by:** the owner proposed the enum with a `Custom` variant for extensions, L213. The
  session opened the thread at L259 to hold the choice between shape B, the session's default, a
  `Kind` enum with `Custom` and the text built at the site, and shape C, the owner's, the text
  built at render from the variant's fields.
- **Final state:** argued, L564, shape C, with these conditions: each crate renders its own
  variants; a render context; a module per family; no `Custom` from the checker at the end of the
  work; the acceptance criterion `acceptance@structured-findings@bricks-suffice`.
- **Arguments:** `argument@structured-findings@arg-2`, `argument@structured-findings@arg-7`,
  `argument@structured-findings@arg-49` to `argument@structured-findings@arg-52`,
  `argument@structured-findings@arg-65` to `argument@structured-findings@arg-75`,
  `argument@structured-findings@arg-87` to `argument@structured-findings@arg-91`,
  `argument@structured-findings@arg-96` to `argument@structured-findings@arg-106`,
  `argument@structured-findings@arg-109`, `argument@structured-findings@arg-112`,
  `argument@structured-findings@arg-116` to `argument@structured-findings@arg-118`,
  `argument@structured-findings@arg-124`, `argument@structured-findings@arg-129`,
  `argument@structured-findings@arg-134` to `argument@structured-findings@arg-137`.
- **Carried by:** "A finding is an enum, one variant per kind, whose text each crate builds from its
  bricks" of the section "Decided design".
- **Closed on:** the argument of L282, which the owner's argument of L266 opened: shape C was not
  more public than shape B, since Rust's `pub` does not make a text part of the consumer interface,
  and under C only the bricks are fields while the rendered text is built in one place per kind;
  then two facts ranked C over B: a variant's text cannot disagree with its kind, and an extension
  can reuse a variant of the checker; Q2 removed the second, and the first still ranks C over B. The session told the owner at L282 that C reverses the
  owner's point of L5 that a finding carries its repair text directly; the owner agreed with the
  shape at L285, and confirmed the table at L567. The placement of the renderer changed after L285,
  from one renderer to each crate rendering its own variants, on the record search's verdict on
  `design@model@cause-words-in-the-resolver`, L564.
- **Reopened after the plan reviews**, on the owner's two questions of L2682: whether the work is
  one variant per check, and whether an extension is expected to match the enum. The session
  answered at L2707: a variant is one kind, shared by every site of a family that raises it, and
  nothing argues for an extension matching the enum; only `argument@structured-findings@arg-97`,
  an extension building a variant, made the variants consumer interface. Q2, put at L2707: can an
  extension build the checker's variants, with the default no: it raises `Custom` only, and the
  family enums are internal. The owner ruled no at L2710, `Custom` only. Internal variants over
  one text per kind for an extension: the session ranked a variant free to change with its check
  above an extension's reuse of the checker's text, which no goal ranks. Arguments
  `argument@structured-findings@arg-142` to `argument@structured-findings@arg-144`.

### A finding's source is optional data: a file or a message, and a region `##structured-provenance`

- **Proposed by:** the owner asked for provenance where it applies, L5, and asked at L213 whether
  anything guarantees that a finding sits on one line, proposing a more general location
  descriptor, itself optional. The shape, `Option<Source>` with `File` or `Message` and a `Region`
  whose columns are optional, is the session's, L259.
- **Final state:** argued, L564: `Option<Source>`, `Region`, optional columns.
- **Arguments:** `argument@structured-findings@arg-8`, `argument@structured-findings@arg-17`,
  `argument@structured-findings@arg-18`, `argument@structured-findings@arg-48`,
  `argument@structured-findings@arg-59` to `argument@structured-findings@arg-64`,
  `argument@structured-findings@arg-127`, `argument@structured-findings@arg-140`.
- **Carried by:** "A finding's source is data: a commit, a file or a message, and a region" of the
  section "Decided design".
- **Closed on:** the argument of L259: a finding's subject can run over several lines, as the
  finding on an HTML comment that never closes in `path@model@src/source/md.rs` does; it can be a
  whole file, a path the tree does not hold, or a commit message, which `commits` today writes into
  the file field as a label; and it can have no place, as when git could not run. A path and one
  line cannot hold every case. The owner gave no word on the shape
  between L259 and L567, where the owner confirmed the table. The commit field of
  `Source::Message`, which lets `commits` fill the commit, was decided at the assembly of this spec.

### A fix is data the finding carries, applied by one applier that admits only the listed kinds `##fix-as-data`

- **Proposed by:** the session, L194, answering the owner's ask of L5 that a finding carry what is
  needed to apply its fix, where possible.
- **Final state:** approved, L564, with three conditions: `Fix` has the variants `Write` and
  `Remove` alone; a `Replace` variant comes with its first producer; reading B of
  `design@check@fix-scope`, under which the applier admits only the kinds that head lists.
- **Arguments:** `argument@structured-findings@arg-3`, `argument@structured-findings@arg-4`,
  `argument@structured-findings@arg-9`, `argument@structured-findings@arg-19` to
  `argument@structured-findings@arg-27`, `argument@structured-findings@arg-125` to
  `argument@structured-findings@arg-127`, `argument@structured-findings@arg-138`,
  `argument@structured-findings@arg-139`.
- **Carried by:** "A fix is data a finding carries, applied by one applier that admits only the
  listed kinds" of the section "Decided design".
- **Ruling:** the owner agreed with the thread at L213. The three conditions came after that word,
  from the record search, and the owner's only word on them is the confirmation of the table at
  L567.

### An extension does not drive the run itself `##extension-drives-the-run`

- **Proposed by:** the owner, L5: an extension calls a function that scans the project, runs the
  checks and returns the model with the findings, adds its own, then calls a function that prints
  them.
- **Final state:** withdrawn by the owner, L213.
- **Arguments:** `argument@structured-findings@arg-28` to `argument@structured-findings@arg-32`,
  `argument@structured-findings@arg-35`, `argument@structured-findings@arg-47`,
  `argument@structured-findings@arg-53`, `argument@structured-findings@arg-54`.
- **Carried by:** "Losing alternatives".
- **Ruling:** the owner withdrew it at L213, judging the hooks the better shape: few extension
  points are needed, and a driver of an extension's own could drift from the checker's. The owner
  confirmed the table at L567.

### Extensions keep their hooks; what the hooks return takes the new types `##hooks-return-values`

- **Proposed by:** the session, L194.
- **Final state:** approved, L564, with two conditions: every new type `cli` re-exports is named in
  `path@cli@tests/public_paths.rs`; the change is a major entry of the changelog, with a Migration
  entry.
- **Arguments:** `argument@structured-findings@arg-28` to `argument@structured-findings@arg-34`,
  `argument@structured-findings@arg-47`, `argument@structured-findings@arg-53`,
  `argument@structured-findings@arg-54`, `argument@structured-findings@arg-129`.
- **Carried by:** "Extensions keep their hooks; what the hooks return takes the new types" of the
  section "Decided design".
- **Ruling:** the owner agreed with the thread at L213, and confirmed the table with its conditions
  at L567.

### The renderer orders the findings by family in run order, then by source `##order-at-render`

- **Proposed by:** the owner allowed an order at print time, L5; the order is the session's, L194.
- **Final state:** argued, L564: the families in the order the run produces them, then by source.
- **Arguments:** `argument@structured-findings@arg-36` to `argument@structured-findings@arg-38`.
- **Carried by:** "The renderer orders the findings by family, then by source" of the section
  "Decided design".
- **Closed on:** the argument of L194: the family first keeps the reason the `agents` findings
  come first today, that a cause is printed above its consequences; the source second makes the
  order independent of how a check iterates. A sort by file and line alone loses the first reason,
  and keeps it today only because `.claude/` sorts early. The owner gave no word on the thread by name; the
  confirmation of the table at L567 is the only one.

### Tests assert on the finding's variant, source and fix, not on printed text `##tests-read-the-list`

- **Proposed by:** the owner, L5: a test asserts on the list of findings, not on a captured
  stdout.
- **Final state:** approved, L564, with one condition: `path@testing@tests/binary.rs` is split for
  the checker's commands.
- **Arguments:** `argument@structured-findings@arg-10`, `argument@structured-findings@arg-11`,
  `argument@structured-findings@arg-39`, `argument@structured-findings@arg-121`.
- **Carried by:** "Tests assert on the variant, the source and the fix" of the section "Decided
  design".
- **Ruling:** the owner agreed with the thread at L213, and confirmed the table with its condition
  at L567.

### The repair texts are internal, though the finding type is consumer interface `##repair-text-internal`

- **Proposed by:** the owner, L5: no target project may rely on the exact repair texts, even where
  the finding type is consumer interface.
- **Final state:** approved, L564, widened to every printed form but the exit codes and the
  verdict line.
- **Arguments:** `argument@structured-findings@arg-10`, `argument@structured-findings@arg-16`,
  `argument@structured-findings@arg-40` to `argument@structured-findings@arg-42`,
  `argument@structured-findings@arg-55`, `argument@structured-findings@arg-81`,
  `argument@structured-findings@arg-82`, `argument@structured-findings@arg-87`.
- **Carried by:** "Printed output is internal, but the exit codes and the verdict line" of the
  section "Decided design".
- **Ruling:** the owner agreed at L213, and called the texts internal on the ground that the
  installed reviewers that read them move with them. The widening to every printed form is the
  session's default of L259, on that ground; the owner's only word on it after L259 is the
  confirmation of the table at L567.

### No suggestion is built beside the fixes `##suggestions-beside-fixes`

- **Proposed by:** the session, L194, as an adjacent question, with the default not to build one.
- **Final state:** parked, L564. Re-entry: the first design that adds a fix needing a choice, such
  as a respelling of the deleted path-quickfixes spec.
- **Arguments:** `argument@structured-findings@arg-4`, `argument@structured-findings@arg-43`,
  `argument@structured-findings@arg-44`.
- **Carried by:** "What the work is", its list of what is outside the work, and "Later
  consequences".
- **Ruling:** no word of the owner on the thread by name; the confirmation of the table at L567 is
  the only one.

### No machine-readable form of the output is built `##json-form`

- **Proposed by:** the session, L194, as an adjacent question, out of scope by default.
- **Final state:** ruled out, L564: the Rust library is the interface.
- **Arguments:** `argument@structured-findings@arg-45`, `argument@structured-findings@arg-46`,
  `argument@structured-findings@arg-57`, `argument@structured-findings@arg-58`,
  `argument@structured-findings@arg-83`.
- **Carried by:** "Losing alternatives", and the harvest row that records it in
  `register@knowledge-architect@rejected`.
- **Ruling:** the owner judged at L213 that such a form serves little or no purpose, since its only
  use would be to reach the checker from another language and the public Rust interface already
  serves a consumer, and preferred to declare the printed texts outside the consumer interface and
  build nothing for a reader that relies on them. The owner confirmed the table at L567.

### The installed reviewers' failure tables leave, in this branch `##reviewer-tables-dropped`

- **Proposed by:** the session, L259, after the owner asked at L213 what the installed reviewers
  do with those tables, and whether they are useful, since no reviewer is sent to a tree that fails
  the checker.
- **Final state:** approved, L564: in this branch; two issues close.
- **Arguments:** `argument@structured-findings@arg-56`, `argument@structured-findings@arg-76` to
  `argument@structured-findings@arg-80`, `argument@structured-findings@arg-85`,
  `argument@structured-findings@arg-86`, `argument@structured-findings@arg-92` to
  `argument@structured-findings@arg-95`.
- **Carried by:** "The reviewers' failure tables leave" of the section "Decided design".
- **Ruling:** the owner agreed at L266, called it the removal of something arguably useless, and
  asked that it go in the branch that writes the plan document of this work; the work became a
  spec at L349, so that branch is this one, and the owner confirmed the table at L567.

### Printed output is internal, but the exit codes and the verdict line `##printed-output-policy`

- **Proposed by:** the session, L259, from the owner's ruling on
  `thread@structured-findings@json-form` at L213.
- **Final state:** argued, L564: `design@knowledge-architect@printed-output-internal-unless-named`
  rewritten with the argument of L564; the sentences of six heads that name a printed form
  repaired; no new row in `design@knowledge-architect@versioning-policy`, which L259 had proposed.
- **Arguments:** `argument@structured-findings@arg-55`, `argument@structured-findings@arg-57`,
  `argument@structured-findings@arg-58`, `argument@structured-findings@arg-81` to
  `argument@structured-findings@arg-84`, `argument@structured-findings@arg-128`,
  `argument@structured-findings@arg-130`.
- **Carried by:** "Printed output is internal, but the exit codes and the verdict line" of the
  section "Decided design", and the table of the section "What is already decided".
- **Closed on:** the argument of L564, on the owner's premise of L213: the installed text and the
  binary ship in one version, so no project relies on a printed form apart from the text that
  reads it, which defeats the head's argument from `goal@agents-get-a-complete-workflow`. No new
  row of the versioning policy is needed, since that head already leaves out a change no consuming
  project meets. The owner confirmed the table at
  L567.

### The work is one spec on one branch, its stages as commits `##work-shape`

- **Proposed by:** the session expected a milestone at L194, and named the choice between one
  large slice and a temporary `Custom` at L282; the order of the stages, the architecture, then
  every finding as `Custom`, then the variants by batches, is the owner's, L285.
- **Final state:** settled at L567: one spec, one branch; a move of the code of `commits` first;
  the conforming steps. The move landed on the main branch before the work began, with the slice of
  the history milestone that rebuilt the module of `commits`, so the spec's step 1 holds no commit.
- **Arguments:** `argument@structured-findings@arg-12`, `argument@structured-findings@arg-104`,
  `argument@structured-findings@arg-105`, `argument@structured-findings@arg-107` to
  `argument@structured-findings@arg-115`, `argument@structured-findings@arg-119` to
  `argument@structured-findings@arg-123`, `argument@structured-findings@arg-133`,
  `argument@structured-findings@arg-134`, `argument@structured-findings@arg-141`.
- **Carried by:** "Implementation sequence" and "Order rationale".
- **Ruling:** the owner offered at L285 to waive `skill@knowledge-architect-development@incompleteness-recorded`
  for the migration, or to do the work as one slice, judging one slice doable. The session declined
  to record a waiver at L349, since `Custom` as a transitional carriage adds no guard, and the owner
  did not contest it. Q1, put at L564: whether the one branch fits within a day or two of sessions,
  per `principle@branch-spans-one-session`, with the default of one branch. The owner answered at
  L567 that the work is expected to take one day at the usual pace of agents, within the 30 days the
  transcripts are kept, and confirmed the table.

## Arguments

### The check pass should be a pure function with no side effects `##arg-1`

- transcript 1, L5
- given by: the owner
- threads: `thread@structured-findings@findings-rendered-once`
- key words: the owner stated as the goal that the check pass be a pure function, without side effects.

### A finding should carry its repair text, since the exact repair often needs context `##arg-2`

- transcript 1, L5
- given by: the owner
- threads: `thread@structured-findings@finding-kind`, `thread@structured-findings@finding-shape`
- note: the repair carried at the site; reversed under shape C at L282.
- key words: the owner asked that a finding carry the repair message to print directly, not one computed in a later step, because the exact repair often needs information from its context.

### Quick fixes should be applied in a later step, so a finding carries what applying it needs `##arg-3`

- transcript 1, L5
- given by: the owner
- threads: `thread@structured-findings@fix-as-data`
- key words: the owner asked that quick fixes be applied in a later step, if that is not already the case, so that findings carry what is needed to apply them, where possible.

### Path quick fixes are on hold, not ruled out, and extensions may want their own quick fixes `##arg-4`

- transcript 1, L5
- given by: the owner
- threads: `thread@structured-findings@fix-as-data`, `thread@structured-findings@suggestions-beside-fixes`
- key words: the owner reported a past path-quickfixes spec, put on hold and removed from the tree for its migration cost when plan structures changed, but not yet fully ruled out; the owner added that extensions might also want to define their own quick fixes.

### The checks are already pure `##arg-5`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@findings-rendered-once`
- key words: "**The checks are pure.** `check::run` returns `Report { … }`, and the module doc says "Each is a pure function from the model to findings". No print site exists in `model` or in the check passes."

### The commands are not pure `##arg-6`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@findings-rendered-once`
- key words: "**The commands are not pure.** All printing and exit choices sit in `path@check@src/commands/`"

### A finding's kind is inferred from its text, so a rewording silently changes a summary `##arg-7`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@finding-kind` (later `thread@structured-findings@finding-shape`)
- key words: "`is_generated_finding` (`generated.rs:110`) works out a finding's kind by comparing `what` with four string constants. Rewording one of them would silently change the summary `commits` prints about repeated generated files."

### The file field is not always a path `##arg-8`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@structured-provenance`
- key words: "`commits` overwrites `file` with a label, `"commit abc1234: docs/x.md"` (`history.rs:1292`), so `file` is not always a path."

### The generated check throws away the expected text it holds `##arg-9`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@fix-as-data`
- key words: "The `generated` check holds the expected text and throws it away; it keeps only `what` and `action`."

### Extension tests already compare locations and leave the wording out `##arg-10`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@tests-read-the-list`, `thread@structured-findings@repair-text-internal`
- key words: "Extension tests already compare sets of `(file, line)` … It also says "the wording of a finding is left out"."

### Many tests read printed text, which sizes the migration `##arg-11`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@tests-read-the-list`
- note: the size of the migration.
- key words: "the `PLANTED` table holds about 95 prefixes of `location  what`;" / "`binary.rs` makes 409 `contains(` calls on captured stdout; not all of them are about findings."

### The work cannot be bounded, since thaum must adapt and the contract changes `##arg-12`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@work-shape`
- key words: "By the test of bounded work, it cannot be bounded: thaum would have to adapt, and the contract changes."

### Rendering findings once closes the issue for every checking command `##arg-13`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@findings-rendered-once`
- key words: "This closes the issue above for `check`, `check --staged`, `check --fix`, `index` and `commits`."

### The risk that kept printing in the commands goes away once fixes are data `##arg-14`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@findings-rendered-once`
- note: defeats the argument of `a-typed-command-prints-and-returns-its-code` (now `design@knowledge-architect@a-typed-command-returns-its-outcome`).
- key words: "That head's argument was the risk of rewriting the print sites inside a write loop. The risk goes away if the fixes become data, applied first and listed afterwards (#fix-as-data)."

### A closed enum of kinds would stop an extension from adding its own `##arg-15`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@finding-kind`
- note: against a closed enum.
- key words: "A closed enum is the nearest rival, and it loses: an extension could not add a variant without a change to knowledge-architect, against `goal@projects-add-their-own-checks`."

### The kind's ids become interface, and the text does not `##arg-16`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@finding-kind`, `thread@structured-findings@repair-text-internal`
- key words: "The pair of ids becomes interface, so renaming one is a changelog entry. This is the part that may be relied on, where the text may not."

### A fix that edits inside a line needs the column span `##arg-17`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@structured-provenance`
- note: the column span.
- key words: "Any fix that edits text inside a line needs it, and so would an editor that underlines the span."

### That the scanner knows each span's column is assumed, not checked `##arg-18`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@structured-provenance`
- note: a premise, unmeasured.
- key words: "*Assumed, not yet checked:* that the scanner knows each span's column."

### The applier enforces the safe-fix scope, whoever produced the fix `##arg-19`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@fix-as-data`
- key words: "The applier refuses any fix whose path is in neither the installer's namespace nor the generated list. That holds whoever produced the fix, an extension included, so the safe-fix test lives in the applier and not in each check."

### A Replace fix in the type opens the way to path quick fixes `##arg-20`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@fix-as-data`
- key words: "**`Replace` is the door to path-quickfixes.** It sits in the type, and the applier refuses it until `principle@safe-fix-definition` is changed."

### Fixes as data remove the duplicated judgement `##arg-21`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@fix-as-data`
- key words: "**It removes the duplication.** `agents::repairs` and `is_generated_finding` go." The fact behind it: "`agents::repairs` works out again the judgement the `agents` check already made."

### A fix as a trait object cannot be compared in a test `##arg-22`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@fix-as-data`
- note: against rival 1, a fix as a trait object.
- key words: "It is not `Eq`, so a test cannot compare it."

### The applier cannot check what opaque fix code will write `##arg-23`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@fix-as-data`
- note: against rival 1.
- key words: "The applier cannot check what opaque code will write."

### Opaque fixes on one file cannot be found to conflict `##arg-24`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@fix-as-data`
- note: against rival 1.
- key words: "Two fixes on one file cannot be found to conflict."

### Computing fixes separately keeps the duplicated judgement `##arg-25`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@fix-as-data`
- note: against rival 2, today's separate computation.
- key words: "It keeps the duplicated judgement"

### With a separate computation, a reader cannot see which findings are fixable `##arg-26`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@fix-as-data`
- note: against rival 2.
- key words: "a reader cannot see which findings are fixable."

### A run stopped at phase 2 would repair nothing, a small cost that changes a head `##arg-27`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@fix-as-data`
- note: a cost; changes `design@check@fixes-after-a-full-check`.
- key words: "So a run stopped at phase 2 would repair nothing, and you would fix the phase-2 finding first, then run `--fix` again. I judge that cost small, but it changes a recorded head."

### An extension's manifest tables must be claimed before the manifest is judged `##arg-28`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@extension-drives-the-run` (against), `thread@structured-findings@hooks-return-values` (for)
- key words: "its manifest tables must be claimed before the manifest is judged, or each one is refused as a table nobody claims"

### An extension's declared and generated paths must be known before the walk `##arg-29`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@extension-drives-the-run` (against), `thread@structured-findings@hooks-return-values`
- key words: "its declared paths are asserted, and its generated files are kept out of the walk, so both must be known before the walk"

### An extension driving the run would have to run the commit loop itself `##arg-30`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@extension-drives-the-run` (against), `thread@structured-findings@hooks-return-values`
- key words: "each commit's tree and message is judged with the extension, so the extension would have to run the commit loop itself"

### An extension is handed a snapshot and writes its generated files `##arg-31`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@extension-drives-the-run` (against), `thread@structured-findings@hooks-return-values`
- key words: "it is handed a snapshot, and it writes its generated files"

### The hooks give the extension binary every other command at no cost `##arg-32`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@extension-drives-the-run` (against), `thread@structured-findings@hooks-return-values`
- key words: "gives the extension binary every other command (`show`, `issues`, `worktree`…) at no cost"

### A pure pass and a list tests read are met without inverting control `##arg-33`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@hooks-return-values`
- key words: "What you want from it, a pure pass and a list that tests read, is met by #findings-rendered-once and #tests-read-the-list without inverting control."

### The extension's check hook is already a plain function over the model `##arg-34`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@hooks-return-values`
- key words: "`Prepared::check(&Model, &Manifest, &Inputs) -> ExtensionReport` is already "a plain function over the model in memory"."

### An extension driving the run would serve check alone and narrow what thaum has `##arg-35`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@extension-drives-the-run`
- note: a cost.
- key words: "**Your shape stands only if** extensions are meant to serve `check` alone, giving up `commits` and `index` for their own subjects. That would narrow what thaum has today."

### Ordering by family first keeps a cause printed above its consequences `##arg-36`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@order-at-render`
- note: the family first; the code's own comment, quoted earlier in the same message: "a stale install explains a reference finding below it".
- key words: "it keeps the reason `agents` comes first, that the cause is printed above its consequences."

### Ordering by location second makes the order independent of iteration `##arg-37`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@order-at-render`
- note: the location second.
- key words: "it makes the order independent of how a check happens to iterate."

### A pure sort by file and line keeps the cause first only by accident `##arg-38`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@order-at-render`
- note: against a pure sort by file and line.
- key words: "It loses that reason, and it keeps it only by accident, because `.claude/` sorts early."

### A small set of binary tests keeps the printed shape `##arg-39`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@tests-read-the-list`
- key words: "A small set of binary tests keeps the printed shape, which `design@knowledge-architect@printed-output-internal-unless-named` names as interface."

### No tool relies on the repair text, so it is no ask `##arg-40`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@repair-text-internal`
- note: it is no ask.
- key words: "`principle@ask-by-reliance` defines an ask as a property a tool relies on. Here no tool relies on anything."

### The printed-output head names some words of a finding as interface `##arg-41`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@repair-text-internal`
- note: a conflict.
- key words: "The printed-output head names *some* words of a finding as interface: the fragments that the failure tables of the routing reviewer and the standing-state reviewer quote."

### Those fragments are read by text of the same version, and listed for the changelog `##arg-42`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@repair-text-internal`
- note: the session's reading.
- key words: "They are read by installed text that ships with the same version, so a project does not pin them. The head lists them so that a change to one gets a changelog entry."

### rustc tags each suggestion with an applicability `##arg-43`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@suggestions-beside-fixes`
- note: prior art.
- key words: "rustc tags each suggestion with an `Applicability` (`MachineApplicable`, `MaybeIncorrect`, …)."

### A suggestion field would have no consumer today `##arg-44`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@suggestions-beside-fixes`
- note: against building it.
- key words: "it is a second field nobody consumes today."

### Structured findings make a JSON form cheap `##arg-45`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@json-form`
- key words: "structured findings make a `--json` form cheap."

### Whether to offer a JSON form stays with its issue `##arg-46`

- transcript 1, L194
- given by: the session
- threads: `thread@structured-findings@json-form`
- note: out of scope.
- key words: "Whether to offer one is `command-output-is-not-declared-a-contract`, and it stays there."

### thaum uses every hook that an extension-driven run would move out `##arg-47`

- transcript 1, L210
- given by: the session
- threads: `thread@structured-findings@extension-drives-the-run` (against), `thread@structured-findings@hooks-return-values`
- note: measured in thaum: the hooks `tables` l.95, `resolve` l.103, `check_message` l.506, `generated` l.518 of `path@elsewhere@thaum/tools/rules-corpus/citations/src/rules_extension.rs`.
- key words: "thaum uses every hook that your flow would move outside the run." / "So the flow where the extension calls the scan and then adds its findings would take three things from thaum:" / "its phase-1 refusal;" / "its judgement of commit messages;" / "its generated rule index."

### Nothing guarantees a finding sits on one line, so a general, optional source location fits `##arg-48`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@structured-provenance`
- key words: the owner asked what guarantees that a finding sits on one line, proposed considering a more general source-location descriptor, and held that the descriptor itself should be optional, in the owner's opinion.

### A finding as an enum, rather than a string kind, may ease quick fixes and rendering `##arg-49`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@finding-kind` (against), `thread@structured-findings@finding-shape` (for the enum)
- key words: the owner proposed the enum in place of a kind given as a string, granted it might be a bigger change, and judged it would make quick fixes easier overall, and maybe rendering too.

### Extensions use an existing variant where it fits, or a generic Custom one `##arg-50`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@finding-shape`
- key words: the owner proposed that an extension use an existing kind when it fits, or else the generic `Custom` variant, which can hold more flexible information.

### The enum shape wins on long-term correctness and extensibility `##arg-51`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@finding-shape`
- key words: the owner judged that this design wins at least on long-term correctness and extensibility.

### The enum shape is a bigger refactor `##arg-52`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@finding-shape`
- note: a cost.
- key words: the owner granted that it is a bigger refactor.

### Many extension points are not needed `##arg-53`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@hooks-return-values`, `thread@structured-findings@extension-drives-the-run` (withdrawn)
- key words: the owner said there is no need for many extension points.

### Keeping the driver in the checker is better for extensions' correctness, since their own driver could drift `##arg-54`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@hooks-return-values`, `thread@structured-findings@extension-drives-the-run` (withdrawn)
- key words: the owner judged it better for the correctness of extensions, since a driver of their own could drift from the checker's.

### The installed reviewers move with the texts, so the repair texts are internal `##arg-55`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@repair-text-internal`, `thread@structured-findings@printed-output-policy`
- note: restated by the session at L259 for every form the installed text reads, and at L564 against the printed-output head's argument from `goal@agents-get-a-complete-workflow`.
- key words: the owner reasoned that the installed reviewers move with the texts they read, so this interface is internal, not one consumers rely on, and would call the texts internal.

### Reviewers never meet a tree that fails the checker, so they need not act on its findings `##arg-56`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@reviewer-tables-dropped`
- note: a premise, checked by the session at L259 and L282.
- key words: the owner reported that reviewers are never sent to a tree that does not pass the checker, and did not see why they would need to act on such findings, nor, in general, on anything the project's gates detect mechanically.

### A JSON form would only serve other languages, and the Rust interface already covers it `##arg-57`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@json-form`, `thread@structured-findings@printed-output-policy`
- key words: the owner saw little reason to ship a mechanical interface for other programming languages, judged that to be its only purpose, and noted that the public Rust interface already holds all of it.

### The printed texts are better declared outside the consumer interface, with nothing built for reliance on them `##arg-58`

- transcript 1, L213
- given by: the owner
- threads: `thread@structured-findings@json-form`, `thread@structured-findings@printed-output-policy`
- key words: the owner reported having raised the JSON idea to ease the strain of the printed repair texts being public interface, and judged it better to define the printed texts as outside the consumer interface and build nothing for anyone relying on them.

### A finding can span several lines, as the unclosed HTML comment does `##arg-59`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@structured-provenance`
- note: a region over several lines.
- key words: "The HTML-comment finding (`path@model@src/source/md.rs`, line 50) says "an HTML comment opens at line {line} and never closes, so the rest of this file is parked". Its subject runs from that line to the end of the file, but `Finding` can hold only one line."

### A finding can concern a whole file `##arg-60`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@structured-provenance`
- note: a whole file.
- key words: "`line: None` covers a stale generated file or a missing installed file."

### A finding can name a file that does not exist `##arg-61`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@structured-provenance`
- note: a file that does not exist.
- key words: "A missing register home names a path that is not in the tree."

### A finding can sit in a commit message `##arg-62`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@structured-provenance`
- note: a commit message; `argument@structured-findings@arg-8` is the same fact for `file`.
- key words: "**A commit message**, under `commits`, which today is written into `file` as a label."

### The scanner works in byte offsets, but whether a column reaches the check is unmeasured `##arg-63`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@structured-provenance`
- note: the column.
- key words: "The scanner already works in byte offsets inside a line (`scan.rs:264`, `:367`). *Not yet measured:* whether a reference keeps its column all the way to the check that reports it."

### A finding can have no place at all `##arg-64`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@structured-provenance`
- note: `Source` is `None`.
- key words: "**`Source` is `None`** when a finding has no place, for example when git could not be run."

### A string id can be renamed silently, where an enum makes it a compile error `##arg-65`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-kind` (defeated), `thread@structured-findings@finding-shape`
- key words: "a string id can be renamed silently. `is_generated_finding` already shows this happening with message text. An enum makes a rename a compile error."

### For quick fixes, the enum of findings gains nothing over a kind enum `##arg-66`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: quick fixes, no gain for C.
- key words: "`Fix` is data (#fix-as-data), so the applier reads `fix` and never the kind" / "no gain over B here"

### The payload a fix needs is added per variant under B, present from the start under C `##arg-67`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: the payload a fix needs.
- key words: "added to *that* variant when its consumer arrives" / "present on every variant from the start"

### Under C, every piece of context a repair names must become a field `##arg-68`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: repair text; for B, a cost of C. Restated at L282 as a consequence of C: "every piece of context a repair names must become a field of its variant".
- key words: "built at render, so every piece of context the repair names must become a field"

### Under C, every field of every variant becomes consumer interface `##arg-69`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: what becomes consumer interface.
- key words: "additionally, every field of every variant: reshaping the context of one message, such as adding the list of anchors that would resolve, breaks the interface"

### B renders with one uniform function, C with one arm per variant `##arg-70`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: rendering.
- key words: "one uniform function: location, `what`, `action`" / "one render arm per variant"

### B costs one tag per site, C one variant and one render arm per distinct finding `##arg-71`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: size.
- key words: "one tag at each site" / "one variant with its fields, and one render arm, per distinct finding"

### The refactor touches at most 194 construction sites `##arg-72`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: the size of the refactor, measured.
- key words: "**Construction sites**: 194 in `check` and `model` together, in 20 files, measured with `grep -rnE 'Finding::(at|in_file|of_a_listed_name)\(|Finding \{'`. That is an upper bound, since it counts the unit tests inside those files."

### thaum's 32 sites stay Custom under either shape `##arg-73`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- key words: "**thaum**: 32 sites, which stay `Custom` under either shape."

### C makes the inputs of the internal text into interface `##arg-74`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: against C; withdrawn at L282.
- key words: "It conflicts with #repair-text-internal. You ruled that a finding's text is internal. Under C, the data the text is built from becomes public fields, so the text's *inputs* become interface in place of the text itself."

### B keeps the ruling on internal text and grows toward C one variant at a time `##arg-75`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: for B.
- key words: "B keeps that ruling, and it grows toward C one variant at a time: a variant gains fields only when some consumer, such as a quick fix or a suggestion, reads them."

### The reviewer reads the counts for a trend, so they stay `##arg-76`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@reviewer-tables-dropped`
- note: keep the counts.
- key words: "It reads the counts for a trend: "a defined count that grows while the reference count does not is an anchor nobody cites"."

### Here, the per-commit gate means the reviewer tables are never used `##arg-77`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@reviewer-tables-dropped`
- note: the owner's premise, here.
- key words: "**Here**, a reviewer's slot is a pushed commit. A commit is pushed only after `cargo klarch commits` passes on it, and `commits` fails any commit whose tree carries a finding. So the tables are never used here."

### In an adopting project, a reviewer can meet a failing tree `##arg-78`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@reviewer-tables-dropped`
- note: the owner's premise, in an adopting project.
- key words: "**In an adopting project**, the per-commit gate is only recommended (`primer@branch-commits`: "Where the project's gates run…"). I also found no sentence in `skill@knowledge-architect-review` requiring that the tree pass the checker before dispatch. A reviewer there *can* meet a failing tree."

### Each table row restates the finding's own action, a statement no act needs `##arg-79`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@reviewer-tables-dropped`
- key words: "Even on a failing tree, each table row restates what the finding's own `action` already says, per `principle@finding-names-the-repair`. That is a statement no act needs."

### Dropping the tables would close the issue about their fragments `##arg-80`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@reviewer-tables-dropped`
- key words: "It would also close `some-failure-table-fragments-miss-a-source-form-of-their-finding`, whose subject is those tables."

### Every printed form listed because the installed text reads it moves with the pinned version `##arg-81`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@repair-text-internal`, `thread@structured-findings@printed-output-policy`
- note: widens `argument@structured-findings@arg-55`.
- key words: "Every form in the printed-output head that it lists *because the installed text reads it* moves in lockstep with the pinned version too"

### Reworded output that changes what agents do still owes a changelog entry, under another row `##arg-82`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@repair-text-internal`, `thread@structured-findings@printed-output-policy`
- note: the consequence; restated at L564.
- key words: "When reworded output changes what agents do in a target project, that still needs a changelog entry. It is no longer owed because the output is interface. It is owed under the "will see agents do differently" row of the changelog, which a skill change already takes, per `design@knowledge-architect@skill-change-is-a-patch`."

### The ruling answers the issue's question of which data gets a stable form `##arg-83`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@printed-output-policy`, `thread@structured-findings@json-form`
- key words: "Your ruling does not just drop the issue. It answers the question the issue asks: which data gets a stable form."

### A returned outcome can carry the checker-source list a consumer cannot observe today `##arg-84`

- transcript 1, L259
- given by: the session
- threads: `thread@structured-findings@findings-rendered-once`, `thread@structured-findings@printed-output-policy`
- key words: "A consumer could not observe the checker-source directories its binary passes, because `cli::run` returns only an exit code. Once the run returns an outcome value, that list can be a field of it."

### Dropping the tables is a removal of something arguably useless, bundled in the milestone's branch `##arg-85`

- transcript 1, L266
- given by: the owner
- threads: `thread@structured-findings@reviewer-tables-dropped`
- note: bundling.
- key words: the owner judged it only the removal of something arguably useless, and would bundle it in the branch that writes the plan for this work.

### The owner believed the installed instructions already run the gates before a merge, and never saw an agent skip them `##arg-86`

- transcript 1, L266
- given by: the owner
- threads: `thread@structured-findings@reviewer-tables-dropped`
- note: a fact the owner reports.
- key words: the owner reported believing that running the gates before a merge was already part of the installed instructions, and never having seen, in practice, an agent fail to do it.

### In both shapes the text is public in the Rust sense, which does not make it consumer interface `##arg-87`

- transcript 1, L266
- given by: the owner
- threads: `thread@structured-findings@finding-shape`, `thread@structured-findings@repair-text-internal`
- note: defeats `argument@structured-findings@arg-74`; the session adopted it at L282: "In both shapes the text, or its parts, are `pub` fields. Which of them is consumer interface is something we state either way, and the Rust visibility does not decide it."
- key words: the owner pointed out that in both shapes the text itself is a public member in the Rust sense, and that this does not mean it enters the public interface.

### Under C less is public: only the parts, not the assembled text `##arg-88`

- transcript 1, L266
- given by: the owner
- threads: `thread@structured-findings@finding-shape`
- key words: the owner argued that in shape C less is public: only the parts become public, and the rendered text is assembled from them and is not.

### C wins on long-term correctness, since the checker fills only parts the renderer assembles per kind `##arg-89`

- transcript 1, L266
- given by: the owner
- threads: `thread@structured-findings@finding-shape`
- key words: the owner still judged shape C to win over shape B for long-term correctness, because the checker only fills the parts of a finding that the renderer assembles for each kind of finding.

### C means less duplicated and less scattered code `##arg-90`

- transcript 1, L266
- given by: the owner
- threads: `thread@structured-findings@finding-shape`
- key words: the owner judged it, in the owner's opinion, less duplicated and less decentralized code overall.

### C probably costs some flexibility in messages `##arg-91`

- transcript 1, L266
- given by: the owner
- threads: `thread@structured-findings@finding-shape`
- note: a cost; cited by the session at L282.
- key words: the owner granted a cost of some flexibility in messages, as probable, not certain.

### Reviewers are asked to run the checker `##arg-92`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@reviewer-tables-dropped`
- note: checks `argument@structured-findings@arg-86`.
- key words: "Yes, they are asked to run it." / "`agent@knowledge-architect-routing-reviewer`: "```cargo klarch check```" … "Your checks are `references` and `registers`"."

### Three installed instructions already cover the gates `##arg-93`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@reviewer-tables-dropped`
- note: checks `argument@structured-findings@arg-86`; the three are `primer@checker-model`, `skill@knowledge-architect-development@development-gate` and `skill@knowledge-architect-setup@setup-gates`.
- key words: "Your recollection of the installed text mostly holds. Three instructions already cover the gates"

### The review skill itself says nothing about gates `##arg-94`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@reviewer-tables-dropped`
- note: the gap.
- key words: "**The one gap:** `skill@knowledge-architect-review` itself says nothing about gates. A branch of documents only, which never loads the development skill, relies on the primer's check before each commit."

### The tables catch nothing the gates miss `##arg-95`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@reviewer-tables-dropped`
- key words: "a reviewer meets a failing tree only after a slip, and the merge verdict catches that slip anyway. So the tables catch nothing the gates miss"

### Under C, a kind cannot disagree with its text `##arg-96`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: for C.
- key words: "**A kind cannot disagree with its text.** Under B, a site can tag `Kind::DanglingReference` and write any text. Under C, the renderer builds the text from the variant, so every finding of one kind prints the same repair."

### Under C, an extension reuses a kind and gets the checker's text `##arg-97`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: for C.
- key words: "**An extension can reuse a kind cleanly.** Under B, an extension that reuses `DanglingReference` writes its own text, so one kind prints two repairs. Under C, it fills the variant's fields and gets check's text."

### Only the size of the refactor argues for B, and a cost ranks nothing `##arg-98`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: the size of the refactor ranks nothing.
- key words: "Nothing argues for B now except the size of the refactor, and that is a cost: it ranks nothing."

### The declared command and the judged tree go to render once `##arg-99`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: the render context.
- key words: "The project's declared command (`klarch` against `cargo klarch`, `Manifest::command`) and the tree being judged (working tree or staged, `Judged`) are the same for the whole run. They go to `render` once, so no variant repeats them"

### model cannot name check's variants, so the findings split by crate `##arg-100`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: the split by crate.
- key words: "`Finding` lives in `model` today. Phases 1–3 are `model`'s and phase 4 is `check`'s, and `model` cannot name `check`'s variants."

### Custom sits in model, since an extension's phase-1 complaints are reported there `##arg-101`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: `Custom` in `model`.
- key words: "`Custom` sits in `model` because an extension's phase-1 complaints (`Resolution.complaints`) are reported in phase 1."

### Only three crates name Finding today `##arg-102`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: measured.
- key words: "Measured: only `model`, `check` and `cli` name `Finding` today: 11, 14 and 1 files."

### The checker's own findings never use Custom, or the guarantee leaks `##arg-103`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: no `Custom` from the checker.
- key words: "**Check's own findings never use `Custom`.** Otherwise the guarantee leaks."

### The 194 sites cannot all convert in one slice, so unconverted families would ride on Custom `##arg-104`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`, `thread@structured-findings@work-shape`
- note: the migration.
- key words: "The migration problem: the 194 sites cannot all be converted in one slice, and between slices the unconverted families would have to ride on `Custom`."

### The development skill forbids a transitional variant `##arg-105`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`, `thread@structured-findings@work-shape`
- note: withdrawn at L349.
- key words: "`skill@knowledge-architect-development@incompleteness-recorded` forbids encoding unfinished work in the code, so a transitional variant is excluded."

### A repair that depends on its cause puts the cause in the variant `##arg-106`

- transcript 1, L282
- given by: the session
- threads: `thread@structured-findings@finding-shape`
- note: repairs that depend on the cause.
- key words: "Where a repair depends on which cause holds, per `principle@finding-names-the-repair`, the variant carries the cause as a field, or splits into one variant per cause."

### Setting aside the rule on recorded incompleteness once can be considered for the migration `##arg-107`

- transcript 1, L285
- given by: the owner
- threads: `thread@structured-findings@work-shape`
- key words: the owner said that setting aside `skill@knowledge-architect-development@incompleteness-recorded` this one time can be considered for the migration.

### The work should be doable as a single slice `##arg-108`

- transcript 1, L285
- given by: the owner
- threads: `thread@structured-findings@work-shape`
- key words: the owner judged the work very doable as a single slice.

### The new shape is simpler to test and review as independent parts `##arg-109`

- transcript 1, L285
- given by: the owner
- threads: `thread@structured-findings@work-shape`, `thread@structured-findings@finding-shape`
- key words: the owner judged, in the owner's opinion, that the work moves toward a shape simpler to test and review as its independent parts than the current code.

### The sequence needs no design session between its stages, so it is a spec `##arg-110`

- transcript 1, L349
- given by: the session
- threads: `thread@structured-findings@work-shape`
- note: a spec, not a milestone.
- key words: "Your sequence needs no design session between its stages, so it is a spec, and the three stages become the order of commits in the one branch"

### The work changes no verdict, so nothing has to go in the first commit `##arg-111`

- transcript 1, L349
- given by: the session
- threads: `thread@structured-findings@work-shape`
- note: the per-commit gate.
- key words: "This work is meant to change no verdict: the same findings over the same tree, typed differently. A tree that passes before passes after, so nothing has to go in the first commit."

### Custom is a real variant that extensions keep using `##arg-112`

- transcript 1, L349
- given by: the session
- threads: `thread@structured-findings@work-shape`, `thread@structured-findings@finding-shape`
- note: no waiver of `skill@knowledge-architect-development@incompleteness-recorded`.
- key words: "`Custom` is a real variant, which extensions use for good."

### Nothing in the code marks a family as not yet converted `##arg-113`

- transcript 1, L349
- given by: the session
- threads: `thread@structured-findings@work-shape`
- note: no waiver.
- key words: "Nothing in the code marks a family as not yet converted."

### The rule that the checker raises no Custom is not in force until stage 4 `##arg-114`

- transcript 1, L349
- given by: the session
- threads: `thread@structured-findings@work-shape`
- note: no waiver.
- key words: "The rule "the checker raises no `Custom`" is simply not in force until stage 4."

### The rule and its test are stated only in stage 4, so no false statement is written `##arg-115`

- transcript 1, L349
- given by: the session
- threads: `thread@structured-findings@work-shape`
- note: no waiver.
- key words: "The only way to break the section would be to state that rule before it holds, for example in a doc comment written in stage 1. That falls under its last sentence: "A statement in code that is false … is corrected". So the spec puts that sentence and its test in stage 4, and nowhere earlier."

### Shape C is already in the code, so each crate renders its own variants `##arg-116`

- transcript 1, L489
- given by: the session, relaying the code-split scout's report
- threads: `thread@structured-findings@finding-shape`
- note: each crate renders its own variants.
- key words: "**1. Shape C is already in the code, and that rules out putting the renderer in `cli`.**" / "So each crate should render its own variants, as `model` already does for `Cause`."

### A renderer in cli would create a dependency cycle `##arg-117`

- transcript 1, L489
- given by: the session, relaying the code-split scout's report
- threads: `thread@structured-findings@finding-shape`
- note: against a renderer in `cli`.
- key words: "`cli` cannot hold variant texts: `query` and `model` render causes, and `cli` depends on both (`path@cli@Cargo.toml`, lines 35 and 37). Moving those texts into `cli` would create a dependency cycle."

### Three more places read a finding's text, and the variants replace two of them `##arg-118`

- transcript 1, L489
- given by: the session, relaying the code-split scout's report
- threads: `thread@structured-findings@finding-shape`
- note: three more readers of a finding's text.
- key words: "**2. Three more places read the text of a finding, besides `is_generated_finding`.**" / "The variant types replace the first two."

### Six split issues name this discussion as their re-entry point `##arg-119`

- transcript 1, L489
- given by: the session, relaying the code-split scout's report
- threads: `thread@structured-findings@work-shape`
- note: split issues.
- key words: "Six of them already have an open issue … Each of those issues names as its re-entry point "the design discussion or the planning of the next work that changes the code" of its file, which is this discussion."

### The work rewrites one half of the history commands file `##arg-120`

- transcript 1, L489
- given by: the session, relaying the code-split scout's report
- threads: `thread@structured-findings@work-shape`
- note: a split the work causes; restated at L564 for the move of `commits`.
- key words: "`commands/history.rs`: the work rewrites its `commits` half and leaves its snapshot half alone."

### The binary tests split between typed comparisons and printed-output tests `##arg-121`

- transcript 1, L489
- given by: the session, relaying the code-split scout's report
- threads: `thread@structured-findings@tests-read-the-list`, `thread@structured-findings@work-shape`
- note: a split the work causes.
- key words: "`binary.rs`: 226 runs of the checker's commands move to typed comparisons, while 60 runs of the query commands stay as printed-output tests."

### A long branch can lose its early transcripts before the review reads them `##arg-122`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@work-shape`
- note: Q1.
- key words: "`principle@branch-spans-one-session` holds the review before a merge to "a branch worked in one session, or a few within a day or two". The harness deletes a transcript after 30 days by default, and a longer branch can lose its early sessions before the transcript review reads them."

### The work is large: the variants cover 194 construction sites `##arg-123`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@work-shape`
- note: Q1, the work is large.
- key words: "the variants, over 194 construction sites;"

### A renderer in check would bring back a rejected design for cause words `##arg-124`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@finding-shape`
- note: `design@model@cause-words-in-the-resolver`.
- key words: "The head keeps a cause's words in `model` "so a tool that links no check prints them" (`show`, a writer's refusal). A renderer in `check` would bring back the rejected design."

### Reading A of the fix scope would loosen the rule that each kind is added on purpose `##arg-125`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@fix-as-data`
- note: reading B of `design@check@fix-scope`.
- key words: "Reading A, under which any fix that passes the safe-fix test is applied, would loosen your rule that each kind is "a member added on purpose". So I do not take it; you can widen the list."

### No finding would produce a Replace fix in this work `##arg-126`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@fix-as-data`
- note: `Fix::Replace` leaves the draft.
- key words: "No finding would produce it in this work."

### A variant is added with its first producer, and the open source shape leaves room `##arg-127`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@fix-as-data`, `thread@structured-findings@structured-provenance`
- key words: "The variant is added together with its first producer, and the open `Source`/`Region` shape already leaves room for it."

### The versioning policy needs no new row for internal printed text `##arg-128`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@printed-output-policy`
- note: no new row in the versioning policy.
- key words: "The head already says that a change no consuming project meets is outside its table, and internal printed text is such a change."

### Retyping Finding and the hooks' returns breaks the library API and owes a Migration entry `##arg-129`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@hooks-return-values`, `thread@structured-findings@finding-shape`
- note: a major entry.
- key words: "retyping `Finding` and the hooks' return types breaks the library API. Under 0.x that bumps the second number, and it gets a Migration entry for extensions such as thaum."

### No project relies on a printed form apart from the text that reads it `##arg-130`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@printed-output-policy`
- note: the head's argument from `goal@agents-get-a-complete-workflow` defeated, by `argument@structured-findings@arg-55`; what the goal still needs is `argument@structured-findings@arg-82`.
- key words: "Your premise defeats it: the installed text and the binary ship in one version, so no project relies on a form apart from the text that reads it."

### The head on typed commands printing is reversed without a further word of the owner `##arg-131`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@findings-rendered-once`
- note: `a-typed-command-prints-and-returns-its-code` (now `design@knowledge-architect@a-typed-command-returns-its-outcome`) reversed without the owner's further word.
- key words: "Its record is the session's ranking in the weak form, and your wish for returned data is an argument it does not hold, so the reversal needs no further word from you."

### create calls check's render, so it keeps its macro over check's writer `##arg-132`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@findings-rendered-once`
- note: `design@knowledge-architect@a-copy-of-the-writer-per-crate`.
- key words: "`create`, which ends as `check --fix` does, calls `check`'s `render`, so it keeps its macro over `check`'s writer."

### The work keeps every text and effect byte for byte, so it decides two issues' questions neither way `##arg-133`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@work-shape`
- note: two issues stay open.
- key words: "The work keeps every text and every effect byte for byte; it changes where they are computed. So it decides neither question."

### A family's variants and their rendering go in a module beside the family `##arg-134`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@finding-shape`, `thread@structured-findings@work-shape`
- note: a module per family.
- key words: "**the variants of a family and their rendering go in a module beside the family** (`<family>/finding.rs`). The text moves out of the logic files, which is where these files lose size."

### Each conversion step claims the binary suite's output is unchanged `##arg-135`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@finding-shape`
- note: premortem, bytes change.
- key words: "a converted family prints different bytes from today" → "**claim of each conversion step**: the binary suite's output is unchanged"

### A repair may need context that neither the fields nor the render context hold `##arg-136`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@finding-shape`
- note: premortem, context missing; the acceptance criterion `#bricks-suffice`.
- key words: "a repair needs context that neither the variant's fields nor the render context hold, such as the document that writes the reference, which `texts_at` takes today"

### A test over every mock project asserts that no checker family yields Custom `##arg-137`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@finding-shape`
- note: premortem, `Custom` raised later.
- key words: "a later check of knowledge-architect raises `Custom` instead of a variant" → "a test over every mock project asserts that no checker family yields `Custom`"

### A fix writing outside its scope is already guarded by a tripwire `##arg-138`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@fix-as-data`
- note: premortem, a fix writes outside its scope.
- key words: "an extension's fix writes outside the namespace or the generated list, through `..`, a link or a spelling of the path" → "already guarded by `tripwire@knowledge-architect@fix-makes-a-choice`"

### After a pin move, a refused manifest stops the fix from installing the new skills, silently `##arg-139`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@fix-as-data`
- note: premortem, the reversal of the repair before the gate.
- key words: "after a pin move, phase 1 refuses the manifest, so `--fix` no longer installs the new skills that explain the migration" → "The failure is silent: agents work from old skills."

### Columns may be filled unevenly or counted in bytes, kept with a short horizon `##arg-140`

- transcript 1, L564
- given by: the session, relaying the record search's verdicts
- threads: `thread@structured-findings@structured-provenance`
- note: premortem, columns.
- key words: "columns are filled in for some kinds and not others, or counted in bytes where an editor counts characters" → "No consumer reads columns yet, so I keep it with a short horizon."

### The work should fit in a day, and 30 days remain in any case `##arg-141`

- transcript 1, L567
- given by: the owner
- threads: `thread@structured-findings@work-shape`
- note: answers Q1.
- key words: the owner expected the work to fit in a day at the usual speed of agents, and noted that 30 days are available in any case.

### Checks likely share kinds, so a variant is not one check `##arg-142`

- transcript 1, L2682
- given by: the owner
- threads: `thread@structured-findings@finding-shape`
- note: questions the versioning exception, which assumed a check removed with its variant.
- key words: the owner expected that quite a few checks share variants, and asked whether the work is truly one variant per check.

### Nothing argues for an extension matching the finding enum `##arg-143`

- transcript 1, L2682, L2707
- given by: the owner, then the session
- threads: `thread@structured-findings@finding-shape`
- note: defeats the variants as consumer interface, but for `argument@structured-findings@arg-97`.
- key words: the owner saw little reason for an extension to match the enum; the session, on a test matching a variant: "That is this repository's tests. Those reach the variants through the public API, and the discussion itself argued that `pub` alone does not make something consumer interface"

### Internal variants cost an extension the checker's text for a shared kind `##arg-144`

- transcript 1, L2707, L2710
- given by: the session; ruled by the owner
- threads: `thread@structured-findings@finding-shape`
- note: Q2; the owner chose `Custom` only.
- key words: "What it costs: the gain of `argument@structured-findings@arg-97` is lost. An extension reporting something close to a checker kind writes its own repair text, as thaum does today."
