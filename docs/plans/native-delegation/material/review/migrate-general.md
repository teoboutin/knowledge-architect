# Review of c6512ba81 against 7598d777e (step 8, retire `setup --migrate`)

I started fresh. My context held three of the owner's or coordinator's messages
("start step 8", methodology.toml should go, delete local state) and the
repository instructions. I read the role, AGENTS.md and guide.md, and did not
read the authoring, recording or review methods in full.

## Verdict

The code change is sound and the upgrade works. Repair findings 1 and 2 before
integration. Findings 3 to 6 are smaller. Finding 7 is a question for the owner.

## Findings

### 1. Three untouched passages still describe the removed command (defect, record)

- crates/knowledge/check/docs/design/agent-configuration.md, in "A name can
  classify a file and still not prove who wrote it": "Migration now compares
  contents before it moves anything, under `design@create@setup-ownership`."
  Nothing compares or moves now, and the cited subject says the opposite.
- crates/knowledge/check/docs/design/generated-files-and-fixes.md:318-320:
  "Migration needs judgement about who wrote what and has its own command,
  under `design@create@setup-ownership`." There is no such command.
- docs/design/tools-and-workflow/what-the-tools-and-the-workflow-hold-to-together.md,
  "How the boundary differs by operation", Adoption: "Preserve project prose
  and verified legacy bytes during setup." Setup verifies nothing now.

Also loose: agent-configuration.md:142 "Setup handles adoption and migration",
and crates/cli/README.md:360 "Keep recovery material until the owner has
reconciled", which referred to the recovery directory (it can still be read as
the contributor's own backup). The citations resolve, so `check` cannot see
any of this. A reader deciding whether `check --fix` may remove an old file
would be sent to a safeguard that is gone.

### 2. The changelog order leaves `generate` and `check` refusing (defect, fitness)

The entry on `setup --handbook` comes first and says "Edit the sources and run
`generate`". On an unmodified 0.12.0 project, after `setup --handbook --apply`,
`generate` exits 2 and `check` reports 233 findings, all in the old installed
files (`##how-to-report is written in ..., which is no heading register home`).
The advice on each finding, "move it there, or delete it", is about headings.
It never says that the whole file is obsolete. Before this commit `--migrate`
removed the files in the same step, so the state did not arise.

After step 2 of the removal entry the deletions must also be staged. Until
then `check` and `generate` refuse with 38 findings, whose advice is clear
("stage the deletion").

The end state is good. After staging and `generate`, `check` and `commits`
pass and the project's own .claude/agents/my-agent.md is untouched. What is
missing is one sentence: remove the old files and stage that before the first
`generate`.

### 3. "If it passes, those files are exact copies" has an exception (defect, small)

Stated in changelog step 1, in `design@create@setup-ownership` ("passes only
if every file under our prefix is the exact copy it shipped"), and in the
commit message ("already proves"). Tried with a real v0.12.0 build:

| Case | Old `check` |
| --- | --- |
| Clean installation | passes |
| Line added to an installed agent | fails, names the file |
| Extra untracked file in .claude/skills/knowledge-architect-review/ | fails, names the file |
| The same extra file, ignored by Git | **passes** |
| Edited agent, `[agents] harness = []` | fails, 233 findings |

The old check reads the files Git lists, so it does not see ignored ones.
Step 2 then deletes the directory with the ignored file in it, and Git has no
copy. This is rare, but it is a loss of the kind the subject exists to prevent.
Limiting the claim to files Git does not ignore, or asking the reader to look at
`git status --ignored .claude`, would make it true. The comparison also
disregards line endings, which does not matter here.

### 4. A deleted test covered behaviour that remains (test gap)

`ambiguous_comment_fails` tested that an indented `%%` line is refused. The
guard is still in crates/knowledge/methodology/src/expand.rs ("ambiguous
comment at line"), and I saw it work through `generate`. Replacing its condition
with `false` was caught at 7598d777e by that test alone. At c6512ba81 all the
tests of the methodology, cli, testing, create, check and model crates pass
with the same mutation. The other half of the old test, comments in fences,
changed meaning with the mode and is held by `examples_survive_expansion`.
The commit message says that the tests of nesting and invalid fragments moved
to the remaining mode. It does not mention this one.

### 5. The commit message and plan overstate two things (small)

- The title says "drop formats no release had". See finding 7: one remains.
- "already proves that they are unmodified copies": see finding 3.

### 6. Setup's doc comment (cosmetic)

crates/create/src/setup.rs:197-198 has a line of about 130 characters left by
the edit.

### 7. Question for the owner: another format no release had is still read

The owner's ground for methodology.toml was that 0.12.0 never had it. The same
holds for the managed block `<!-- knowledge-architect:begin -->` in AGENTS.md.
`git grep` finds neither the marker nor AGENTS.md in the Rust sources of
v0.12.0. Still present for it: methodology/src/handbook/previous.txt,
the recognition in upgrade.rs, introduction.rs, the first-line test in
check/src/commands/history/tree.rs and the branch without a handbook in
phases.rs, which this commit edited. Removing it is larger: the five test
projects rest on it, and `commits` uses it to read this repository's own
development history. So keeping it may be right. The commit neither removes it
nor says why it stays.

## What withstood examination

- **Upgrade trial.** Built v0.12.0 from its tag, made a project with one
  component, prose in CLAUDE.md, a CLAUDE.local.md and an agent of its own.
  Migrated descriptions, design and plans, then setup, removal steps 2 to 4,
  generate. Final `check` and `commits` pass. AGENTS.md carries the moved prose.
  Repeating `setup` says "Already current".
- The ignore rule for local.md is present after `setup`, so step 4's check
  succeeds in the documented order.
- `setup --migrate` is refused with a normal argument error.
- `init`, `new-component`, `check`, `commits`, `generate` work with the new
  binary. New projects get two ignore rules.
- **Suites at c6512ba81.** Workspace tests pass, as do fmt, clippy with
  warnings denied, the documentation build, `klarch check` and
  `klarch commits`. Cargo.lock is current. I did not run the full
  `cargo x gates --merge-ready` or clippy for Windows.
- **Mutations caught at c6512ba81:** the fragment name check, the nesting limit
  through the cache, fragments or comments altered in fences, and the refusal
  of a component under local.md.
- **Mutations that survive now and before this commit, so not caused by it:**
  accepting an unclosed fence, dropping the coverage question for local.md in
  phases.rs, and setup's refusal of an ignored AGENTS.md (`adopt` asks again
  during adoption). Also uncaught now: the 1 MiB limit, not tried on the base,
  and AGENTS.md visibility without a handbook, whose predecessor for
  methodology.toml was uncaught too.
- No code or manifest still refers to `sha2`, the fingerprints, `Project` or
  .knowledge-architect/state/. An existing state/ directory with a file did not
  make `check` fail in a trial, but Git now lists it. The principal
  checkout here no longer has one.
- The changelog needs no entry for `--migrate`, methodology.toml or state/,
  since none was released. The root changelog matches its sources.
- The reason against judging ownership by name, and the reason for removing the
  command, are both kept in `design@create@setup-ownership`.

## Limits

- Claude Code loading behaviour (AGENTS.md beside a CLAUDE.md, two agents with
  one name) was not tried. The record supports it.
- The trial project had an empty record. Upgrades from versions before 0.12.0
  were not tried.
- The trial projects and the v0.12.0 build remain in this scratch directory.
  Nothing is running. The slot is at c6512ba81 with no changes.
