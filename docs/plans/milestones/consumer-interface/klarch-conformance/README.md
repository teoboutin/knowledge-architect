# Slice 2: this repository's conformance

The spec of the second slice of `milestone@plans@consumer-interface`. Read the milestone's
`README.md` first: its names, its additions to "How the work is done" and its decided design bind
this slice. The threads and their arguments are in the milestone's `deliberation.md`, since the
milestone document cites each of them, per `skill@knowledge-architect-planning@spec-contents`.

This slice writes this repository's record, its crate-level docs and its crates.io pages; it adds
no logic. Each head it writes or rewrites is written under
`skill@knowledge-architect-decision-recording` read whole, a reversal under its reversal check.
Where a re-argument must write what a head's argument does not hold, a missing argument or a
member its argument does not cover, it goes to `skill@knowledge-architect-design` before its text
is written, and the step waits for it, per `skill@knowledge-architect-planning@cutting-steps-and-slices`.

## Builds

In this order, each step a commit or more of its own:

1. **The conforming steps**, per "The conforming step" of
   `skill@knowledge-architect-planning@cutting-steps-and-slices`, read whole, before step 4, which
   writes into both heads. The design-record auditor's drafts, verified against each head's text
   when this spec was repaired, found two non-conformant:
   - `design@check@the-facade-publishes-what-a-consumer-needs`: its premise "a frontend that is no
     command line" attributed as the session's assumption, where it first came from, and its choice
     of `staged_changes_stop_the_fix` over the staged list stated with the fact that defeats the
     rival, that `create` needs only whether the fix stops; step 4 then removes the frontend from
     the head;
   - `design@model@model-facade`: "which the owner approved" removed, the choice over a second set
     of types recorded as "which no goal ranks: the session's ranking", and the head split in two:
     `design@model@model-facade` keeps where the public API is read, and a new head,
     `public-for-a-dependent-across-a-crate-boundary`, free by `cargo klarch id` when this spec was
     repaired, takes which items are public, its title saying "dependent" where the draft said
     "consumer", as step 4 rewords. The sites that cite `design@model@model-facade` for which items
     are public move to the new head: `path@model@src/tree.rs` line 1386, the root design
     subdocument components.md lines 49 and 53, and `register@knowledge-architect@rejected` line 157,
     in `rejected@knowledge-architect@narrowing-instead-of-documenting`; the sites that cite the
     facade's shape keep `design@model@model-facade`: the model `CLAUDE.md` line 8, components.md
     line 127, naming-and-packaging.md line 43 and the check design subdocument
     extensions-and-api.md line 115, each list read against
     `cargo klarch show design@model@model-facade` when this spec was repaired. The
     new head and the remainder are judged alone by the design-record auditor briefed to check,
     before the step's commit.
   - `design@query@a-function-takes-a-configured-manifest` fails on its undrafted intent, and needs
     no conforming step: step 4 argues its ground again.

   Each edit writes no new argument and changes no word of the owner, so it is the step's work. A
   bundle the auditor finds in `design@knowledge-architect@versioning-policy` or
   `design@knowledge-architect@changelog-entries` at this slice's design audit is split here, as
   `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`
   describes the cost.
2. **The root head of the consumer interface**, in the root design subdocument
   naming-and-packaging.md, `thread@consumer-interface@consumer-interface-record` and
   `thread@consumer-interface@command-output-scope`, citing the agent-skills head slice 1's harvest
   writes on where a project records its consumer interface. It lists the consumer interface crates
   and the rest of the interface as the first mapping table below gives them, each argued from a
   goal: `goal@projects-add-their-own-checks` for what an extension and its tests are written
   against, `knowledge_architect::…` and `knowledge-architect-testing`;
   `goal@generic-tools-and-procedures-are-shipped` for `knowledge-architect-gates` and
   `knowledge-architect-mutate`; for every command, option and manifest key,
   `goal@agents-get-a-complete-workflow`, whose workflow the commands carry out,
   `goal@documentation-stays-consistent`, whose conformance is established by running the checker,
   `goal@documentation-has-a-structure-and-a-model`, under which a project declares its manifest,
   and `goal@tasks-a-tool-does-better-are-the-tool-s`, for the commands that do a recurring task; and
   `goal@agents-get-a-complete-workflow` for the installed text's skill names, agent names and
   section slugs, which a project's own text cites. The library at `knowledge_architect::…` is the
   list `path@cli@tests/public_paths.rs` holds, "Every public path of the library a consumer names",
   whose build fails when a path leaves the facade: the root head and `cli`'s status line cite that
   list rather than copy it, and step 9 rewords its "consumer" where it needs the coined sense. It
   states that a re-exported item is interface
   at the path the consumer uses, with every method a consumer can call on it there, as
   `design@agent-skills@re-exported-item-is-interface-at-the-consumer-s-path` says, `Model`, `Manifest`,
   `Finding` and `Document` at `knowledge_architect::…` being the case,
   `argument@consumer-interface@arg-50`; and that each other crate is internal, argued from the
   goals, no goal naming an intended consumer of it, and for `check` and `model` also from
   `design@knowledge-architect@the-binary-crate-keeps-the-package-name`, a project's build naming no
   crate of the checks; what the adopting projects depend on, `argument@consumer-interface@arg-8`,
   is cited only as an observation that agrees, since `goal@serves-one-kind-of-project` rules out
   narrowing what knowledge-architect covers on what the projects that exist today need. Beside it,
   a head of its own, since its nearest rival differs, per `design@agent-skills@one-decision-per-head`,
   states that a printed line is internal unless a head names it, and names the verdict line, the
   exit codes, and each printed form the installed text instructs an agent to read and act on,
   argued from `goal@agents-get-a-complete-workflow`: the workflow that goal needs complete acts on
   what the installed text has agents read. The step finds those forms by a search of the installed
   sources under `path@agent-skills@content/`, `path@agent-skills@fragments/` and
   `path@agent-skills@snippets/`, and lists them in the head: on the tree this spec was repaired
   against they include the finding lines, since a finding names its repair, per
   `primer@checker-model`; the lines `cargo klarch worklist --out` prints, which the record-search
   workflow reads; and the summary lines `checked:`, `registers:` and `references:` that
   `agent@knowledge-architect-routing-reviewer` reports. Where a crate the owner wants in has no goal, a goal is drafted
   under `skill@knowledge-architect-goal-setting`, `argument@consumer-interface@arg-31`; none is
   known. Once the root head is written, the step argues
   `design@knowledge-architect@doc-lints-table` again, whose argument against the documentation
   lints on the crates the setup's ask covers alone rests on the root holding no such head.
