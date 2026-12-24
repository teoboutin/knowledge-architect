# Agent configuration and generated files in Model and Check

The four replacement files are in `target/migration/drafts/assembly`, under
their repository paths. They cover `agent-configuration.md` and
`generated-files-and-fixes.md` in the design of Model and of Check. The
baseline was the `implementation-gaps` branch. At commit da0f92b25 the four
originals were identical there and on `knowledge-migration`.

The 30 original subjects become 20, with 10 absorbed by others. Three of
the absorbed subjects had no citation from outside these four files. The
redirects are listed below.

Paths are relative to the repository root. In the evidence, **ran** means I tried
the behaviour in a disposable project with a build of this branch. **Read**
means I established it from code or tests without running it.

## What needs attention first

1. **`check --fix` deletes files, although the record says it never does.**
   This includes files Git has never tracked, when they sit in the handbook
   directory. The behaviour follows an agreed ownership rule. The loss of an
   untracked file was not part of that discussion as far as I found.
   See correction 1 and question 1.
2. **`design@check@safe-fix-definition` is outside my files and is wrong
   for the same reason.** My draft cites it. The two should land together.
   Suggested wording is below.
3. **History rewrites never regenerate the handbook.** The record said that
   they did. A conflict in AGENTS.md alone stops a move of commits.
4. **Commit 5ab00bb3e moved a subject I cite.** The drafts now use
   `design@check@a-writer-refuses-over-an-incomplete-model`. That commit changed
   nothing else in the four originals.

## Corrections of stale or false claims

| # | The record said | What happens | Evidence |
| --- | --- | --- | --- |
| 1 | `fix-scope` admits only writes and refuses every removal. | The writer admits removal of a file in the handbook directory that belongs to no page. | Ran. An untracked note and a JSON file there were both reported and then deleted by `check --fix`. Read in `admitted`, `crates/knowledge/check/src/commands/apply.rs:116`, and in `invalid_source_blocks_publication_and_retirement`, `crates/testing/tests/handbook.rs`. |
| 2 | The history hook uses the same bytes for the handbook as every writer. | It returns no handbook page for a commit. | Ran. Two commits changed different sources and conflicted only in AGENTS.md. `history move-commits` refused, saying that no regeneration resolves it. Read in `crates/knowledge/check/src/check/handbook.rs:33` and the test `historical_editions_are_not_rewritten`. |
| 3 | The exact first line of AGENTS.md identifies adoption. | The `handbook` key in the manifest does. The first line matters only in a commit without that key. | Read in `crates/knowledge/model/src/manifest.rs`, `parse_layout`, and `crates/knowledge/check/src/commands/history/tree.rs:206`. A handbook AGENTS.md no longer opens with the marker. |
| 4 | The checker compares a managed block and `methodology.toml` in .knowledge-architect/. | With a handbook it compares every generated page and reads sources in `handbook-src/`. | Read in `crates/knowledge/check/src/check/agents.rs`, `check_entry`, and `check/generated.rs`. |
| 5 | Nothing creates a missing destination directory. | True for extensions and the changelog. Handbook directories are created. | Ran, by deleting the whole handbook and running `check --fix`. |
| 6 | The pool must be ignored because a second copy of the record would be walked. | A checkout is a nested repository for Git, so its documents are not listed. The checker stops in phase 2. Loose scratch files beside it are read as project documents. | Ran both cases separately. |
| 7 | The rule for CLAUDE.local.md applies generally. | It applies only to trees with the installed Claude layout. In a handbook project an unignored one passes `check`, and a commit holding it passes `commits`. | Ran both. |
| 8 | A register listing covers directory entries. | That shape is gone. | Dropped from the draft. The owner chose to retire it at Q724 and Q725, and `crates/knowledge/model/src/inventory.rs` has no such case. |

Two older rationales also needed care. Version 0.12.0 argued that writing
a generated file destroys nothing. The owner and the agent dropped that premise
at Q1230 to Q1232 after reproducing a lost edit. Version 0.12.0 also explained
that a file Git does not list is never removed, because Git holds no copy.
That reasoning protected ignored files only. An untracked file that
is not ignored was already exposed.

### Suggested wording for `safe-fix-definition`

This is a proposal for whoever edits Check's `run-model.md`. The current title
says that a safe fix writes only generated files.

> A safe fix leaves nothing to decide. The declared generator and the judged
> sources determine every byte it writes. It can also remove a file from the
> handbook directory that belongs to no page, because the manifest gave that
> whole directory to the generator. A name alone never grants this. Restoring
> an introduction can displace what the project wrote, so adoption keeps its own
> preview under `design@create@setup-ownership`.

## Which safety constraints are real?

I asked of each constraint what goes wrong without it and whether anything
demonstrates that.

