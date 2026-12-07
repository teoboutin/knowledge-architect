# The checker's findings are typed values, rendered once, that carry their source and their fix

## Status and audience

This spec is the plan of the work that turns the checker's findings into typed values and its
commands into functions that return what they found. It leaves the repository when its work lands,
as `skill@knowledge-architect-planning@plan-document-leaves` says.

- It is written for a session that did not witness the design discussion that produced it.
- Where it and a design home disagree on a point its section "What is already decided" does not
  list as reversed or rewritten, the design home wins, and the disagreement is a defect of this
  spec.
- Every name it uses is defined under Names or New names, or exists in the tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits.
- The discussion spans one session, which begins at the owner's message opening with "I want to
  discuss the issue about how findings of the checker are currently emitted only as text to
  stdout." Its transcript is in [transcripts/1.txt](transcripts/1.txt), and the generated lines of
  its record search in [search/discussion-1.txt](search/discussion-1.txt). The threads and the
  arguments are in [deliberation](deliberation.md).
- This spec and its work merge together, from one branch, the one that adds the spec: it is not
  merged alone. So "this branch", in a thread, names the branch of the work.
- **The baseline.** "What exists today" and every claim that a byte stays the same are judged
  against the main branch at the commit the work's branch starts from, its base, never against an
  older tree.

## How the work is done

By `skill@knowledge-architect-planning`, `skill@knowledge-architect-planning@working-a-slice` for
the work of a spec, and `skill@knowledge-architect-development` with `skill@klarch-development` for
each step that changes Rust source.

## Names

- **the checker's commands**: `check`, `check --staged`, `check --fix`, `index`, `index --staged`,
  `commits`, `install-agent-skills` and `model`, whose logic is in
  `path@check@src/commands/mod.rs`, `path@check@src/commands/history.rs` and
  `path@check@src/commands/history/tree.rs` (`check_staged`, `index_staged`, `staged_generated`,
  `generated_list`).
- **a family**: where a finding is produced, which sets its place in the order and the module of
  its variants. In `check`, one of the six checks of the last phase that `run` of
  `path@check@src/check/mod.rs` calls, `agents`, `generated`, `registers`, `lists`, `references`
  and `changelog`: the findings of the level of `[walk.citation-free]`, which
  `path@check@src/check/citation_free.rs` produces, are reached from `references::check` and belong
  to `references`. In `model`, one of three: the manifest's resolution, whose sites are in
  `path@model@src/manifest.rs`, `path@model@src/manifest/registers.rs`,
  `path@model@src/changelogs/table.rs`, `path@model@src/citation_free.rs` and
  `path@model@src/contribution.rs`, the tree, and the entity table. What `model` reads of the
  changelog crates and records for the last phase is no finding of `model`, which raises none over a
  changelog, per `design@knowledge-architect@model-crate`: `changelog` raises it. The findings
  `commits` raises itself, in `path@check@src/commands/history.rs`, a tree that does not load under
  the tip's checker, git refusing the ignore question of a message, and a citation of a commit of
  the range by its SHA, form a family of their own, `commits`, after the extensions.
- **a site**: one place in the source that constructs a finding, found by
  `grep -rnE 'Finding::(at|in_file|of_a_listed_name)\(|Finding \{' crates/model/src crates/check/src`,
  unit tests inside those files included; the lines that match `-> Finding {` are signatures, not
  sites.
- **the bricks** of a variant: the fields its text is built from.
- **the render context**: what every finding of one run shares and a repair names: the project's
  declared command, `Manifest::command`, and which tree is judged, `Judged`, which moves from
  `path@check@src/check/mod.rs` to `model`.
- **text classifiers**: code that tells a finding's kind, or its identity, by reading its text:
  `is_generated_finding` of `path@check@src/check/generated.rs`, `Manifest::pin_complaint` of
  `path@model@src/manifest.rs`, `site` of `path@check@src/commands/history.rs`, and the two reads
  of `complaint.what` in `run` of `path@create@src/command.rs`, which put the first complaint of
  the manifest into an error.
- **an override**: code that changes the repair of a finding after its site built it:
  `citation_free::repairs_at`, which replaces it by the level's repair, and
  `Entities::name_pointer_forms` of `path@model@src/entity.rs`, which appends the reference forms
  of the entities a misplaced slug names.
- **the listed files**: what `apply` may write or remove: the installed paths of the shipped set,
  `Inputs::shipped` of `path@check@src/check/mod.rs`, and the files of the installer's namespace
  that it no longer ships: for `check --fix`, those git lists, per `design@check@fix-scope`; for
  `install-agent-skills` and `init`, those on disk, which `install_into` removes today, per
  `design@check@owned-namespace-check`; the generated files of the run,
  from `generated_list` and each extension's `Generated` list.
- **thaum**: a consumer of the checker whose rules extension implements `Extension` and `Prepared`,
  in `path@elsewhere@thaum/tools/rules-corpus/citations/src/rules_extension.rs`, with its findings
  raised over five files of `path@elsewhere@thaum/tools/rules-corpus/`; its checkout sits beside
  this one on the owner's machine.

## What the work is

What exists today at each site the work touches, at the base:

- **The type.** `Finding` of `path@model@src/finding.rs` is a struct, `file: PathBuf`,
  `line: Option<u32>`, `what: String`, `action: String`, with the constructors `Finding::at`,
  `Finding::in_file` and the crate's `of_a_listed_name`, and a `Display` that prints
  `location  what\n    → action`. `check` and `cli` re-export it.
- **Typed causes already exist.** `resolve::Cause` of `path@model@src/resolver.rs` is an enum whose
  `texts_at` builds the `what` and `action` of a reference's cause; `query`'s `show` prints them
  through `Cause::texts`. `NoPlace::texts` of `path@model@src/changelogs/render.rs` does the same
  for the assembled changelog, which the writers' refusal prints. `Trouble` of
  `path@model@src/source/mod.rs` is no typed cause: a struct of two strings, `what` and `action`,
  the texts of a source's parse failure, the HTML comment that never closes among them.
- **The checks are pure.** Each family returns its findings, `registers` and `references` with the
  counts that fill `Report.structure`; `Report` of
  `path@check@src/check/mod.rs` holds `phase`, `findings`, `structure`, `checks`, `not_run` and
  `summaries`. Phases 1 to 3 return `Stop { phase, findings }` from `foundation` of
  `path@model@src/phases.rs`, and `Report::stopped` turns it into a report.
- **The commands print.** `print_report` of `path@check@src/commands/mod.rs` prints the counts, each
  finding, the note on untracked files (`untracked_note`) and the verdict line; `fix_then_check`
  prints a `fixed:` line as it writes each file; `index_working` prints a line per file;
  `commits` in `path@check@src/commands/history.rs` prints its own report and its own verdict;
  `index --staged` prints a line per file from `index_staged` of
  `path@check@src/commands/history/tree.rs`; `install-agent-skills` prints a line per file it
  writes or removes, and `model` prints its dump; each command chooses its exit code; `write` of
  `path@check@src/commands/output.rs` ends the process with exit 2 on a closed stdout, and `create` prints through a macro over it,
  `path@create@src/output.rs`.
- **Order.** Findings are printed in the order they are collected: the families in `run`'s order,
  `agents` first, then each extension's in registration order. No global sort; three producers sort
  their own: `history.rs` before it relabels, `Entities::sort_from` of `path@model@src/entity.rs`,
  which keeps the index of each misplaced slug, and `path@model@src/records.rs`.
- **No kind.** A finding carries no kind; the text classifiers read its text, and two overrides
  change a repair after its site built it.