3. **The versioning and changelog heads, rewritten to the consumer interface**,
   `thread@consumer-interface@changelog-scope-by-interface`:
   - `design@knowledge-architect@versioning-policy`: the table classes what the consumer interface
     does in a consuming project, the checks, the commands, the manifest, the library API of the
     consumer interface crates and the installed skills; a change to an internal crate's API that no
     consumer meets is outside the table, as a test is; the bullet "The library API is a surface of
     its own" names that library API, the gates', the mutation library's and `testing`'s;
   - `design@knowledge-architect@changelog-entries`: an entry exists only for a change of the
     consumer interface; its rule on a Migration entry that names a section by its title stands;
   - `design@knowledge-architect@entry-owning-component`: its rule kept, an entry goes to the crate
     whose interface the consumer meets the change through, wherever the code lands, and a change of
     the installed text to `agent-skills`, the crate that ships that text, per
     `design@knowledge-architect@changelog-entries`, though its library is internal; its examples
     follow the second mapping table below;
   - `design@knowledge-architect@changelog-per-published-crate`: argued again, since its reader of
     one crate's package by hand is "a tool of its own, that depends on `git` or on `gates`", and
     `git` is internal while `gates` is not; an internal crate keeps its file, with no section for a version with no
     entry, per `design@model@absent-version-section`.
4. **The facade heads, argued again**, `thread@consumer-interface@consumer-interface-record`:
   `design@knowledge-architect@facade-role-modules-per-kind-of-use`, which leaves `testing` out
   and names `check`'s kinds of consumer; `design@check@the-facade-publishes-what-a-consumer-needs`,
   two of whose five kinds of consumer fall outside the rule: a frontend that is no command line,
   which leaves the head because no goal names one, and `create`, which is internal;
   the new head of step 1, `public-for-a-dependent-across-a-crate-boundary`, which holds, after the
   split, "an item becomes public because a consumer needs it", a consumer that names a dependent,
   or an intended consumer through `cli`'s re-export;
   `design@query@a-function-takes-a-configured-manifest`, whose ground cites "an intent of the owner
   not yet drafted as a goal" and the issue this slice closes, re-pointed to the root head of step 2.
   `design@knowledge-architect@api-facade` is read with them: its "what its consumers meet" holds
   for a dependent and an intended consumer alike under Rust's "public", per
   `thread@consumer-interface@interface-terms`. The same premise, a frontend that is no command
   line, is judged in each head that weighs it, which C1's search for "consumer" does not find:
   `design@knowledge-architect@cli-crate`, the root design subdocument components.md lines 470 and
   477; `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`, components.md lines
   608 and 609; `rejected@cli@each-crate-parses-its-commands`, the cli rejected home line 15; and
   `design@agent-skills@top-level-binary-crate`, the agent-skills design subdocument components.md
   line 206. Each keeps the premise where such a frontend is a dependent of this project, a reason of
   layout, and drops it where it stands for an intended consumer no goal names. Found by
   `grep -rn "frontend" docs/design crates/*/docs/design* crates/*/docs/rejected.md docs/rejected.md`.
