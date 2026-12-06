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

1. **The conforming steps** that the design-record auditor's verified drafts ask for, on the heads
   this spec lists as rewritten or touched, before the step that writes into each; a bundle the
   auditor finds in `design@knowledge-architect@versioning-policy` or
   `design@knowledge-architect@changelog-entries` is split there, as
   `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`
   describes the cost.
2. **The root head of the consumer interface**, in the root design subdocument
   naming-and-packaging.md, `thread@consumer-interface@consumer-interface-record` and
   `thread@consumer-interface@command-output-scope`. It lists the consumer interface crates and the
   rest of the interface as the first mapping table below gives them, each argued from a goal:
   `goal@projects-add-their-own-checks` for what an extension and its tests are written against,
   `knowledge_architect::…` and `knowledge-architect-testing`; `goal@generic-tools-and-procedures-are-shipped`
   for `knowledge-architect-gates` and `knowledge-architect-mutate`; the workflow goals for every
   command, option and manifest key, and for the installed text's skill names, agent names and
   section slugs. It states that a re-exported item is interface at the path the consumer uses,
   with every public method of its type, `Model`, `Manifest`, `Finding` and `Document` at
   `knowledge_architect::…` being the case, `argument@consumer-interface@arg-50`; that a command's
   printed output is internal except what it names, the verdict line and the exit codes; and that
   each other crate is internal. Where a crate the owner wants in has no goal, a goal is drafted
   under `skill@knowledge-architect-goal-setting`, `argument@consumer-interface@arg-31`; none is
   known.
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
     whose interface the consumer meets the change through, wherever the code lands; its examples
     follow the second mapping table below;
   - `design@knowledge-architect@changelog-per-published-crate`: argued again, since its reader of
     one crate's package by hand is "a tool of its own, that depends on `git` or on `gates`", and
     `git` is internal; an internal crate keeps its file, with no section for a version with no
     entry, per `design@model@absent-version-section`.
4. **The facade heads, argued again**, `thread@consumer-interface@consumer-interface-record`:
   `design@knowledge-architect@facade-role-modules-per-kind-of-use`, which leaves `testing` out
   and names `check`'s kinds of consumer; `design@check@the-facade-publishes-what-a-consumer-needs`,
   two of whose five kinds of consumer fall outside the rule, a frontend that is no command line,
   which no goal names and the owner's Q1 answer plans none of, and `create`, which is internal;
   `design@model@model-facade`, whose "an item becomes public because a consumer needs it" names a
   dependent, or an intended consumer through `cli`'s re-export;
   `design@query@a-function-takes-a-configured-manifest`, whose ground cites "an intent of the owner
   not yet drafted as a goal" and the issue this slice closes, re-pointed to the root head of step 2.
   `design@knowledge-architect@api-facade` is read with them: its "what its consumers meet" holds
   for a dependent and an intended consumer alike under Rust's "public", per
   `thread@consumer-interface@interface-terms`.
5. **The git principle's clause and the rejected design it cites**: the clause of
   `principle@an-operation-in-git-s-terms-is-the-library-s`, "So a function stays public whether or
   not a crate of the workspace calls it", stands on the principle's own rule, what a function says
   of a repository, and no longer cites
   `rejected@knowledge-architect@narrowing-instead-of-documenting`, whose ground, outside consumers,
   `git` no longer has, `argument@consumer-interface@arg-9`; that rejected design's scope names
   `git` with `model` as outside it.
6. **`thread@consumer-interface@xtask-reaches-internals`**: `design@knowledge-architect@internals-included-not-exported`
   and `rejected@knowledge-architect@helper-exported-from-a-published-library` are argued again. The
   ground "An export joins the library API of a published crate" falls for `agent-skills` and
   `transcript`, both internal, `argument@consumer-interface@arg-45`. Where the remaining ground,
   that nothing becomes public for a dependent outside the facade's purpose, holds, the head is
   rewritten on it; where it does not, the head is reversed under the reversal check of
   `skill@knowledge-architect-decision-recording`, and the code then follows in this step, the
   includes of `path@xtask@src/skill.rs` and `path@xtask@src/main.rs` replaced by the exports, with
   its claims and gates per `skill@knowledge-architect-development`. A reversal goes to the owner
   only where it is a fork.
7. **The status lines**, `thread@consumer-interface@internal-item-marking`: one line in the
   crate-level doc of each internal crate, `check`, `model`, `git`, `cargo-reader`, `query`,
   `transcript`, `worktree-pool`, `create` and `agent-skills`, citing the root head of step 2, in
   the shape the milestone document's decided design illustrates; and one sentence in words, citing
   nothing, in each of their crates.io pages, per `design@knowledge-architect@crates-io-page-file`.
   `agent-skills`'s line says the library is internal while the text it installs is part of the
   consumer interface through the binary.