- **Location.** `commits` overwrites `Finding::file` with a label, `commit <short>: <path>` or
  `commit <short>`. A finding about a region of several lines records its first line alone.
- **Fixes.** `check --fix` computes its repairs apart from the findings: `agents::repairs` of
  `path@check@src/agents.rs` works out again the judgement of the family `agents`, and the generated
  files are written from `generated_list`. The installed files are repaired before the gate of
  phases 1 to 3, the generated files after it.
- **Extensions.** `Extension` and `Prepared` of `path@check@src/extension.rs`: `resolve` returns a
  `Resolution` whose `complaints` are findings of phase 1; `Prepared::check` returns an
  `ExtensionReport` whose `findings` follow `check`'s; `check_message` returns `Vec<Finding>`;
  `Generated` carries an `action`, the repair of its stale file. thaum implements `tables`,
  `resolve`, `check_message` and `generated`; at its commit e3a3f527,
  `grep -rhE 'Finding::(at|in_file)\(' --include=*.rs` in thaum's checkout gives 32 lines over five
  files; its tests compare `Finding::to_string()` and call `testing`'s `run_with` and `foundation`.
- **Tests.** The doc of `path@testing@src/lib.rs` tells an extension's tests to compare sets of
  `(file, line)` and leave the wording out. This repository's `PLANTED` table in
  `path@testing@tests/checks_over_mocks.rs` matches by `starts_with` 100 prefixes of
  `location  what`, the string literals of its five rows, their names left out; `path@testing@tests/binary.rs` asserts on the stdout of the
  binary with `contains`, never on whole bytes, and its finding assertions sit beside the tests of
  the query commands; `path@model@src/manifest/tests.rs` reads `.what` or `.action` on 19 lines,
  `grep -cE '\.what|\.action'`, one of them the helper `whats`, which its tests call 71 times,
  `grep -c 'whats(&'`. The
  unit tests of `entity.rs`, `tree.rs`, `agents.rs` and `registers.rs` read a finding's text too, as
  do `path@testing@tests/model_over_mocks.rs` and `path@testing@tests/suffixed_references.rs`, and
  `path@testing@tests/extension_api.rs` builds a finding with `Finding::at`.
- **The reviewers' tables.** `agent@knowledge-architect-routing-reviewer` and
  `agent@knowledge-architect-standing-state-reviewer` run `cargo klarch check` and carry a table
  mapping fragments of finding text to their meaning and repair; their sources are
  `path@agent-skills@content/agents/routing-reviewer.md` and
  `path@agent-skills@content/agents/standing-state-reviewer.md`.

**Outside the work**, each with what owns it:

- the commands of `query`, `transcript`, `worktree-pool`, `create` and `history` keep printing,
  but the end of `create`'s commands that runs a check, which calls `render`:
  `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`, narrowed
  to them;
- a fix that replaces a span of a hand-written file, and any repair kind `design@check@fix-scope`
  does not list: the first design that adds one, with `thread@structured-findings@suggestions-beside-fixes`;
- a machine-readable output: none is built, per `thread@structured-findings@json-form`;
- the splits of the files past one read that the work's own cut does not take: each stays with its
  issue, as "The work's cuts" says.

## What is already decided

The design rests on, and does not argue again: `design@check@model-then-checks` (a check is a pure
function over the model), `design@knowledge-architect@phases-gate-the-report` (the phase is the place a finding
is produced), `design@check@an-extension-plugs-in-through-phased-hooks`,
`design@check@an-extension-reads-a-snapshot`, `design@check@the-facade-publishes-what-a-consumer-needs`,
`design@knowledge-architect@ne-minimal`, `design@check@trait-defaults`, `design@check@fix-scope`,
`design@check@the-regime-has-no-opt-out`, `design@check@declared-command`,
`design@model@cause-words-in-the-resolver`, `design@model@model-facade`,
`design@knowledge-architect@testing-crate`, `principle@finding-names-the-repair`,
`principle@safe-fix-definition`, `principle@exit-code-ladder` and
`principle@integrated-test-through-public-api`. The verdicts of the discussion's record search, each
answered here or in the decided design, are in [the generated lines](search/discussion-1.txt),
with those of a second search, over the cuts made after the code-split scout, after them.

**Reversed or rewritten**, each with every text that cites it, as `cargo klarch show` lists it at
the base, outside this spec, and the one step that writes the head and repairs those texts; the
harvest records only the new entries and the members it names:

| decision | what changes | texts to read and repair, step |
| --- | --- | --- |
| `a-typed-command-prints-and-returns-its-code` (now `design@knowledge-architect@a-typed-command-returns-its-outcome`) | reversed for every crate: a typed command returns its outcome, which a renderer prints. Its argument, a ranking of the session over a rewrite inside the write loops, falls with the write loops of the checker's commands, and its defeat, that a test reads printed text and a frontend that is no command line receives stdout, holds for every crate; the commands of `query`, `transcript`, `worktree-pool`, `create` and `history` that still print are the divergence `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` records | the sites listed, the comment of `path@check@src/commands/mod.rs`, `register@testing@design` and `design@testing@nested-cargo-builds-the-binary` among them, and the issue it cites; the citations in `milestone@plans@history-commands`, which cite the part kept for `history`, are read and left; step 3 |
| `design@knowledge-architect@a-copy-of-the-writer-per-crate` | `check`'s copy becomes the renderer's writer; `create` keeps its macro over it | the sites listed; only `path@check@src/commands/output.rs` and `path@create@src/output.rs` change; step 3 |
| `design@check@fixes-after-a-full-check` | the fixes come from the findings of a full check, so no installed file is repaired before the gate | the sites listed, the claim of `fix_refuses_after_the_installed_repairs_with_exit_one` in `path@testing@tests/binary.rs` and the comment of `path@check@src/commands/mod.rs` that state the order it removes, the sentence on `check --fix` of the Finish step of `path@agent-skills@content/skills/setup/SKILL.md`, which installed text cannot cite, and the sentences on `--fix` of `design@check@model-then-checks`, `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`, `design@check@fix-refusal-mixed-state` and `design@create@init-command`; step 5 |
| `design@knowledge-architect@printed-output-internal-unless-named` | what `klarch` prints is internal but its exit codes and its verdict line; the forms the head names of the gates runner and of `cargo x mutate` stay as they are, since their libraries are pinned apart from the binary and the argument below does not hold for them | the sites listed, `design@knowledge-architect@entry-owning-component` and the `gates` row of `design@knowledge-architect@this-repository-s-consumer-interface` read against that scope; the sentences that call a form named in `design@query@anchors-listing-command`, `design@query@worklist-writes-and-verifies-the-reports`, `design@query@occasion-shaped-output`, `design@worktree-pool@feature-worktree-verb`, `design@transcript@transcript-query-verbs` and `design@knowledge-architect@cause-text-by-fragment-unless-absence`; step 9 |

**Issues** the commit that adds this spec closes, since this spec schedules their work:
`command-output-is-not-declared-a-contract`,
`some-failure-table-fragments-miss-a-source-form-of-their-finding` and
`no-test-keeps-the-failure-tables-and-the-fragment-tests-in-step`. The line on
the JSON question in `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis` is
rewritten in the same commit, and
`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` is narrowed
there to the crates outside the work, `history` added to its list.