5. **The git principle's clause, the rejected design it cites, and the integrated-test principle's
   wording**: the clause of `principle@an-operation-in-git-s-terms-is-the-library-s`, "So a
   function stays public whether or not a crate of the workspace calls it", loses the ground it
   cites, `rejected@knowledge-architect@narrowing-instead-of-documenting`, whose outside consumers
   `git` no longer has, `argument@consumer-interface@arg-9`. Whether the clause stands on the
   principle's own rule, what a function says of a repository, or leaves, is argued again under
   `skill@knowledge-architect-design`, per the backstop of `primer@design-heads`, and the step waits
   for it: no argument of this plan decides it. That rejected design's scope is restated so that no
   internal crate falls inside it: `git` and `check`, both internal, fall outside it, as `model`
   does. `principle@integrated-test-through-public-api`'s "uses only what a consumer of the project
   could use", and the title's "as a consumer would", are argued again under
   `skill@knowledge-architect-design`, per the same backstop, since under the one sense "consumer"
   keeps they would bar an integrated test of an internal crate, against the criterion
   `criterion@consumer-interface@public-keeps-rust-meaning`; its "benefits its consumers, such as
   those who write extensions" is the intended-consumer sense and stays. The installed copy,
   `path@agent-skills@fragments/default-code-shape.md` lines 17 to 22, and the component-creation
   skill's source line 127, "project through its public API as a consumer would", which the
   principle names as defining the integrated test in the same words, change in the same change,
   to the sense the principle keeps, then `cargo klarch install-agent-skills`. The step waits for
   that discussion.
6. **`thread@consumer-interface@xtask-reaches-internals`**: `design@knowledge-architect@internals-included-not-exported`
   and `rejected@knowledge-architect@helper-exported-from-a-published-library` are argued again. The
   ground "An export joins the library API of a published crate" falls for `agent-skills` and
   `transcript`, both internal, `argument@consumer-interface@arg-45`. Where the remaining ground,
   that nothing becomes public for a dependent outside the facade's purpose, holds, the head is
   rewritten on it; where it does not, the head is reversed under the reversal check of
   `skill@knowledge-architect-decision-recording`, and the code then follows in this step, the
   includes of `path@xtask@src/skill.rs` and `path@xtask@src/main.rs` replaced by the exports, with
   its claims and gates per `skill@knowledge-architect-development`; the design that
   `rejected@knowledge-architect@helper-exported-from-a-published-library` records is then built, so
   that entry leaves the `rejected` home in the same change. A reversal goes to the owner only where
   it is a fork.
7. **The status lines**, `thread@consumer-interface@internal-item-marking`: one line in the
   crate-level doc of each of the thirteen crates, citing the root head of step 2, in the shapes the
   milestone document's decided design illustrates: the internal wording in `check`, `model`, `git`,
   `cargo-reader`, `query`, `transcript`, `worktree-pool`, `create` and `agent-skills`, and the
   wording of the consumer interface in `cli`, `testing`, `gates` and `mutate`. Each internal crate's
   crates.io page gains one sentence in words, citing nothing, saying what the crate is, a crate of
   knowledge-architect's own tools, which `design@knowledge-architect@crates-io-page-file` admits;
   that it is not intended for use outside those tools, and that its API may change with no
   changelog entry, stay in the crate-level doc alone. `agent-skills`'s line says the library is
   internal while the text it installs is part of the consumer interface, whose changes its own
   changelog enters.
8. **The four issues, and the texts that cite them**, `thread@consumer-interface@consumer-interface-rule`
   and `thread@consumer-interface@command-output-scope`:
   - `no-head-states-which-public-items-a-consumer-may-rely-on` was closed in the branch that adds
     the milestone document, by the commit "[knowledge-architect] The issue on which public items a
     consumer may rely on is closed: the milestone of the consumer interface schedules its work",
     its closing condition met by steps 2 and 3, on the owner's R5 point 1; its citing text in the
     tree, the query design home line 22, now cites the milestone document and is rewritten by step 4;
     its citation at line 158 of the search file of `milestone@plans@history-commands` is left as
     it is, since a search file is the generated record of its discussion and the checker reads no
     `.txt`;
   - `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` stays
     open; the branch that adds the milestone document narrowed it, its part on whom the crate serves
     as a consumer pointing to the milestone document; this step finishes the narrowing once the
     root head exists: `git` is internal, per the root head, and statements 1 and 2 and the workflow
     part stay its question, or it closes where nothing is left; its citing texts, the root design subdocument components.md lines 67
     and 218, the git design home line 201, `issue@git@tools-run-git-past-the-wrapper` lines 49 and
     60, `issue@knowledge-architect@four-leads-for-new-decisions-from-the-principle-judges` line 52
     and `issue@agent-skills@a-record-search-misses-what-is-added-after-it` line 41, are read and
     kept where narrowing leaves them true;
   - `issue@knowledge-architect@command-output-is-not-declared-a-contract`, narrowed in the branch
     that adds the milestone document, its part on which printed output is stable pointing to the
     milestone document, is narrowed here to which data gets a machine-readable form or a library
     function, once the head of step 2 exists, or closed where nothing is left; its citing texts that say a printed output
     is no contract, the query design home lines 41, 365 and 489, `path@query@src/anchors.rs` line
     16, `path@query@src/changelog.rs` line 114, `path@query@src/worklist/format.rs` line 48,
     `path@query@src/worklist.rs` line 7, the transcript design home line 53,
     `path@transcript@src/command.rs` line 5, the model design subdocument the-crate.md line 68,
     `issue@agent-skills@an-issue-s-re-entry-point-is-read-by-no-review` line 20 and
     `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` line 44,
     are re-pointed to the root head where they are about printed text, and keep the issue where
     they are about a JSON form, which the issue keeps;
   - `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to` stays open: its
     option of an extension depending on `knowledge-architect-model` is closed, since `model` is
     internal, and its direction, a narrow view, stands, `argument@consumer-interface@arg-32`.