8. **The three issues, and the texts that cite them**, `thread@consumer-interface@consumer-interface-rule`
   and `thread@consumer-interface@command-output-scope`:
   - `issue@knowledge-architect@no-head-states-which-public-items-a-consumer-may-rely-on` closes, its
     closing condition met by steps 2 and 3, on the owner's R5 point 1; its one citing text, the
     query design home line 22, is rewritten by step 4;
   - `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` stays
     open, narrowed: `git` is internal, per the root head, and statements 1 and 2 and the workflow
     part stay its question; its citing texts, the root design subdocument components.md lines 67
     and 218, the git design home line 201, `issue@git@tools-run-git-past-the-wrapper` lines 49 and
     60, `issue@knowledge-architect@four-leads-for-new-decisions-from-the-principle-judges` line 52
     and `issue@agent-skills@a-record-search-misses-what-is-added-after-it` line 41, are read and
     kept where narrowing leaves them true;
   - `issue@knowledge-architect@command-output-is-not-declared-a-contract` is narrowed to which data
     gets a machine-readable form or a library function; its citing texts that say a printed output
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
   `skill@klarch-release`; each read under `skill@knowledge-architect-agent-configuration` and
   brought to the rewritten heads where it restates them. The lines of
   `milestone@plans@history-commands` that enter its library items in `model` and `check` and its
   `[history] base` key in `model`, its README lines 780 to 783, are corrected in place where the
   file is not yet deleted, since under the rewritten heads those entries go to `cli`.
10. **The changelog entries** the rewritten `design@knowledge-architect@changelog-entries` owes for
    this slice's changes, if any; then `cargo klarch index`.

## Claims

- **C1. No head of this repository argues from an outside consumer of an internal crate.** Test:
  `cargo klarch show` on each head this spec lists, and a search of the design homes of every
  Component for "consumer", each hit read in its sentence and judged in the commit. Shown to fail:
  the search on the tree this spec was written against returns
  `design@knowledge-architect@changelog-per-published-crate`'s reader that depends on `git` alone.
- **C2. Every internal crate carries its status line and every consumer interface crate none.**
  Test: a search of the `//!` lines of the thirteen crates' src/lib.rs for the root head's
  reference, which finds it in the nine internal crates and in none of `cli`, `testing`, `gates`
  and `mutate`, and of their CRATES-IO.md for the sentence. Shown to fail: a crate left out is
  missing from the search's output.
- **C3. The examples of `design@knowledge-architect@entry-owning-component` agree with the second
  mapping table.** Test: each example read against its row. Shown to fail: an example that names
  `check`, `model` or another internal crate.
- **C4. The record holds no dangling citation and passes.** Test: `cargo klarch check`. Shown to
  fail: a citation of the closed issue left anywhere is a finding.
- **C5. The changed crate-level docs build.** Test: the documentation gate of `cargo x gates`, with
  fmt, clippy and the test suite, which a change to Rust source owes per
  `path@knowledge-architect@CLAUDE.md`. Shown to fail: a broken intra-doc link in a status line
  fails the documentation build.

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

## Fails alone on

- A changelog rule or example that still sends an entry to an internal crate.
- A head of this repository still argued from an outside consumer of an internal crate.

## Premises that expire

- The consumer interface crates are the four the adopting projects depend on, by
  `argument@consumer-interface@arg-8`: the agent bundler's goal, when the owner drafts it, adds part
  of the bundler, and the root head gains it then.

## What is already decided

**The decisions this slice reverses or rewrites, with every text that cites them**, found by
`cargo klarch show` and a grep of their wording, and what judges or updates each:

- `design@knowledge-architect@versioning-policy`, step 3. Cited at: `agent@klarch-changelog-reviewer`
  line 34 and `skill@klarch-release` line 13, step 9; `path@knowledge-architect@CLAUDE.md` lines 236
  and 379, step 9; `issue@check@manifest-table-exposes-the-toml-crate` line 25 and
  `issue@knowledge-architect@a-minor-change-under-zero-x-may-take-the-patch-number` line 19, read at
  step 3; the model design subdocument git-and-the-walk.md lines 136 and 141, the root design
  subdocuments naming-and-packaging.md line 47 and versions-and-releases.md lines 131, 149, 189 and
  199, and docs/rejected.md lines 191 and 225, read at step 3; the command-output issue lines 23 and
  83, step 8; the closing issue's lines 25, 42 and 51, which close with it.