**Issues the work meets and does not decide**: `issue@check@index-staged-leaves-the-working-tree-s-generated-file-stale`
and `issue@check@a-bare-id-repair-retargets-a-span-that-names-a-removed-entry` stay open, since the
work keeps every text and every write byte for byte; their re-entry points are reworded, in the
commit that adds this spec, to the next work that changes what `index --staged` writes and the
next work that changes the text of that repair.
`issue@check@no-command-applies-the-repair-a-message-finding-names` stays open, its question
unruled: the discussion weighed a fix that replaces a span, which its re-entry point names, and set
it aside, `argument@structured-findings@arg-20` and `argument@structured-findings@arg-126`, so its
re-entry point is reworded, in the commit that adds this spec, to the first design that adds that
fix. `issue@agent-skills@re-exported-interface-items-are-hard-to-see-from-the-defining-crate`
is respected: every new type `cli` re-exports is named in `path@cli@tests/public_paths.rs`.

**Issues whose text a step makes stale**, each reworded by that step:

- `issue@transcript@show-s-header-counts-the-session-s-files-as-files-read`, which argues from the
  header being a named form: step 9, which makes it internal;
- `issue@transcript@list-branch-lists-a-session-that-did-no-work-on-the-branch` and
  `issue@transcript@list-branch-misses-a-session-that-worked-in-a-worktree`, which cite
  `design@transcript@transcript-query-verbs` for `--branch`: step 2, re-pointed to the head its
  split gives `--branch`;
- `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to`, whose question
  whether a finding names its check `Custom`'s field `check` answers: step 8;
- `issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`, which
  names `repairs` and `apply` of `path@check@src/agents.rs`: step 5, which moves them.

**Heads the work respects and that constrain its shape**:

- `design@model@no-check-below-the-model`: `Judged` moves to `model` as data, which names a tree
  and judges nothing, so `model` still depends on no code that judges a document's content.
- `design@knowledge-architect@ne-minimal`: the finding enums stay exhaustive, a member its argument covers, since
  this repository's tests match them; no consumer matches them, since they are internal, so a
  variant added or removed changes no consumer interface.
- `design@knowledge-architect@entry-owning-component`: the changelog entries of the new items go in
  `cli`, which re-exports them, and in `testing`, never in `check` or `model`.

**Heads the work or its harvest touches** without reversing them, from the heads `cargo klarch show`
lists as citing each reversed decision and a grep of the design homes for `Finding`, `print_report`
and `--fix`: `design@check@model-then-checks`, `design@knowledge-architect@phases-gate-the-report`,
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`, `design@check@fix-refusal-mixed-state`, `design@check@fix-scope`,
`design@check@an-extension-plugs-in-through-phased-hooks`,
`design@check@the-facade-publishes-what-a-consumer-needs`, `design@knowledge-architect@ne-minimal`,
`design@create@init-command`, `design@check@index-staged-write`, whose argument step 5 restates
over `apply`, `design@model@cause-words-in-the-resolver`,
`design@testing@nested-cargo-builds-the-binary`, `design@query@anchors-listing-command`,
`design@query@worklist-writes-and-verifies-the-reports`, `design@query@occasion-shaped-output`,
`design@worktree-pool@feature-worktree-verb`, `design@transcript@transcript-query-verbs` and
`design@knowledge-architect@cause-text-by-fragment-unless-absence`. Step 2 brings each to the rules
on design heads.

## Criteria

### Extensions' checks run and report with the checker's `##extensions-report-with-the-checker`

Binding, from `goal@projects-add-their-own-checks`. Met by
`thread@structured-findings@hooks-return-values` and the `Custom` variant of
`thread@structured-findings@finding-shape`.

### Phases 1 to 3 stop the run, and a finding's phase is the place it is produced `##phases-stop-the-run`

Binding, from `design@knowledge-architect@phases-gate-the-report`. Met: no variant carries a phase.

### `--fix` applies only the repair kinds `design@check@fix-scope` lists, each passing the safe-fix test `##fix-only-listed-safe-kinds`

Binding, from `design@check@fix-scope` and `principle@safe-fix-definition`. Met by
`thread@structured-findings@fix-as-data`, reading B.

### A finding names its repair `##finding-names-its-repair`

Binding, from `principle@finding-names-the-repair`. Met by `thread@structured-findings@finding-shape`:
the text is built from the variant's bricks and the render context.

### The exit codes keep their meaning `##exit-codes-keep-meaning`

Binding, from `principle@exit-code-ladder`. Met by `thread@structured-findings@findings-rendered-once`.

### A test sees what it asserts through the public API `##tests-through-public-api`

Binding, from `principle@integrated-test-through-public-api`. Met by
`thread@structured-findings@tests-read-the-list` and `thread@structured-findings@findings-rendered-once`.

### No field holds a rule back `##no-severity`

Binding, from `design@check@the-regime-has-no-opt-out`. Met: a finding carries no severity.

### The words of a cause are `model`'s `##cause-words-in-model`

Binding as a decision, from `design@model@cause-words-in-the-resolver`. Met by
`thread@structured-findings@finding-shape`: each crate renders its own variants.

### One finding type for `check`, `commits` and extensions `##one-finding-type`

Weighed. Met by `thread@structured-findings@finding-shape` and
`thread@structured-findings@structured-provenance`.

## New names, in one place

An illustration of the shape, not code to copy:

```text
crates/model/src/finding.rs
    ModelFinding              enum: Manifest(ManifestFinding), Tree(TreeFinding),
                              Entities(EntityFinding), Custom(Custom);
                              one variant per family of `model`, each wrapping that family's enum
    ModelFinding::texts       (what, action) built from the bricks and a RenderContext
    ModelFinding::source      the finding's Option<&Source>
    Custom                    struct: check: &'static str, name: &'static str,
                              source: Option<Source>, what: String, action: String, fix: Option<Fix>
    Source                    enum: File { commit: Option<CommitId>, path: PathBuf, region: Option<Region> },
                                    Message { commit: Option<CommitId>, region: Option<Region> }
    CommitId                  struct: the full SHA of a commit, as git prints it
    Region                    struct: start: Position, end: Position
    Position                  struct: line: u32, column: Option<u32> (byte offset in the line)
    Fix                       enum: Write { path: PathBuf, text: String }, Remove { path: PathBuf }
    RenderContext             struct: command: String, judged: Judged
    Judged                    moved from check's src/check/mod.rs, public
crates/model/src/{manifest,tree,entity}/finding.rs
    ManifestFinding, TreeFinding, EntityFinding: one variant per kind of the
    family, its bricks as fields, and its texts
crates/check/src/check/finding.rs
    Finding                   enum: Model(ModelFinding), Agents(AgentsFinding),
                              Generated(GeneratedFinding), Registers(RegistersFinding),
                              Lists(ListsFinding), References(ReferencesFinding),
                              Changelog(ChangelogFinding), Commits(CommitsFinding), Custom(Custom)
    Finding::texts, Finding::source, Finding::fix
    Finding::custom           Option<&Custom>, through Model(ModelFinding::Custom) or Custom
crates/check/src/check/{agents,generated,registers,lists,references,changelog}/finding.rs
    AgentsFinding, ...: one variant per kind of the family, and its texts; the findings of the
    level of [walk.citation-free] are variants of ReferencesFinding
crates/check/src/commands/history/finding.rs
    CommitsFinding: the findings `commits` raises itself
crates/check/src/commands/outcome.rs
    CheckOutcome              the Report, the fixes applied, the refusal if any
    CommitsOutcome            per commit its outcome, and the findings
    IndexOutcome              per generated file written or already current
    InstallOutcome            per installed file written, removed or already current
    ModelDump                 the dump's text, and the counts of documents and observations
crates/check/src/commands/render.rs
    render                    writes an outcome to stdout and stderr, returns the exit code
crates/check/src/commands/apply.rs
    apply                     applies fixes to a destination, the working tree or git's index;
                              refuses a fix outside the listed kinds and files
crates/testing/tests/check_outcome.rs   the finding tests of the checker's commands, over the library
crates/testing/tests/support/output_bytes.rs   the byte instrument of steps 3 to 8, hooked into
                                        run_in and run_with_env, removed at step 9
crates/testing/tests/output-bytes/      the recorded stdout, stderr, exit code, written files and
                                        changed index entries, per test file and test
existing: Report, Stop, Phase, Generated, ExtensionReport, Resolution, Manifest::command
```