9. **This repository's own instructions and its other plan document**: the root `CLAUDE.md`, its
   row on what a consumer must change and its section on the branch's changelog entries;
   `agent@klarch-changelog-reviewer`, whose predicates say "For every change to a published crate"
   and "the crate whose public surface its consumer meets the change through";
   `skill@klarch-release`; the scoped `CLAUDE.md` files that say "consumer" and cite no head,
   crates/check/CLAUDE.md line 37 and crates/cli/CLAUDE.md lines 3 and 15, found by
   `grep -n "consumer" crates/*/CLAUDE.md`, beside those that cite a head step 4 rewrites; each read
   under `skill@knowledge-architect-agent-configuration` and brought to the rewritten heads where it
   restates them, "consumer" kept where it means an intended consumer and "dependent" written where
   it means a depending crate. The lines of
   `milestone@plans@history-commands` that enter its library items in `model` and `check` and its
   `[history] base` key in `model`, its README lines 778 to 783, are corrected in place where the
   file is not yet deleted, since under the rewritten heads those entries go to `cli`.
10. **The changelog entries.** The entries already in the `Next release` sections of the internal
    crates, 27 on the tree this spec was repaired against (10 in `check`, 7 in `model`, 2 in `git`,
    3 in `query`, 1 in `worktree-pool`, 4 in `create`, none in `cargo-reader` and `transcript`,
    counted by
    `for c in check model git query worktree-pool create cargo-reader transcript; do printf '%s ' $c; awk '/^## /{n=($0 ~ /^## Next release/)} n && /^- /' crates/$c/CHANGELOG.md | wc -l; done`),
    are each judged again under the rewritten heads:
    moved to `cli`, or to the interface crate the second mapping table names, where a consumer meets
    the change, and removed where none does. Then the entries the rewritten
    `design@knowledge-architect@changelog-entries` owes for this slice's changes, if any; then
    `cargo klarch index`.

## Claims

- **C1. No head of this repository argues from an outside consumer of an internal crate.** Test:
  `cargo klarch show` on each head this spec lists, and a search of the design homes of every
  Component for "consumer", "library API" and "depends on `git`", matching across a line break,
  each hit read in its sentence and judged in the commit. Shown to fail: the search on the tree this
  spec was written against returns `design@check@the-facade-publishes-what-a-consumer-needs`, whose
  five kinds of consumer of the internal `check` include a frontend that is no command line.
- **C2. Every crate carries its status line, in the wording of its status.** Test: a search of the
  `//!` lines of the thirteen crates' src/lib.rs for the root head's reference, which finds it in
  all thirteen, with the internal wording in the nine internal crates and the wording of the
  consumer interface in `cli`, `testing`, `gates` and `mutate`, and of the nine internal crates'
  CRATES-IO.md for the sentence. Shown to fail: a crate left out is missing from the search's output.
- **C3. The examples of `design@knowledge-architect@entry-owning-component` agree with the second
  mapping table.** Test: each example read against its row. Shown to fail: an example that names
  `check`, `model` or another internal crate.
- **C4. The record holds no dangling citation and passes.** Test: `cargo klarch check`. Shown to
  fail: a citation of the closed issue left anywhere is a finding.
- **C5. Each status line's citation resolves, and the changed crate-level docs build.** Test:
  `cargo klarch check`, which reads the comments of the Rust source, and the documentation gate of
  `cargo x gates`, with fmt, clippy and the test suite, which a change to Rust source owes per
  `path@knowledge-architect@CLAUDE.md`. Shown to fail: a status line citing the root head by a slug
  no head defines is a finding of `cargo klarch check`.

## Audit subjects

- The heads this spec lists, the root head's subdocument naming-and-packaging.md, and
  versions-and-releases.md.
- `design@check@changelog-bump-check` and `design@model@changelog-crates-are-listed-or-published`,
  which the record search pulled in: what the checker judges of a crate's changelog.
- `path@check@README.md` and `path@cli@README.md`, which state output contracts the command-output
  issue lists: the order of the summary, the findings and the verdict line, and a generated
  file-register index's shape; the root head names what of them is consumer interface.