- `design@knowledge-architect@changelog-entries`, step 3. Cited at: `agent@klarch-changelog-reviewer`
  lines 31 and 53, `skill@klarch-release` line 126 and `path@knowledge-architect@CLAUDE.md` line
  235, step 9; the agent-skills design subdocuments audit-method.md line 456 and
  audit-record-axes.md line 60, `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`
  line 45, the model design subdocument reference-lints.md line 193, versions-and-releases.md lines
  99, 113, 203 and 307 and docs/rejected.md line 192, read at step 3; `milestone@plans@history-commands`,
  step 9.
- `design@knowledge-architect@entry-owning-component`, step 3. Cited at:
  `agent@klarch-changelog-reviewer` lines 32 and 49 and `path@knowledge-architect@CLAUDE.md` lines
  64 and 235, step 9; naming-and-packaging.md line 107 and versions-and-releases.md lines 114, 175,
  187, 299 and 308, read at step 3; `milestone@plans@history-commands`, step 9.
- `design@knowledge-architect@changelog-per-published-crate`, step 3. Cited at: naming-and-packaging.md
  line 96 and versions-and-releases.md lines 24, 209, 225, 236, 253, 331 and 344, read at step 3.
- `design@knowledge-architect@facade-role-modules-per-kind-of-use`, step 4. Cited at: the check
  `CLAUDE.md` line 35, the check design subdocument extensions-and-api.md line 101, the query design
  home lines 22 and 26, naming-and-packaging.md line 39, the closing issue line 19 and
  `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it` line 104,
  read at step 4; `milestone@plans@history-commands`'s slice 1 line 307, step 9.
- `design@check@the-facade-publishes-what-a-consumer-needs`, step 4. Cited at: the `CLAUDE.md` of
  cargo-reader line 25, check lines 34 and 39, create line 10 and git line 22, read at step 4;
  `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to` lines 18, 58 and 62,
  step 8; the root design subdocument components.md line 446, naming-and-packaging.md lines 26, 58
  and 62, and docs/rejected.md line 155, read at step 4.
- `design@model@model-facade`, step 4. Cited at: extensions-and-api.md line 115, the model
  `CLAUDE.md` line 8, `path@model@src/tree.rs` line 1386, components.md lines 49, 53 and 127,
  naming-and-packaging.md line 43 and docs/rejected.md line 157, read at step 4.
- `design@query@a-function-takes-a-configured-manifest`, step 4. Cited at: `path@query@README.md`
  line 33, `path@query@src/lib.rs` line 17,
  `issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`
  line 33, read at step 4; the closing issue lines 32 and 51.
- `principle@an-operation-in-git-s-terms-is-the-library-s`, step 5. Cited at: the git design home
  lines 217 and 228, `issue@git@tools-run-git-past-the-wrapper` lines 37 and 68, the git rejected
  home line 21, `path@git@src/worktree.rs` line 9, the model design subdocument the-crate.md lines
  92 and 97, the model rejected home line 349, the worktree-pool `CLAUDE.md` line 8, the root design
  subdocuments build-and-tests.md lines 81 and 89 and components.md lines 227, 397, 428, 617 and
  634, docs/rejected.md lines 156 and 302, and `milestone@plans@history-commands`: each cites the
  principle's main rule, which stands, and is read at step 5 for the clause alone.
- `rejected@knowledge-architect@narrowing-instead-of-documenting`, step 5. Cited at:
  extensions-and-api.md line 129 and the principle, line 212 of the root principles subdocument
  the-tools.md, step 5.
- `design@knowledge-architect@internals-included-not-exported` and
  `rejected@knowledge-architect@helper-exported-from-a-published-library`, step 6. Cited at:
  `path@transcript@src/kinds.rs` line 7, `path@transcript@src/lib.rs` line 43, components.md lines
  746 and 765, `issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`
  line 47, `path@xtask@src/main.rs` line 13, `path@xtask@src/skill.rs` line 26 and
  `path@xtask@src/transcript_kinds.rs` line 9, each judged at step 6.

**The heads this slice's work or harvest touches without reversing or rewriting them**, drawn from
`cargo klarch show` on each decision above and a grep of "outside the workspace", "consumers
outside" and "library API" in the design homes: `design@knowledge-architect@api-facade`, read at
step 4 and touched only where its "consumers" needs the coined sense. A grep that keeps no other
head is the one named: `grep -rn "library API\|outside the workspace\|consumers outside" docs/design crates/*/docs/design*`.

## Decided design

### This repository's changelog follows its consumer interface

`thread@consumer-interface@changelog-scope-by-interface`, approved on the owner's word in R2, with
the corrections of `argument@consumer-interface@arg-36`, `argument@consumer-interface@arg-37`,
`argument@consumer-interface@arg-38` and `argument@consumer-interface@arg-50`.

- **An entry and a bump class come only from a change of the consumer interface.**
- **A change is entered at the path the consumer uses**, whatever crate holds its code: a change to
  `Model`, `Manifest`, `Finding` or `Document`, or to any public method they carry, in `model` or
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