**Where each is public.** `ModelFinding`, the family enums of `model`, `Custom`, `Source`,
`CommitId`, `Region`, `Position`, `Fix`, `RenderContext` and `Judged` through the root of
`path@model@src/lib.rs`; `Finding`, the family enums of `check` and the types of `model` above at
`check`'s root, for this repository's crates and tests; at `cli`'s root, where `Finding` is today,
`Finding`, `ModelFinding`, `Custom`, `Source`, `CommitId`, `Region`, `Position` and `Fix` alone,
the consumer interface, per
`design@agent-skills@re-exported-item-is-interface-at-the-consumer-s-path`; no family enum is
re-exported there, since they are internal; the outcomes,
`render` and `apply` through `check`'s role module `commands`, which `cli` does not re-export, per
`design@knowledge-architect@facade-role-modules-per-kind-of-use`; `testing` re-exports the outcomes
beside `Report`. Each new item `cli` re-exports is named in
`path@cli@tests/public_paths.rs`.

## Decided design

### The checker's commands return an outcome, and `render` prints it once

`thread@structured-findings@findings-rendered-once`. Each of the checker's commands returns a value
holding what it found, what it wrote and what it refused, and no longer prints. `render`, in
`check`, writes the value to stdout and returns the exit code, in the meaning
`principle@exit-code-ladder` gives each code; the exit 2 on a closed stdout is the renderer's.
`cli` calls `render`; `create`, which ends as `check --fix` does, calls it too. The printed bytes of
every run stay what they are at the base, with two exceptions, each the work of one step: the order
of `thread@structured-findings@order-at-render`, at step 4, and a `--fix` run that applies no fix
before it refuses, at step 5, as the next subsections say. The checker-source directories the run
read are in `Report.structure`, which `CheckOutcome` holds.

- Rival: printing as the command works, the incumbent. Defeated: a test of the outcome reads
  printed text or runs the binary, and a frontend that is no command line receives stdout, against
  `principle@integrated-test-through-public-api`; its cost, the order of what `check --fix` lists,
  is met by the outcome listing the fixes it applied.

### A finding is an enum, one variant per kind, whose text each crate builds from its bricks

`thread@structured-findings@finding-shape`.

- `model` holds `ModelFinding`, the kinds of phases 1 to 3 and `Custom`; `check` holds `Finding`,
  whose variants are `Model(ModelFinding)`, the kinds of the last phase and `Custom(Custom)`.
- Each crate builds the `what` and the `action` of its own variants, from the variant's bricks and
  the render context, as `Cause::texts_at` does today: the words of `model`'s variants stay
  `model`'s, per `design@model@cause-words-in-the-resolver`, so `show` and a writer's refusal keep
  printing them without the checks. The typed causes, `Cause` and `NoPlace`, become
  bricks of the variants that report them; `Trouble`, two strings, is replaced by one variant per
  parse failure, at step 6.
- A repair that depends on the cause is a field of the variant, or one variant per cause, per
  `principle@finding-names-the-repair`.
- An extension raises `Custom`, with its check's name and its kind's name, its source, its text
  and its fix, never one of the checker's variants, which are internal.
- The checker's own findings never raise `Custom` once step 8 has run; before it, a family not yet
  converted is carried as `Custom`, which adds no guard and states nothing false, per
  `skill@knowledge-architect-development@incompleteness-recorded`. Such a `Custom` takes as `check`
  the family's name, `manifest`, `tree` or `entities` in `model`, `commits` for `commits`' own, and the name `CHECKS`
  gives in `check`, and as `name` the name of the function that holds its site; it sits in its
  family's place in the order, since the run collects it there.
- `ModelFinding` and `Finding` have one variant per family, each wrapping that family's enum, whose
  variants are the family's kinds; each family enum and its texts live in a module `finding` beside
  the family, as New names gives. A kind is named by the path of its variant,
  `Finding::References(ReferencesFinding::Dangling { .. })`.
- A repair an override changes today is a brick the override sets: `citation_free::repairs_at`
  sets on each reference variant at its line the repair its level gives, as a value of an enum of
  the four repairs it chooses among today and none, since the choice needs the anchors, which the
  render context does not hold; `name_pointer_forms` sets on the variant of a misplaced slug the
  reference forms of the entities its id names. The text then reads the brick.
- `Judged` moves to `model`, public, since the render context holds it, and `model` depends on no
  crate of the checks; `check` keeps naming it where it does today.
- An extension's finding of phases 1 and 2, in `Resolution::complaints`, is a
  `ModelFinding::Custom`, since `Stop` holds `ModelFinding`s; its finding of the last phase or of
  a message is a `Finding::Custom`. `Finding::custom` reads either.
- The consumer interface is `Finding` and `ModelFinding`, read through the methods that return a
  finding's source, its fix, its two texts and its `Custom`, and built by an extension only as
  their variant `Custom`, and the types `Custom`, `Source`, `Region`, `Position`, `Fix` and
  `CommitId`. Their other variants, the family enums and the variants of those are internal:
  `pub`, so this repository's tests match on them, and documented as internal, as the text a
  variant renders and the `what` and `action` of a `Custom` are, per
  `thread@structured-findings@repair-text-internal`. So a check removed with its variant, or a
  variant whose bricks change, changes no consumer interface, and
  `design@knowledge-architect@versioning-policy` applies as it stands. The rival lets an extension
  build the checker's variants and get the checker's text, so the variants and their bricks are
  consumer interface; the session ranked internal variants above one text per kind for an
  extension, which no goal ranks, and the owner approved it in Q2 of `thread@structured-findings@finding-shape`. `Finding` keeps
  a `Display`, which prints the finding's two lines as `render` does, so a consumer's test that
  compares `to_string()` still compiles, and reads text the documentation calls internal.
- A variant's phase is never a label: the phase is where the finding is produced, `Stop::phase` or
  the last phase, per `design@knowledge-architect@phases-gate-the-report`.

Decisions: (1) a finding is an enum of kinds whose text is built from bricks; nearest rival, a
`Kind` enum beside text built at the site; defeated: under it a kind can disagree with its text,
since a site writes it. (2) each crate renders
its own variants; nearest rival, one renderer in `check` or `cli`; defeated: it brings back
`rejected@model@cause-words-in-the-lints`, and in `cli` it makes a cycle, since `cli` depends on
`model` and `query`, which render causes.

### A finding's source is data: a commit, a file or a message, and a region