- `design@agent-skills@top-level-binary-crate`, whose frontend that is no command line is a reason
  of layout, not a consumer.
- The texts that cite each decision this slice rewrites, listed below.
- The status line of a package with no library target, which slice 1's rule, in
  `skill@knowledge-architect-development`, places at the top of each binary's crate root, in the
  milestone's Names row "a crate-level doc": tools/xtask, internal, holds two binary crate roots,
  `path@xtask@src/main.rs` and `path@xtask@src/bin/fake_cargo.rs`, and then carries the internal
  wording in each, which step 5 and the mapping's row of tools/xtask do not yet name.
- The crate `history`, package `knowledge-architect-history`, which main gained after the
  milestone was written: the mapping table has no row for it, so it has no status, no status line
  and no changelog row yet, every count of this repository's crates in this spec and its milestone
  omits it, and `rejected@knowledge-architect@history-queries-hosted-in-query` waits on its status
  in `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`.
- `design@cli@command-parsing-home`, which the record search of slice 1's design audit graded
  `conflicts`: its premise that clap's major version stays out of the domain crates' interfaces
  weighs less once those crates are internal, and this spec does not list it.

## Fails alone on

- A changelog rule or example that still sends an entry to an internal crate for a change of its
  own items no consumer meets.
- A head of this repository still argued from an outside consumer of an internal crate.

## Premises that expire

- The consumer interface crates are the four the goals name an intended consumer for, as the root
  head of step 2 argues: the agent bundler's goal, when the owner drafts it, adds part of the
  bundler, and the root head gains it then, as "Later consequences" of the milestone document
  names.

## What is already decided

**The decisions this slice reverses or rewrites, with every text that cites them**, found by
`cargo klarch show` and a grep of their wording, and what judges or updates each:

- `design@knowledge-architect@versioning-policy`, step 3. Cited at: `agent@klarch-changelog-reviewer`
  line 34 and `skill@klarch-release` line 13, step 9; `path@knowledge-architect@CLAUDE.md` lines 236
  and 379, step 9; `issue@check@manifest-table-exposes-the-toml-crate` line 25 and
  `issue@knowledge-architect@a-minor-change-under-zero-x-may-take-the-patch-number` line 19, read at
  step 3; the model design subdocument git-and-the-walk.md lines 136 and 141, the root design
  subdocuments naming-and-packaging.md line 47 and versions-and-releases.md lines 131, 149, 189 and
  199, and `register@knowledge-architect@rejected` lines 191 and 225, read at step 3; the command-output issue lines 23 and
  83, step 8; the closing issue's lines 25, 42 and 51, which close with it; line 142 of the search
  file of `milestone@plans@history-commands`, left as it is, a generated record the checker does
  not read, as are the other lines of that file named below.
- `design@knowledge-architect@changelog-entries`, step 3. Cited at: `agent@klarch-changelog-reviewer`
  lines 31 and 53, `skill@klarch-release` line 126 and `path@knowledge-architect@CLAUDE.md` line
  235, step 9; the agent-skills design subdocuments audit-method.md line 456 and
  audit-record-axes.md line 60, `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`
  line 45, the model design subdocument reference-lints.md line 193, versions-and-releases.md lines
  99, 113, 203 and 307, `register@knowledge-architect@rejected` line 192 and the comment at
  `path@knowledge-architect@knowledge-architect.toml` line 84, read at step 3;
  `milestone@plans@history-commands`, step 9.
- `design@knowledge-architect@entry-owning-component`, step 3. Cited at:
  `agent@klarch-changelog-reviewer` lines 32 and 49 and `path@knowledge-architect@CLAUDE.md` lines
  64 and 235, step 9; naming-and-packaging.md line 107 and versions-and-releases.md lines 114, 175,
  187, 299 and 308, read at step 3; `milestone@plans@history-commands`, step 9.
- `design@knowledge-architect@changelog-per-published-crate`, step 3. Cited at: naming-and-packaging.md
  line 96 and versions-and-releases.md lines 24, 209, 225, 236, 253, 331 and 344, read at step 3;
  `issue@agent-skills@the-split-scout-weighs-the-size-of-a-changelog`, which cites it for a
  changelog's fixed shape, read at step 3.
- `design@knowledge-architect@facade-role-modules-per-kind-of-use`, step 4. Cited at: the check
  `CLAUDE.md` line 35, the check design subdocument extensions-and-api.md line 101, the query design
  home lines 22 and 26, naming-and-packaging.md line 39, the closing issue line 19 and
  `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it` line 104,
  read at step 4; `milestone@plans@history-commands`'s slice 1 line 307, step 9.
- `design@check@the-facade-publishes-what-a-consumer-needs`, step 4. Cited at: the `CLAUDE.md` of
  cargo-reader line 25, check lines 34 and 39, create line 10 and git line 22, read at step 4;
  `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to` lines 18, 58 and 62,
  step 8; the root design subdocument components.md line 446, naming-and-packaging.md lines 26, 58
  and 62, and `register@knowledge-architect@rejected` line 155, read at step 4; line 88 of the
  search file of `milestone@plans@history-commands`, left as it is.
