# Review of a8c4a2d6f against 3d59e32f6

Reader: fresh general reviewer, with no conversation in context except three
short owner messages the harness copied in (141 failures, fallbacks and mocks,
removal of legacy-records after 0.13).

Questions: correctness of the layout rule, tests, record, changelog.

## Findings

### 1. `migration` hides the project's own instruction pointers before adoption (reproduced, regression)

entity.rs chooses `SectionPolicy::Migration` only if `handbook() &&
legacy_records()`. At the parent, a live or staged tree always counted as
shared, so `legacy-records` alone was enough.

Case: a project created by the real 0.12.0, serving Claude, with its design
layout converted, `legacy-records = true`, no `handbook` yet. Its README cites
`skill@knowledge-architect-planning` and `skill@knowledge-architect-gone`.

| | parent | this commit |
| --- | --- | --- |
| `migration` | lists README.md:4 for both | lists neither, exits 0, ends "Verify readiness by removing legacy-records" |
| `check` | stops at phase 3 on the old files | reports only `-gone`, "restore the definition from the matching historical version" |

After `setup --handbook --apply` and removal of the old files, `migration` lists
both. So this is a wrong answer during one stage, not a permanent loss.
It matters because crates/cli/CHANGELOG.md tells the upgrader to set
the flag "in the first upgrade commit", says the flag "accepts without
resolving" these pointers, and says to run `klarch migration` to locate them by
"instruction target". It gives no order relative to adoption.
I found no test of instruction pointers in `migration` on a tree without a handbook.
Settling it: let the inventory include these pointers, or have `migration` and the
changelog say to adopt first.

### 2. Removing CLAUDE.md before adopting leads to the wrong instruction (reproduced, regression)

`required_documents` asks for CLAUDE.md when `installed_suite()`, now true of a
live tree. If the upgrader deletes the old files first, `check` stops at phase 2
with "the component `p` carries no CLAUDE.md -> create it", once per component.
The new finding that names `setup --handbook` is in phase 4 and never appears.
`generate` refuses too. The parent reached phase 4 and named setup.
`setup --handbook --apply` still works from that state, and `check` then passes.
The changelog entry "remove what an earlier version installed" tells people to
delete CLAUDE.md and does not itself say that adoption comes first. Only the
entry before it does ("Next remove"). The more general point: any phase 1 to 3
finding hides the adoption advice, and this one sends the reader backwards.

### 3. About 250 unit tests moved to the 0.12.0 layout unnoticed (measured)

`Manifest::parse` of a manifest without `handbook` meant the current layout at
the parent. It now means the 0.12.0 layout. I made the parser refuse such a
manifest and ran the unit tests of model, check, query and cli.

- Parent, refusing only what it read as current: 248 tests fail (9+99+116+24).
- This commit, refusing every one: 455 fail (9+200+222+24).

A few failures may be tests about parsing itself. So roughly 248 unit tests that ran
on the current layout now run on the old one, with the default harness `claude`:
CLAUDE.md is required, instruction kinds resolve, handbook paths are not classified.
Largest groups: check registers homes and declarations, manifest registers and
anchors, subjects. They all pass. I found no test whose assertion became
false. This is the risk the owner named, and
`issue@testing@mocks-stay-on-the-old-record-format` does not mention it: it names only
the five mocks and the history project.

### 4. Records that are now false or incomplete

- crates/knowledge/model/docs/design/agent-configuration.md,
  `design@model@harness-kinds`, table "Where the old kinds still work": the rows
  that resolve are "An old commit". A working or staged tree without a
  handbook now resolves them as well. "The same, with legacy-records on" holds only
  with a handbook. "Any tree with the shared instructions" uses the retired term.
- Same file, `design@model@installed-entities-from-the-tree`, and
  crates/knowledge/check/README.md line 72: "Historical commits before
  adoption use their own installed definitions". Working trees do too.
- crates/knowledge/model/docs/design/registers/adoption.md: "Pointers to instructions that are no longer
  installed: they identify work for the inventory". Only after adoption (finding 1).

Wording left over, harmless: check/src/check/mod.rs line 184 "shared entry bytes",
the comment of `commit_tree` "root instructions use the current template",
check/docs/design/git-and-the-walk.md "comparison of the shared introduction and
the published handbook", check/docs/design/README.md line 26.

### 5. Changelog

No entry is owed for the block: v0.12.0 contains no `knowledge-architect:begin`.
Two entries need an order (findings 1 and 2). Nothing in the changelog
describes the block.

## What held

- Real 0.12.0 project through conversion, `setup --handbook --apply`, removal of old files, `check`,
  and `commits` over both commits: passes, apart from the bad citation I planted, which parent and new
  report alike. Same with `harness = []`.
- Before adoption `check` and `check --staged` now give a short useful list. The parent
  gave 233 findings about files we installed.
- `new-component` before adoption refuses and names setup.
- Commits read as before for 0.12.0 trees. Commits of development builds with the
  block are now read as 0.12.0 trees. I did not run `commits` over one.
- The mutations the new adoption test claims: `if true` and `if false` on the guard are both caught.
- Mock publishing: dropping the comparison of AGENTS.md still fails seven tests in
  init.rs, setup.rs and check_outcome. A mock that lost its `handbook` line would fail on the new finding.
  Publishing uses the checker's own assembly, so mocks cannot
  find an error in assembly. The cli tests drive the real `init` and `setup`.
- The issue's figures: 83 failures reproduced (old fixtures on new code: 407 pass, 83 fail).
  I got 232 of 491 where it says 233, with a slightly different removal of the setting.
- `principle@migration-by-hand` and `issue@model@retiring-legacy-records` read well alone and agree with
  the sources I checked.
- Tests of testing, create, model, check, methodology and cli pass. `klarch check` passes.

Observation: adopting a tree that has the block now copies the block, with its dead commands,
into the introduction. Before, it was dropped. Only a development-build adopter can meet this.

## Not checked

Windows, clippy, the full gates, Thaum, `history move-commits` across the adoption,
`commits` over this repository's block-era commits, whether 562 is still the count today.