`thread@structured-findings@structured-provenance`. `Finding` and `Custom` carry `Option<Source>`.
`File` names a path, which may not exist (a missing home), and a region, none for a whole file;
`Message` names a commit message. `commits` sets the commit of each finding of a commit's tree or
message; an extension's `check_message` leaves it to `commits`. A region runs from a start to an
end position, so a finding over several lines, such as the HTML comment that never closes, says
so; a column is a byte offset in the line, and is filled where the producer knows it. A finding
with no place, such as git failing, has no source. The label `commits` writes into the file field
leaves. `File`'s path is spelled as the site spells it today: respelled with `/` by `Finding::at`
and `Finding::in_file`, and kept as git listed it by `of_a_listed_name`, whose name on Windows can
hold a `\` of its own. `CommitId` holds the full SHA; the text prints the short form `commits`
prints today.

- Rival: a path and one line, the incumbent. Defeated: a finding over several lines, a commit
  message and a commit's tree have no faithful form in it.

### A fix is data a finding carries, applied by one applier that admits only the listed kinds

`thread@structured-findings@fix-as-data`. `Fix` is `Write { path, text }` or `Remove { path }`.
The finding of an installed file missing, differing or no longer shipped, and the finding of a
generated file stale or missing, carry the fix that repairs them; `agents::repairs` and the
writing of `fix_then_check` leave for `apply`. `apply` refuses any fix that is not one of the kinds
`design@check@fix-scope` lists (a write of an installed or a generated file, the removal of an
unshipped installed file), whoever produced it, an extension's `Custom` included; an extension's
write of a file of its own generated list is of the generated kind. `check --fix` runs the full
check, applies the fixes of its findings with the refusals of `design@check@fix-refusal-mixed-state`
before the first write, then runs the full check again. A refusal before the first write exits 2,
per `design@check@fix-exit-code-after-a-write`, where today a run that repaired an installed file
before the refusal exits 1.

`apply` takes the fixes, the listed files and a destination, the working tree or git's index, and
returns what it wrote, removed or refused. A fix's path is admitted only where it is relative, holds
no `..` component and no `.`, equals a listed file component by component, `Path::components`,
so that a listed path joined with the system's separator matches on Windows, and, for the working
tree, no component of it on disk is a symbolic link; any other fix is refused, and the
whole set with it, before the first write, so that a refused set writes nothing. A run whose phases 1 to 3 stop applies no
fix, so an installed file is no longer repaired before that gate: the reversal of
`design@check@fixes-after-a-full-check`. Its nearest rival, the incumbent, repairs the installed files
before the gate, since their bytes do not depend on the model. One applier fed by the findings of
one full check over that rival: the session ranked a single source of fixes above the repair of a
run stopped at phases 1 to 3, which no goal ranks; the cost, a pin move whose manifest phase 1
refuses, after which `--fix` installs none of the skills that explain the migration, is a cause of
the premortem, `argument@structured-findings@arg-27` and `argument@structured-findings@arg-139`. A fix that replaces a span is not built: `Fix` gains that
variant with its first producer.

- Rivals: a fix as a trait object with its own `apply`, defeated as no test can compare it, the
  applier cannot check what it writes, and two fixes on one file cannot be found to conflict; the
  repairs computed apart from the findings, the incumbent, defeated as it works out each judgement
  twice and a reader cannot see which findings are fixable.
- Reading B of `design@check@fix-scope`: the applier admits the listed kinds alone. Reading A,
  every fix the safe-fix test passes, loses to the head's own argument: a kind of repair `--fix`
  admits is one the head lists, so a repair nobody meant to cover is not applied.

### Extensions keep their hooks; what the hooks return takes the new types

`thread@structured-findings@hooks-return-values`. `Resolution::complaints`,
`ExtensionReport::findings` and `check_message` return the new finding types; `Generated::action`
becomes the brick the generated variant renders for an extension's file. No hook is added or
removed.

- Rival: the extension drives the run, calling the scan, adding its findings and printing,
  `thread@structured-findings@extension-drives-the-run`, withdrawn by the owner: it loses the
  hooks of phase 1 and 2, `commits`, `check --staged`, `index` and every other command `cli::run`
  gives, and a driver per extension can drift from the checker's.

### The renderer orders the findings by family, then by source

`thread@structured-findings@order-at-render`. The families in the order `run` calls them, `agents`
first since a stale install explains a reference finding below it, then each extension in
registration order, which is the order the run collects them in. Inside a family, by source: a
finding with no source first; then by commit, in the order `commits` judges them; inside one
commit, its message before its files; files by path, then by the region's start. The sort is
stable, so findings with the same key keep the order they were found in. A family's findings are
sorted where the run collects them, so the `Report` holds them in the order `render` prints, and
the three producers that sort their own keep or drop their sort as the step that converts them
finds. A finding an extension returns sits in that extension's place, a `Custom` in either type. The
findings of a stopped run follow the same rule inside the phase that stopped it, its families in
the order `foundation` builds them.

### Tests assert on the variant, the source and the fix

`thread@structured-findings@tests-read-the-list`. The `PLANTED` table, the finding assertions of
`path@testing@tests/binary.rs` for the checker's commands and the comparisons of `.what` and
`.action` in `path@model@src/manifest/tests.rs` and in the unit tests "What the work is" lists,
and the tests of `path@testing@tests/` that read a finding's text, move to comparisons of variants.
The binary tests of the checker's commands keep those that pin the printed verdict line and the
exit codes. The key of `site` becomes the start line of the finding's region and the span brick
of its reference variant; a variant with no span brick is its own site, compared whole.

### Printed output is internal, but the exit codes and the verdict line

`thread@structured-findings@repair-text-internal` and `thread@structured-findings@printed-output-policy`.
`design@knowledge-architect@printed-output-internal-unless-named` is rewritten to name, of what
`klarch` prints, the exit codes and the verdict line alone. Every other form `klarch` prints, the
finding lines and the forms other installed text reads included, is internal: the installed text
and the binary ship in one version, at one exact pin, per `design@agent-skills@exact-pin`, so no
project relies on a form apart from the text that reads it. The head keeps the forms it names of the
gates runner and of `cargo x mutate`: their libraries are pinned in a project's maintenance crate
apart from the binary, and nothing compares the pins, as
`issue@knowledge-architect@nothing-compares-the-pins-of-the-checker-and-its-two-libraries` records,
so the premise of one version does not hold for them. A change that makes agents act
differently still takes its changelog entry, as a skill change does, per
`design@knowledge-architect@skill-change-is-a-patch`. No machine-readable form is built; data a
consumer needs is offered by the Rust library. The documentation of `Finding` and of
`path@testing@src/lib.rs` states that the text is internal and asks a project never to pin it.
`design@knowledge-architect@versioning-policy` gains no row for printed output: its sentence that a
change no consuming project meets is outside its table covers internal printed output. Its bullet
that a looser check is a patch stands, since the family enums are internal.

### The reviewers' failure tables leave

`thread@structured-findings@reviewer-tables-dropped`. The failure tables of the two reviewers
leave their sources; the reading of the `references:` and `registers:` counts stays. A reviewer
meets a failing tree only after a slip, which the gates before the merge catch.

### The work's cuts

- Each family's enum, with its texts, goes in a module `finding` beside the family; `finding.rs`
  of `model` and of `check` hold the enums of the families and the shared types.
- The outcomes, `render` and `apply` go in three modules of `check`'s `commands`, `outcome.rs`,
  `render.rs` and `apply.rs`; `path@check@src/commands/output.rs`, the writer, becomes the
  renderer's.
- The tests of the checker's commands leave `path@testing@tests/binary.rs` for
  `path@testing@tests/check_outcome.rs`, the split by command `issue@testing@binary-rs-is-past-one-read` asks for; the issue
  stays open for the tests of the query commands, measured again at step 9.
- `apply` is the one writer of the installer's namespace and of the generated files, into the
  working tree and into git's index. `install-agent-skills`, `init` through `install_into`, `index`
  and `check --fix` each build their `Fix` values from the comparison it makes today, `index` and
  the install by bytes, `check --fix` with line endings apart, per
  `design@check@generated-text-compared-without-line-endings` and
  `design@check@installed-files-compared-by-bytes`, and call it; `index --staged` calls it with
  git's index as the destination, which the command chooses and a `Fix` never names, so that
  `design@check@index-staged-write` holds: `apply` keeps its one locked write and its refusals of a
  symbolic link, a gitlink or a directory in the index. The writes of the generated files of each
  new commit's tree, by the hook of `history` that
  `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model` names, write a commit's tree, no
  destination of `apply`, and stay outside it. The rival keeps `install_into` of
  `path@check@src/agents.rs` and `index_working` of `path@check@src/commands/mod.rs` as writers
  beside `apply`, so the refusal of a symbolic link and of an unlisted kind would be held at two
  sites per effect; it loses to the argument of `thread@structured-findings@fix-as-data`, that the
  safe-fix test lives in the one applier whoever produced the fix.
- `commits` keeps its module, `path@check@src/commands/history.rs`, which holds it alone since the
  snapshot of a tree moved to its child `path@check@src/commands/history/tree.rs` on the main
  branch.
- No other split: `issue@check@references-rs-is-past-one-read`, `issue@check@registers-rs-is-past-one-read`,
  `issue@model@entity-rs-is-past-one-read`, `issue@model@tree-rs-is-past-one-read` and `issue@model@manifest-tests-rs-is-past-one-read` are
  measured again once their file is converted, and each stays open with its re-entry point while
  its file is past the bound.

## Mapping tables

The mapping of each site to its variant is made by the step that converts its family, from the
site's text and the overrides that reach it; no table of the sites is written in advance, since a
variant's bricks are read off its site, but for the two overrides the table names.

| today | after the work |
| --- | --- |
| `Finding::at(file, line, what, action)` | a variant with its bricks and `Source::File { region: line..line }`, or `Custom` until its family converts |
| `Finding::in_file(file, what, action)` | the same, `region: None` |
| `Finding::of_a_listed_name(file, what, action)` | the same, the path kept as git listed it |
| `citation_free::repairs_at` writing `action` | a brick of the reference variant: the repair its level gives, one of the four repairs or none, and whether the rename advice follows |
| `Entities::name_pointer_forms` appending to `action` | a brick of the variant of a misplaced slug: the reference forms of the entities its id names |
| `Trouble { what, action }` | one variant of `TreeFinding` per parse failure |
| `complaint.what` in `run` of `path@create@src/command.rs` | `ModelFinding::texts` with the render context of the manifest's command and the working tree |
| `site(finding)`, `(line, span)` | the region's start line and the span brick of the reference variant |
| `commits`' label `commit <short>: <path>` | `Source::File { commit: Some(..), path, .. }` |
| `commits`' label `commit <short>` | `Source::Message { commit: Some(..), .. }` |
| `Stop { phase, findings: Vec<Finding> }` | `Stop { phase, findings: Vec<ModelFinding> }` |
| `agents::repairs` | the `Fix` of each finding of the family `agents` |
| `is_generated_finding`, `Manifest::pin_complaint`, `site` | a match on the variant |

## Losing alternatives

- `thread@structured-findings@finding-kind`, a string `Kind { check, name }`: lost to
  `thread@structured-findings@finding-shape`, since renaming a string id fails silently, as the text
  classifiers show.
- A `Kind` enum beside text built at the site, shape B: lost to the same thread, since a kind can
  disagree with its text.
- An extension that builds the checker's variants and gets their text: lost to
  `thread@structured-findings@finding-shape`, Q2: the session ranked internal variants above one
  text per kind for an extension, which no goal ranks, and the owner approved it; it would make every variant's bricks consumer
  interface, and a check's removal a breaking change of the library.
- A fix as a trait object: lost to `thread@structured-findings@fix-as-data`.
- The repairs computed apart from the findings: lost to the same thread.
- `thread@structured-findings@extension-drives-the-run`: withdrawn by the owner for
  `thread@structured-findings@hooks-return-values`.
- `thread@structured-findings@json-form`, a machine-readable form of the checker's output made
  consumer interface: ruled out; no goal names a program in another language that reads the
  checker's findings, and the Rust library is the interface. The JSON forms of `klarch worktree`
  and `klarch transcript`, which a saved workflow reads, are outside this alternative.
- A pure sort by path and line: lost to `thread@structured-findings@order-at-render`, since it loses
  the reason `agents` comes first.
- One renderer in `check` or in `cli`: lost to `thread@structured-findings@finding-shape`, by
  `design@model@cause-words-in-the-resolver` and the dependency cycle.

## Readings

The work reads no external specification.

## Premortem

| cause | thread it stresses | verdict |
| --- | --- | --- |
| a converted family prints other bytes than today | `thread@structured-findings@finding-shape` | a claim of each step that converts a family |
| a repair needs context that neither the bricks nor the render context hold | `thread@structured-findings@finding-shape` | `acceptance@structured-findings@bricks-suffice` |
| a later check of the checker raises `Custom` in place of a variant | `thread@structured-findings@finding-shape` | a claim of step 8 |
| an extension's fix writes outside the listed kinds, through `..`, a link or a spelling of the path | `thread@structured-findings@fix-as-data` | a claim of step 5, beside `tripwire@knowledge-architect@fix-makes-a-choice` |
| after a pin move, phase 1 refuses the manifest, so `--fix` installs none of the new skills that explain the migration | `thread@structured-findings@fix-as-data` | named as a cause, judged at the harvest |
| columns filled for some kinds and not others, or counted in bytes where an editor counts characters | `thread@structured-findings@structured-provenance` | named as a cause, judged at the harvest |
| the branch outlives the harness's retention of transcripts | `thread@structured-findings@work-shape` | survives into a guard: the transcript is committed in [transcripts/1.txt](transcripts/1.txt), which no retention removes |

## Acceptance criteria

### Every variant of the checker builds its text from its bricks and the render context `##bricks-suffice`