- `design@model@model-facade`, step 4. Cited at: extensions-and-api.md line 115, the model
  `CLAUDE.md` line 8, `path@model@src/tree.rs` line 1386, components.md lines 49, 53 and 127,
  naming-and-packaging.md line 43 and `register@knowledge-architect@rejected` line 157, read at
  step 4, the conforming step re-pointing those its draft names to the new head; line 9 of the
  search file of `milestone@plans@history-commands`, left as it is.
- `design@query@a-function-takes-a-configured-manifest`, step 4. Cited at: `path@query@README.md`
  line 33, `path@query@src/lib.rs` line 17,
  `issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`
  line 33, and the doc comment at `path@testing@tests/extension_api.rs` line 392, read at step 4;
  the closing issue lines 32 and 51; line 19 of the search file of `milestone@plans@history-commands`, left as it is.
- `principle@an-operation-in-git-s-terms-is-the-library-s`, step 5. Cited at: the git design home
  lines 217 and 228, `issue@git@tools-run-git-past-the-wrapper` lines 37 and 68, the git rejected
  home line 21, `path@git@src/worktree.rs` line 9, the model design subdocument the-crate.md lines
  92 and 97, the model rejected home line 349, the worktree-pool `CLAUDE.md` line 8, the root design
  subdocuments build-and-tests.md lines 81 and 89 and components.md lines 227, 397, 428, 617 and
  634, `register@knowledge-architect@rejected` lines 156 and 302, the comment at
  `path@worktree-pool@Cargo.toml` line 18, and `milestone@plans@history-commands`: each cites the
  principle's main rule, which stands, and is read at step 5 for the clause alone.
- `principle@integrated-test-through-public-api`, step 5, its "a consumer of the project" argued
  again. Cited at, by `cargo klarch show principle@integrated-test-through-public-api` when this
  spec was repaired: the agent-skills design subdocuments components.md line 362 and development.md
  line 30; `path@agent-skills@fragments/default-code-shape.md` line 16, the `%%` line over its
  installed copy, changed at step 5; the check design subdocument extensions-and-api.md lines 125
  and 139; the model design subdocument the-crate.md lines 16 and 20; and the root design
  subdocument components.md lines 593 and 598. Besides, the component-creation skill's source line
  127 holds the principle's words with no citation, the principle naming it, changed at step 5.
  Each citing site is read at step 5 and kept where it cites the principle's rule on a test through
  the public API, which stands.
- `rejected@knowledge-architect@narrowing-instead-of-documenting`, step 5. Cited at:
  extensions-and-api.md line 129 and the principle, line 212 of the root principles subdocument
  the-tools.md, step 5; line 126 of the search file of `milestone@plans@history-commands`, left as it is.
- `design@knowledge-architect@doc-lints-table`, step 2, which may rewrite it: its argument against
  the documentation lints on the crates the setup's ask covers alone rests on the root's design
  home holding no head that lists them, which step 2 writes, so step 2 argues it again. Cited at:
  the `%%` line of the setup skill's section on a Rust project, `path@agent-skills@content/skills/setup/SKILL.md`,
  the comment above the lint table of the root `path@knowledge-architect@Cargo.toml`, and
  `rejected@knowledge-architect@lint-table-per-published-crate`, each read at step 2.
- `design@knowledge-architect@internals-included-not-exported` and
  `rejected@knowledge-architect@helper-exported-from-a-published-library`, step 6. Cited at:
  `path@transcript@src/kinds.rs` line 7, `path@transcript@src/lib.rs` line 43, components.md lines
  746 and 765, `issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`
  line 47, `path@xtask@src/main.rs` line 13, `path@xtask@src/skill.rs` line 26 and
  `path@xtask@src/transcript_kinds.rs` line 9, each judged at step 6.

**The heads this slice's work or harvest touches without reversing or rewriting them**, drawn from
`cargo klarch show` on each decision above and from two greps of the design homes:
`design@knowledge-architect@api-facade`, read at step 4 and touched only where its "consumers" needs
the coined sense, which `grep -rn "its consumers meet" docs/design` returns. The other grep,
`grep -rn "library API\|outside the workspace\|consumers outside" docs/design crates/*/docs/design*`,
returns `design@knowledge-architect@versioning-policy`, rewritten at step 3, the titles of check's
design subdocument on extensions and the library API, and a line of the root design subdocument
build-and-tests.md about a build profile, no head on this subject: it keeps no other head.

## Decided design

### This repository's changelog follows its consumer interface

`thread@consumer-interface@changelog-scope-by-interface`, approved on the owner's word in R2, with
the corrections of `argument@consumer-interface@arg-36`, `argument@consumer-interface@arg-37`,
`argument@consumer-interface@arg-38` and `argument@consumer-interface@arg-50`.