| Constraint | Failure it prevents | Verdict |
| --- | --- | --- |
| Validate the whole set of fixes before writing | One wrong request from an extension changes files before it is noticed | Real. Tests in `crates/testing/tests/extension_api.rs`, from `apply_refuses_a_fix_of_an_unlisted_kind_or_file` onwards. |
| Accept only the exact computed bytes | An extension's finding rewrites a file by its own rule | Real, by the same tests. |
| Refuse links in any part of the path | Writes outside the project | Real. `apply_refuses_a_path_through_a_symbolic_link`. |
| Refuse a second hard link | A write in place changes the file's other name | Real for collections, changelog and extension files. `init` once changed a file outside its project this way. Handbook pages are replaced by a rename, so there the refusal is only caution. |
| Reserved destinations, compared without case | An extension declares the manifest or private data as its output | Real but partial. Any other authored file can still be declared. Read only, since I had no extension binary to run. |
| Refuse a partial commit's mismatch | A commit whose own check fails | Real. Ran. |
| One locked write to the index | A half-updated index gets committed | Real. `index_staged_refuses_with_the_index_unchanged`. |
| Exit 2 only when nothing was written | A caller assumes an untouched tree | Real. Ran with a read-only file. One file was rewritten, it was listed and the exit code was 1. |
| Literal ignore line as well as effective coverage | A clone's own settings hide a missing rule, or a negation cancels it | Real. Ran both. |
| Look for private files in each commit | A file removed by the next commit still reaches every clone | Real. Ran with local.md. |
| Exact first line as the only marker | A line enclosed in a fence counts as an instruction | Real for old commits. No effect where the handbook is declared. |
| Reserved instruction kinds | An old citation resolves to an unrelated record | Real. Registers, components and citations are all covered. |
| Exclusive use of the checkout | Another process swaps a destination after inspection | A stated condition. Nothing enforces it. |
| Warning before regeneration | A direct edit is lost | Helps only someone who runs the check first. `generate` and `check --fix` do not pause. |

## Consolidation and redirects

I merged where one reader needs the whole answer, or where the subject
described only trees from 0.12.0 and earlier.

| Absorbed subject | Redirect to |
| --- | --- |
| `design@check@worktree-pool-ignored` | `design@check@local-file-ignored` |
| `design@check@local-file-committed-is-a-finding` | `design@check@local-file-ignored` |
| `design@check@local-file-asked-of-gitignore-files` | `design@check@local-file-ignored` |
| `design@check@installed-copies-read-at-the-level-entries` | `design@check@installed-files-outside-the-walk` |
| `design@check@owned-namespace-check` | `design@check@installed-files-outside-the-walk` |
| `design@check@a-generated-file-s-currency-is-the-check-s-question` | `design@check@index-takes-no-dry-run` |
| `design@check@fix-with-staged` | `design@check@check-fix-flag` |
| `design@model@root-instructions-alone-modelled` | `design@model@installed-entities-from-the-tree` |
| `design@model@harness-entity-names` | `design@model@installed-entities-from-the-tree` |
| `design@model@unusable-harness-name-is-a-finding` | `design@model@installed-entities-from-the-tree` |

The private file rules shared one question, how one machine's files stay out of
every clone. The same line-and-coverage test now applies to all three
paths. The remaining mergers put short qualifications beside the choice
they limit.

### Callers to update

- `crates/knowledge/check/src/check/agents.rs:107-109`, three citations that
  become one.
- `crates/knowledge/check/src/check/citation_free.rs:298`.
- `crates/knowledge/check/src/commands/mod.rs:53`.
- `crates/knowledge/model/src/manifest.rs:78` and `:817`.
- `crates/knowledge/model/src/entity/sections.rs:168` and
  `crates/knowledge/model/src/entity/tests.rs:1684`.
- `crates/cli/README.md:272`. The sentence about two halves can now cite
  one subject.
- `crates/knowledge/check/docs/design/reference-lints.md:330`.
- In `crates/knowledge/model/docs/design/`, `reference-lints.md:292`,
  `changelogs.md:101` and `:114`, `git-and-the-walk.md:107` and `:113`.
- `docs/design/components.md:648`.
- `docs/open-issues/heads-stand-on-heads-they-do-not-cite.md:37`. Its premise
  was that every install deletes that namespace, which is no longer true.
  Reconsider the line and do not simply redirect it.
- `docs/open-issues/the-head-on-a-refused-argument-combination-names-no-nearest-rival.md:17`.
- `crates/create/docs/open-issues/a-component-in-a-harness-directory-is-accepted.md:25`.
  The question assumes the retired layout. Check whether the issue survives.
- `crates/knowledge/check/docs/open-issues/index-staged-leaves-the-working-tree-s-generated-file-stale.md:47`.

One title in `docs/principles.md` changes when the collections are generated
again. The rows for these areas in the two component design maps still
describe the old scope. Model's could say “Instructions in the project
record” and “Register listings”.

## Stale statements outside the drafts

These surfaced while tracing the behaviour. I changed none of them.