- **The root head names the verdict line and the exit codes** as consumer interface; every other
  printed line is internal.
- **Which data gets a machine-readable form or a library function** stays with
  `issue@knowledge-architect@command-output-is-not-declared-a-contract`, narrowed to that question,
  `argument@consumer-interface@arg-43`.
- **The decision it carries:** printed output internal; nearest rival, the incumbent reading of the
  versioning table, under which every printed change is "a command change"; defeated by the owner's
  take the issue records, that output is no stable interface save documented exceptions, now ruled
  through this thread.

### The maintenance tool's includes are argued again

`thread@consumer-interface@xtask-reaches-internals`, approved on the owner's word in R5.

- **Step 6 argues the question again**, on the ground that remains once an export from an internal
  crate costs no entry and no bump; the head is reversed if that ground does not hold,
  `argument@consumer-interface@arg-45`.

## Mapping tables

### Each crate of this repository to its status

| crate (directory) | package | status | ground |
| --- | --- | --- | --- |
| crates/cli | `knowledge-architect` | consumer interface: every command, option and manifest key; the verdict line and the exit codes; the library at `knowledge_architect::…`, its root and its modules `extension`, `document` and `cli` | the workflow goals; `goal@projects-add-their-own-checks` |
| crates/testing | `knowledge-architect-testing` | consumer interface | `goal@projects-add-their-own-checks`: an extension's tests |
| crates/gates | `knowledge-architect-gates` | consumer interface | `goal@generic-tools-and-procedures-are-shipped` |
| crates/mutate | `knowledge-architect-mutate` | consumer interface | `goal@generic-tools-and-procedures-are-shipped` |
| crates/agent-skills | `knowledge-architect-agent-skills` | internal as a library; the installed text's skill names, agent names and section slugs are consumer interface, installed through the binary | `argument@consumer-interface@arg-35` |
| crates/check | `knowledge-architect-check` | internal; what `cli` and `testing` re-export of it is interface at their paths | `argument@consumer-interface@arg-35` |
| crates/model | `knowledge-architect-model` | internal; what `cli` re-exports of it is interface at `cli`'s path | `argument@consumer-interface@arg-50` |
| crates/git | `knowledge-architect-git` | internal | `argument@consumer-interface@arg-2` |
| crates/cargo-reader | `knowledge-architect-cargo-reader` | internal | `argument@consumer-interface@arg-8` |
| crates/query | `knowledge-architect-query` | internal | `argument@consumer-interface@arg-21` |
| crates/transcript | `knowledge-architect-transcript` | internal | `argument@consumer-interface@arg-21` |
| crates/worktree-pool | `knowledge-architect-worktree-pool` | internal | `argument@consumer-interface@arg-21` |
| crates/create | `knowledge-architect-create` | internal | `argument@consumer-interface@arg-21` |
| tools/xtask | none | never published | `path@xtask@README.md` |

### Each kind of change to the changelog it is entered in

| kind of change | entered in |
| --- | --- |
| a finding of a check, a check made stricter or looser, wherever its code lands | `cli` |
| a manifest key | `cli` |
| a command, an option, the verdict line or an exit code | `cli` |
| an item at `knowledge_architect::…`, or a public method of a type re-exported there, wherever its code lands | `cli` |
| an item of `testing`'s library, `check`'s module `run` that it re-exports included | `testing` |
| an item of the gates library | `gates` |
| an item of the mutation library | `mutate` |
| the installed text | `agent-skills` |
| where a consumer finds the entries it must act on | the changelogs the consumer's installed text reads, as `design@knowledge-architect@entry-owning-component` says |
| an internal change that changes what a consumer meets | the interface crate the consumer meets it through, by the rows above |
| an internal change no consumer meets | none: at most a patch |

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

At the end of the slice, under `skill@knowledge-architect-decision-recording`:

- `thread@consumer-interface@consumer-interface-record`, this repository's part: the root head of
  step 2, named by the record thread, #consumer-interface-record → its slug.
- `thread@consumer-interface@changelog-scope-by-interface`: the heads step 3 rewrites carry it; no
  new head unless an entry test admits one apart from them.
- `thread@consumer-interface@command-output-scope`: a statement of the root head of step 2.
- `thread@consumer-interface@xtask-reaches-internals`: the head step 6 rewrites or reverses; a
  reversed decision moves to the `rejected` home where a recording test admits it.
- The issues of step 8, closed or narrowed in the commits that carry steps 2, 3 and 8.
- The premortem's cause 1, judged as a tripwire by the standard of
  `skill@knowledge-architect-decision-recording@ruled-tripwires`.
- The mapping of each thread to the slugs it takes, in the harvest's commit message.