- **An entry and a bump class come only from a change of the consumer interface.**
- **A change is entered at the path the consumer uses**, whatever crate holds its code: a change to
  `Model`, `Manifest`, `Finding` or `Document`, or to any method a consumer can call on them there, in `model` or
  `check`, is entered in `cli`'s changelog.
- **An internal change that changes what a consumer meets is entered in the interface crate**, such
  as a change of `git` that alters a check's verdict: `design@knowledge-architect@entry-owning-component`'s
  rule, kept.
- **Manifest keys are entered in `cli`**, the tool's interface, not in `model`.
- **Lockstep is unchanged**: every published crate takes every version, per
  `design@knowledge-architect@version-lockstep`; an internal crate's changelog holds no section for a
  version with no entry, per `design@model@absent-version-section`.
- **The decisions it carries:** entries by the consumer interface; nearest rival, an entry for every
  change of a published crate's public items, which `design@knowledge-architect@entry-owning-component` writes today for `git`;
  defeated by `thread@consumer-interface@consumer-interface-rule`. Entry at the consumer's path;
  rival, an entry in the crate that defines the item, the session's own first example; defeated by
  `design@knowledge-architect@the-binary-crate-keeps-the-package-name`, since no consumer's build
  names `check` or `model`. No empty section; rival, the session's first "empty sections"; defeated
  by `design@model@absent-version-section`.

### A command's printed output is internal unless the root head names it

`thread@consumer-interface@command-output-scope`, approved on the owner's word in R2.

- **A printed line is internal unless a head names it.** The head names the verdict line, the exit
  codes, and each printed form the installed text instructs an agent to read and act on, which
  step 2 finds by a search of the installed sources and lists.
- **Which data gets a machine-readable form or a library function** stays with
  `issue@knowledge-architect@command-output-is-not-declared-a-contract`, narrowed to that question,
  `argument@consumer-interface@arg-43`.
- **The decision it carries:** printed output internal; nearest rival, the incumbent reading of the
  versioning table, under which every printed change is "a command change"; defeated because the
  installed text, which `goal@agents-get-a-complete-workflow` needs complete, has every target
  project's agents read some printed forms and act on them, the verdict line, the exit codes and
  each other form step 2 lists, while a line it names nowhere is acted on by no consumer the goals
  name. The owner's take
  the issue records, that output is no stable interface save documented exceptions, agrees, as a
  judgement of expected use attributed to the owner.

### The maintenance tool's includes are argued again

`thread@consumer-interface@xtask-reaches-internals`, approved on the owner's word in R5.

- **Step 6 argues the question again**, on the ground that remains once an export from an internal
  crate costs no entry and no bump; the head is reversed if that ground does not hold,
  `argument@consumer-interface@arg-45`.

## Mapping tables

### Each crate of this repository to its status

| crate (directory) | package | status | ground |
| --- | --- | --- | --- |
| crates/cli | `knowledge-architect` | consumer interface: every command, option and manifest key; the printed forms the printed-output head of step 2 names, the verdict line, the exit codes and each form the installed text has agents read; the library at `knowledge_architect::…`, its root and its modules `extension`, `document` and `cli` | `goal@agents-get-a-complete-workflow`, `goal@documentation-stays-consistent`, `goal@documentation-has-a-structure-and-a-model` and `goal@tasks-a-tool-does-better-are-the-tool-s`, as step 2 names them; `goal@projects-add-their-own-checks` |
| crates/testing | `knowledge-architect-testing` | consumer interface | `goal@projects-add-their-own-checks`: an extension's tests |
| crates/gates | `knowledge-architect-gates` | consumer interface | `goal@generic-tools-and-procedures-are-shipped` |
| crates/mutate | `knowledge-architect-mutate` | consumer interface | `goal@generic-tools-and-procedures-are-shipped` |
| crates/agent-skills | `knowledge-architect-agent-skills` | internal as a library; the installed text's skill names, agent names and section slugs are consumer interface, whose changes its own changelog enters | no goal names an intended consumer of the library; `goal@agents-get-a-complete-workflow` for the installed text; `argument@consumer-interface@arg-35` |
| crates/check | `knowledge-architect-check` | internal; what `cli` and `testing` re-export of it is interface at their paths | no goal names an intended consumer of the crate; `design@knowledge-architect@the-binary-crate-keeps-the-package-name`, a project's build names no crate of the checks; `argument@consumer-interface@arg-35` |
| crates/model | `knowledge-architect-model` | internal; what `cli` re-exports of it is interface at `cli`'s path | the same as `check`; `argument@consumer-interface@arg-50` |
| crates/git | `knowledge-architect-git` | internal | no goal names an intended consumer of it; the owner's example of an internal crate, `argument@consumer-interface@arg-2` |
| crates/cargo-reader | `knowledge-architect-cargo-reader` | internal | no goal names an intended consumer of it |
| crates/query | `knowledge-architect-query` | internal | no goal names an intended consumer of it; the owner reported none planned, `argument@consumer-interface@arg-21` |
| crates/transcript | `knowledge-architect-transcript` | internal | the same as `query` |
| crates/worktree-pool | `knowledge-architect-worktree-pool` | internal | the same as `query` |
| crates/create | `knowledge-architect-create` | internal | the same as `query` |
| tools/xtask | none | never published | `path@xtask@Cargo.toml`, `publish = false` |