Guards the first decision of `thread@structured-findings@finding-shape`. Judged at each step that
converts a family, steps 6 and 7. Fires when a variant of the checker has to carry its `what` or
its `action` as a string formatted before rendering.

## Implementation sequence

Each step that changes Rust source follows `skill@knowledge-architect-development` and
`skill@klarch-development`, and passes `cargo x gates` before its commit. Step 9 edits agent-facing
text and design homes: it follows `skill@knowledge-architect-agent-configuration` and, for the
installed text, the section "Editing an installed skill or agent" of `path@agent-skills@CLAUDE.md`.

1. **No step.** The move this step planned, `commits` into a module of its own, landed on the main
   branch before this work began, with the slice of the history milestone that moved the snapshot
   of a tree to `path@check@src/commands/history/tree.rs`. The number is kept so that the citations
   of the later steps hold.
2. **The touched heads conform.** Each head of "Heads the work or its harvest touches" that the
   design-record auditor finds non-conformant is brought to the rules. The auditor's verified
   verdicts at the commit that adds this spec, as `skill@knowledge-architect-planning@cutting-steps-and-slices`
   routes them:

   | head | defect | outcome |
   | --- | --- | --- |
   | `design@knowledge-architect@phases-gate-the-report` | names a tripwire guarding its choice and the event a tripwire names, where `register@check@tripwire` holds none; restates `goal@documentation-has-a-structure-and-a-model` without citing it; sits in `check` while `model`'s heads stand on it | the two tripwire clauses removed; moved to `register@knowledge-architect@design` with its slug, its two `rejected` entries with it, its citing sites re-pointed; the goal's citation with its constraint goes to `skill@knowledge-architect-design` first |
   | `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model` | binds the writers of `check`, `create`, `query` and `history`; argues against `rejected@knowledge-architect@installed-files-before-the-last-phase` without citing it | moved to `register@knowledge-architect@design` beside the head above; the citation added. Its sentence on `--fix` is step 5's |
   | `design@check@fix-refusal-mixed-state` | restates the ground of `design@check@fix-exit-code-after-a-write` without citing it | the citation added |
   | `design@check@fix-scope` | attributes an argument to the owner; tells the history of its old title | the argument recorded on its merits, with its hedge; the history removed |
   | `design@check@an-extension-plugs-in-through-phased-hooks` | holds two decisions: a domain's checks compiled in, and the phased calls | split: the phased calls keep the slug, the compiled-in decision takes a new one |
   | `design@knowledge-architect@ne-minimal` | rules types of `cli` and `check` | moved to `register@knowledge-architect@design` with its slug and its `rejected` entry |
   | `design@create@init-command` | its title omits the `--vcs none` exception outside a git worktree | retitled |
   | `design@query@anchors-listing-command` | "It runs no phase" cites no head | `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model` cited, or its new place |
   | `design@query@worklist-writes-and-verifies-the-reports` | cites `goal@records-reach-their-reader` with no constraint beside it | the constraint goes to `skill@knowledge-architect-design` first |
   | `design@worktree-pool@feature-worktree-verb` | holds two decisions: the verb, and what a failed run removes; a measurement with no command | split: what a failed run removes takes a new head; the two `git worktree add` commands added |
   | `design@transcript@transcript-query-verbs` | holds two decisions: the verbs, and how `--branch` finds a branch's sessions | split: `--branch` takes a new head |

   The other listed heads conform. `per-document-phase-gate`, which moves with its
   head, ends on the tripwire that no longer exists: the step reads it against the recording tests,
   and rewrites or removes it. Each head a split, a move or a retitle creates is judged by the
   auditor briefed to check, before the step's commit.

   The two goal constraints are decided under `skill@knowledge-architect-design`, on its bounded
   path in this branch, before the step's commit, and recorded in its message. The session proposes,
   for `design@knowledge-architect@phases-gate-the-report`, from `goal@documentation-has-a-structure-and-a-model`:
   a check of the last phase reads a model that phases 1 to 3 found complete; and for
   `design@query@worklist-writes-and-verifies-the-reports`, from `goal@records-reach-their-reader`:
   a searcher's verdicts reach the session only once its report passes the check.

   Builds: the design homes of `check`, `create`, `query`, `worktree-pool`, `transcript` and the
   root, and `register@check@rejected` and `register@knowledge-architect@rejected`. Claims: every
   row of the table applied; `cargo klarch check` passes; the auditor briefed to check passes each
   new or retitled head. Fails alone on: a head whose text the step changes beyond its
   conformance.