- `crates/knowledge/check/src/commands/mod.rs:109` says that generation can
  lose nothing.
- `crates/knowledge/model/src/finding.rs:348` says the checker refuses every
  removal.
- `crates/knowledge/check/src/commands/history/tree.rs:897` says that the
  files of a commit include the handbook. Line 1013 and `commands/mod.rs:726`
  still speak of register indexes.
- `crates/testing/tests/handbook.rs:95` says that a replay recomputes register
  indexes.
- `crates/knowledge/check/README.md:210` tells upgraders to stage a deletion
  made by the retired installer.
- `crates/history/docs/design/general/the-tree-changing-rewrites.md:118` says
  that regeneration resolves a conflict confined to generated files. The
  handbook is an exception.
- `crates/knowledge/methodology/docs/open-issues/a-one-time-technical-setup-has-no-place-a-project-gets-it-from.md:76`
  uses the CLAUDE.local.md rule as a present example.
- Omitting only the pool's ignore line gives two findings with two
  remedies, one from the pool rule and one from the general private rules.
  This was run. It is a small nuisance and may not deserve an issue.

## Historical evidence for the main explanations

| Choice | Source | What it supports |
| --- | --- | --- |
| Directory ownership and removal of retired pages | Q603 and Q604 | The owner agreed that directory ownership suffices and did not want a notice on pages agents read. At Q607 they thought this might have been too conservative. |
| Ownership declared in the manifest | Q607, commit 178cc18ae | Losing files must not cancel adoption. |
| Bundled methods come from the running binary | Q606 | The owner preferred this and accepted the limitation for our own repository. |
| Old commits keep their edition | Commit 39c5f07ec, and an earlier exchange on historical configuration | Committing instructions preserves what contributors could read. |
| Direct edits to pages | Q1230 to Q1232 | Warn in the catalogue and diagnostic. Leave mechanical protection for later. |
| Register listings retired | Q724 and Q725, then Q746 | Derivable information should be stored only where that delivery helps. The filename stays reserved. |
| Generated collections kept | Q805 to Q808 | The owner leaned slightly in favour, for reading in an editor, and asked for a notice. |
| Broken entries stay visible | Q741 to Q744, limited later by `principle@validate-before-exploration` | The list serves repair. It no longer justifies exploring a broken record. |
| Private ignore rules | Version 0.12.0, `local-file-ignored` | The owner reported writing the file without a branch and agents committing everything. |
| `--fix` apart from `--staged` | Baseline text | The owner judged the argument not definitive. The draft keeps that. |

Commit a9dec4138 retired the installer, and no release tag contains it. The
managed block therefore existed only in development builds. The last release tag
is v0.12.0.

## Checks on the drafts

I copied the drafts into a disposable clone. The clone needed three
adaptations. I changed the pinned version, renamed the packages and left
Rust sources, changelog settings and commit settings out, because the checker refuses
a build from another checkout. At commit 9a5ccbceb the unmodified record
passed there.
With the drafts, all 12 findings were citations of absorbed subjects listed
above. The redirects were not applied in that trial. Rust callers were found by a text search. I also opened three of the
subjects with `show`. The full gates were not run.

**A mistake to disclose.** My first trial failed to enter its disposable directory, and
the commands that followed ran `git add` and `git commit` in the feature
worktree. The tree was clean, Git answered that there was nothing to commit
and the recent history showed no commit of mine. Later trials verified their
repository before running.

## Open questions

1. **Should `check --fix` delete an untracked file it has no copy of?**
   Ownership of the directory was agreed, and the changelog tells adopters
   that unlisted files are retired. `principle@protect-project-work` asks for
   care with work that exists nowhere else. One option is to refuse for a file
   absent from both HEAD and the index. That adds little obstacle to routine
   regeneration, unlike the general protection set aside at Q1232.
   I recommend raising this with the owner. The draft describes today's
   behaviour and marks no gap.
2. **Should the checker still mention CLAUDE.local.md?** Early in the redesign,
   Claude Code's documentation said that this file or a CLAUDE.md turns off
   loading of AGENTS.md by default. If that still holds, a leftover file could
   hide the project's instructions as well as leak machine facts. I did not
   test the current client.
3. **When can the old Claude reading go?** The draft ties it to the last
   supported project that checks commits from before its migration. I found no
   agreed date. `issue@model@retiring-legacy-records` is the nearest existing
   discussion.
4. **Should an extension be stopped from claiming an authored file?** A list of
   reserved paths cannot cover a project's own documents. Requiring a notice,
   as the collections do, is one possibility. I have no report of this
   happening.

## Limits of this investigation

I searched the discussion by terms and question numbers and did not read it
through. I read the code paths for checking, staging and replay, and did
not examine Windows behaviour beyond the existing tests and a clone
with line ending conversion on Linux. The claim that three texts defeated the old scanner
comes from the baseline record, and I did not reproduce it.