What the adopting projects depend on, `argument@consumer-interface@arg-8`, agrees with this table and
grounds no row of it, since `goal@serves-one-kind-of-project` rules out narrowing what
knowledge-architect covers on what the projects that exist today need.

### Each kind of change to the changelog it is entered in

| kind of change | entered in |
| --- | --- |
| a finding of a check, a check made stricter or looser, wherever its code lands | `cli` |
| a manifest key | `cli` |
| a command, an option, or a printed form the printed-output head of step 2 names: the verdict line, an exit code, a finding line's shape, a line `worklist --out` prints, a summary line the routing reviewer reports | `cli` |
| an item at `knowledge_architect::…`, or a method a consumer can call there on a type re-exported there, per `design@agent-skills@re-exported-item-is-interface-at-the-consumer-s-path`, wherever its code lands | `cli` |
| an item of `testing`'s library, `check`'s module `run` that it re-exports included | `testing` |
| an item of the gates library | `gates` |
| an item of the mutation library | `mutate` |
| the installed text, the part of the consumer interface `agent-skills` carries while its library is internal | `agent-skills`, as today, per `design@knowledge-architect@changelog-entries`: the installed skills are the text that crate ships, and the manifest admits the Workflow category in its changelog alone |
| where a consumer finds the entries it must act on | the changelogs the consumer's installed text reads, as `design@knowledge-architect@entry-owning-component` says |
| an internal change that changes what a consumer meets | the interface crate the consumer meets it through, by the rows above |
| an internal change no consumer meets | none: it sets no bump class |

## Losing alternatives

- **An entry for every change of a published crate's public items**: lost to
  `thread@consumer-interface@changelog-scope-by-interface`.
- **An entry in the crate that defines a re-exported item**, the session's first example: lost to
  the same thread, `argument@consumer-interface@arg-36`.
- **Empty sections in an internal crate's changelog**: lost to the same thread,
  `argument@consumer-interface@arg-37`.
- **Every printed line a part of the command's usage**: lost to
  `thread@consumer-interface@command-output-scope`.

## Harvest

At the end of the slice, under `skill@knowledge-architect-decision-recording`. Each new slug below
names its decision and was free by `cargo klarch id` when this spec was repaired; the harvest checks
it again; no rule ties a thread's slug to an entry's, the design not kept
`rejected@agent-skills@thread-slug-is-entry-id`.

- `thread@consumer-interface@consumer-interface-record`, this repository's part: the root head of
  step 2, citing the agent-skills head slice 1's harvest wrote.
  `#consumer-interface-record → this-repository-s-consumer-interface`.
- `thread@consumer-interface@command-output-scope`: the head of its own step 2 writes beside the root
  head. `#command-output-scope → printed-output-internal-unless-named`. Its losing alternative,
  every printed line a part of the command's usage, is judged by the recording tests.
- `thread@consumer-interface@changelog-scope-by-interface`: the heads step 3 rewrites carry it; no
  new head unless an entry test admits one apart from them.
  `#changelog-scope-by-interface → versioning-policy, changelog-entries, entry-owning-component, changelog-per-published-crate`.
  The incumbent, an entry for every change of a published crate's public items, and the losing
  alternatives above are judged by the recording tests for a `rejected` entry.
- `thread@consumer-interface@xtask-reaches-internals`: the head step 6 rewrites or reverses;
  `#xtask-reaches-internals → internals-included-not-exported` where it is rewritten, or
  `#xtask-reaches-internals → maintenance-tool-uses-exports` where it is reversed, the reversed
  decision moving to the `rejected` home where a recording test admits it, and
  `rejected@knowledge-architect@helper-exported-from-a-published-library` leaving that home in the
  same change.
- The `deferred` issue of the manifest key with a check, opened in `register@check@issue` under
  `skill@knowledge-architect-issue-tracking`: whether a manifest key declaring a Component internal,
  with a check refusing a changelog entry in it, is built for every project; its trigger, the design
  discussion of `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`,
  whose own work decides what a shipped changelog procedure checks, and so whether such a key and
  check are part of it. The rival stays in the plan and in the issue while its question
  is open, per `design@agent-skills@losing-shape-test`.
- `model` as a consumer interface crate, a losing alternative of the milestone document, judged by
  the recording tests for a `rejected` entry.
- The issues of step 8, closed or narrowed in the commit that carries step 8.
- The premortem's cause 1, judged as a tripwire by the standard of
  `skill@knowledge-architect-decision-recording@ruled-tripwires`.
- The mapping above, `#<thread> → <entry slug>`, in the harvest's commit message.