3. **The byte instrument, then the outcome and the renderer, over the struct of today.** First, in
   a commit of its own, `path@elsewhere@crates/testing/tests/support/output_bytes.rs`, which step 9 removes, a whole comparison, since the
   steps' claim is that no byte changes, as
   `design@knowledge-architect@cause-text-by-fragment-unless-absence` asks of a claim of absence,
   records, for each of the checker's
   commands over each mock project and copy `path@testing@tests/binary.rs` builds, the stdout, the
   stderr, the exit code, the bytes of each file the run writes and each index entry it changes,
   into `path@elsewhere@crates/testing/tests/output-bytes/`, from every run a test of `path@testing@tests/` makes
   through `run_in` or `run_with_env`, and compares a later run with the record whole; its
   record is written at the base. Then the checker's commands, `install-agent-skills` and `model`
   included, return outcomes; `render` prints them; `cli` and `create` call it; the writer becomes
   the renderer's; `a-typed-command-prints-and-returns-its-code` (now `design@knowledge-architect@a-typed-command-returns-its-outcome`) and
   `design@knowledge-architect@a-copy-of-the-writer-per-crate` are rewritten, with the texts the
   table of "What is already decided" gives them. Builds: `path@check@src/commands/mod.rs`,
   `path@check@src/commands/history.rs`, `path@check@src/commands/history/tree.rs`,
   `path@check@src/commands/output.rs`, `path@check@src/commands/outcome.rs`,
   `path@check@src/commands/render.rs`, `path@cli@src/cli/mod.rs`,
   `path@create@src/command.rs`, `path@create@src/output.rs`, the instrument's files and the two
   heads' design homes. Claims: the instrument passes unchanged; an outcome's fields hold what was
   printed; a closed stdout still exits 2. Fails alone on: a recorded byte changed.
4. **The enums, `Source`, every finding as `Custom`.** `Finding` becomes the two enums holding
   `Custom` alone, each site constructing it as "A finding is an enum" says for the transitional
   `Custom`; `Judged` moves to `model`; `commits` sets the source's commit in place of its label;
   the order of `thread@structured-findings@order-at-render`. Builds: `path@model@src/finding.rs`,
   `path@check@src/check/finding.rs`, every file that holds a site, and the instrument's record.
   Claims: the instrument passes, but the order where it changes, the record rewritten for each
   change and each listed in the step's commit message; `commits` prints what it prints today but
   that order. Fails alone on: a finding lost, or its text changed.
5. **The fixes as data.** `Fix`, `apply`, the fixes of the installed and generated files, `--fix`
   through `apply`, and `install-agent-skills`, `init` and `index`, `--staged` included, through
   `apply`, as "The work's cuts" says; `agents::repairs` leaves;
   `design@check@fixes-after-a-full-check` is rewritten, with the texts the table of "What is already
   decided" gives it, the claim of `fix_refuses_after_the_installed_repairs_with_exit_one` among
   them. Builds: `path@check@src/commands/apply.rs`, `path@check@src/agents.rs`,
   `path@check@src/commands/mod.rs`, `path@check@src/commands/history/tree.rs`,
   `path@check@src/check/generated.rs`, `path@create@src/command.rs`, the setup skill's source,
   `path@testing@tests/binary.rs`, the instrument's record and the head's design home. Claims:
   `apply` refuses, writing nothing, a fix of an unlisted kind, and a path outside the listed files,
   with `..`, with `.`, absolute, naming another file, or through a symbolic link on disk, each
   tested with an extension's `Custom`; `index --staged` writes git's index alone; the instrument
   passes, but a `--fix` run stopped at phases 1 to 3, which now writes nothing, and a `--fix` run
   whose refusal came after an installed repair, which now writes nothing and exits 2, the record
   rewritten for each. Fails alone on: a file written that the record does not hold.
6. **The variants of `model`**, in batches by family: the manifest's resolution, the tree, the
   entity table; `pin_complaint` and `create`'s reads of `complaint.what`
   become matches or calls of `ModelFinding::texts`; `name_pointer_forms` sets its brick. Builds:
   `path@model@src/manifest/finding.rs`, `path@model@src/tree/finding.rs`,
   `path@model@src/entity/finding.rs`, the files of
   their sites, `path@model@src/manifest/tests.rs` and `path@create@src/command.rs`. Claims: the
   instrument passes after each batch; `show` and the writers' refusal print the same words;
   `acceptance@structured-findings@bricks-suffice`; the tests of the batch's family compare
   variants. Fails alone on: a recorded byte changed.
7. **The variants of the last phase**, in batches by family: `agents`, `generated`, `registers`,
   `lists`, `references`, with the findings of the level of `[walk.citation-free]` and the brick
   `repairs_at` sets, `changelog`, with what `model` records of the changelog crates, and
   `commits`' own; `is_generated_finding` and `site` become matches; the
   `PLANTED` table, the tests of `path@testing@tests/` that read a finding's text, and the finding
   tests of `path@testing@tests/binary.rs` move to variants, the latter into
   `path@testing@tests/check_outcome.rs`. Builds: `path@check@src/check/agents/finding.rs`
   and its five siblings, `path@check@src/commands/history/finding.rs`, the files of their sites, `path@check@src/commands/history.rs`, the
   tests named and `path@testing@tests/check_outcome.rs`. Claims: as step 6, and each moved test
   compares variants and sources; the doc comment of `PLANTED` rewritten, since a finding then
   names its family, and since its row for each check of `CHECKS` excepts `agents`, as its test
   does. Fails alone on: a recorded byte changed, or a test lost.
8. **No `Custom` from the checker.** A test over every mock project and copy asserts that no family
   of the checker yields `Custom`, through `Finding::custom`, so in both of its places; the doc of
   `Custom` states that it is the extensions'. Builds: a test in
   `path@testing@tests/check_outcome.rs`, and `path@model@src/finding.rs`. Claims: the test
   passes, and fails on a mutation that raises one `Custom` from a family. Fails alone on: a
   `Custom` found.
9. **The record and the text.** `design@knowledge-architect@printed-output-internal-unless-named`
   rewritten, with the texts the table of "What is already decided" gives it; the reviewers'
   tables removed from their sources, then
   `cargo klarch install-agent-skills`; the documentation of `Finding`, of `ModelFinding` and of
   `path@testing@src/lib.rs`, which states the texts internal, and the family variants with them; `path@check@README.md` and `path@cli@README.md` where they describe
   printed output; the new types named in `path@cli@tests/public_paths.rs`; the changelog entries
   in `cli` and `testing`, as `design@knowledge-architect@entry-owning-component` places them,
   major, with a Migration entry for an extension; the byte instrument removed, since it pins
   printed text that no test may pin once that text is internal; the size issues measured again.
   Builds: those texts. Claims: `cargo klarch check` passes; no installed text reads a fragment of
   a finding's text but the verdict line and the counts. Fails alone on: a finding of
   `cargo klarch check`.
10. **The harvest**, then the deletion of this spec in a commit of its own. Builds: the homes of
    the Harvest table. Claims: each row of the Harvest has its outcome, or the test it fails named
    in the harvest's commit; before the deletion, no text outside this spec cites it, the
    citations in `design@knowledge-architect@printed-output-internal-unless-named` and
    `design@transcript@transcript-query-verbs` re-pointed to the heads that record the decision.
    Fails alone on: a row with neither, or a citation left.

## Order rationale

- 2 before 3: a head is brought to the rules before the change that writes into it.
- 3 before 4: the renderer is proven over the type of today, so a changed byte in step 4 is the
  type's and not the renderer's.
- 4 before 5: a fix rides on a finding, which needs the enum.
- 5 before 6: the fixes are proven while every finding is still `Custom`, so a variant's step
  changes no write.
- 6 before 7: the variants of the last phase wrap `ModelFinding`.
- 7 before 8: the rule holds only once every family has its variants.
- 8 before 9: the record is written over the built shape.
- 9 before 10: the harvest reads the rewritten heads.

## Defaults awaiting the owner

Put to the owner in the review before the merge, each built as its default:

- the two goal constraints step 2 wrote, into `design@knowledge-architect@phases-gate-the-report`
  and `design@query@worklist-writes-and-verifies-the-reports`: kept as written; the owner agreed;
- `per-document-phase-gate`, whose recording test 1 step 9 removed: it leaves, and
  `design@knowledge-architect@phases-gate-the-report` states its rival inline; the owner ruled the
  default;
- the order of the findings of `commits` over a range: the order "Decided design" states, family
  first, against commit first, which the branch built before its review; the owner ruled to keep
  what is built for now, and proposed another shape, which
  `issue@check@commits-stops-at-the-first-failing-commit` records.

## Harvest

At step 10, under `skill@knowledge-architect-decision-recording` and
`skill@knowledge-architect-issue-tracking`. The recording tests decide whether each decision and
each alternative earns an entry; an item they exclude is named in the harvest's commit, with the
test it fails.

| item | home |
| --- | --- |
| `thread@structured-findings@findings-rendered-once` | a head of `register@check@design` on the checker's commands returning outcomes rendered by `render`; the two heads step 3 rewrites need nothing more |
| `thread@structured-findings@finding-shape`, its two decisions | decision 1, a head of `register@knowledge-architect@design` on the finding enum and `Custom`, since it binds `ModelFinding` in `model` and `Finding` in `check` and no Component encloses both; decision 2, `design@model@cause-words-in-the-resolver` extended to the words of `ModelFinding`, a member its argument covers |
| `thread@structured-findings@structured-provenance` | a head of `register@model@design` on `Source` |
| `thread@structured-findings@fix-as-data` | nothing more for `design@check@fixes-after-a-full-check`, which step 5 rewrites; `design@check@fix-scope` naming `apply` as where its list is enforced; the horizon of `tripwire@knowledge-architect@fix-makes-a-choice`, three commits on the main branch that change the text of `design@check@fix-scope`, counted, since step 2 and this harvest each make one such commit, and the tripwire removed where the count reaches three |
| `thread@structured-findings@hooks-return-values` | nothing new: `design@check@an-extension-plugs-in-through-phased-hooks` stands; `thread@structured-findings@extension-drives-the-run` to `register@check@rejected`, as its tests admit |
| `thread@structured-findings@order-at-render` | `design@knowledge-architect@findings-ordered-where-collected`, which the review before the merge gave a head, since its reason was stated at three sites |
| `thread@structured-findings@tests-read-the-list` | `design@knowledge-architect@cause-text-by-fragment-unless-absence` extended from `Cause` to every variant of a finding, a member its argument covers, since it already tells a cause by its value and not by its text, its sentence on the reviewers' tables having left at step 9; the doc of `path@testing@src/lib.rs` cites it |
| `thread@structured-findings@repair-text-internal`, `thread@structured-findings@printed-output-policy` | nothing more for `design@knowledge-architect@printed-output-internal-unless-named`, which step 9 rewrites; `thread@structured-findings@json-form` to `register@knowledge-architect@rejected`, as its tests admit, keyed as a machine-readable form of the checker's output made consumer interface, since `klarch transcript` and `klarch worktree` print JSON that stays internal, and cited by the rewritten head |
| `thread@structured-findings@reviewer-tables-dropped` | a head of `register@agent-skills@design` that the installed reviewers carry no table of the checker's finding texts, by entry test 2, a decision about an absence whose rival, a table for a reviewer that meets a failing tree, `argument@structured-findings@arg-78` names; it cites `issue@agent-skills@a-review-is-sent-with-no-gate-required-to-pass` |
| `thread@structured-findings@work-shape` | nothing: its steps are this spec's, and leave with it |
| `thread@structured-findings@suggestions-beside-fixes` | a `deferred` issue of `register@check@issue`, its trigger the first design that adds a fix needing a choice |
| the losing alternatives, and the incumbent of each reversed decision: the forms the installed text reads made interface, the repair of the installed files before the gate, a command that prints as it works | `register@check@rejected`, `register@model@rejected` and `register@knowledge-architect@rejected`, as the recording tests admit, each cited by the head whose argument covers it |
| the premortem's two named causes | judged by `skill@knowledge-architect-decision-recording@ruled-tripwires`, in `register@check@tripwire` and `register@model@tripwire` |
| `acceptance@structured-findings@bricks-suffice` | reported at each step that judges it; spent at the landing, or judged as a cause if it recurs |
| this spec | deleted in a commit of its own after the review before the merge, cited as `spec@plans@structured-findings` |

## Later consequences

- `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` keeps the
  crates whose commands still print.
- A fix that replaces a span, such as a respelling the spec of the path quick fixes planned, which
  the commit "The spec of the path quick fixes leaves unbuilt, on the owner's word, with the issues
  on it" deleted, adds a
  variant to `Fix` and a kind to `design@check@fix-scope`, and reopens
  `issue@check@no-command-applies-the-repair-a-message-finding-names` with it.
- The next slice of `milestone@plans@history-commands` reads the rewritten heads on printing at its
  audit.
