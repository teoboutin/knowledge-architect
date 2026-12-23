# General review of b12a4c865 against origin/main 3073f9161

Read in slot 4. Scratch: this directory. I started without the conversation
that produced the work. My context held the owner's global instructions only.

## Conclusion

Nothing found blocks integration. The boundaries are sensible, the parts fit, and
nothing v0.12.0 offered is broken by this branch. One design subject still
describes the removed server as present. The rest are small.

## Findings

### 1. The root design still says klarch has a stdio server (demonstrated, fix)
docs/design/components.md:469-472, `design@knowledge-architect@one-program-for-the-tools`:
"`changelog` and the workflow operations including the stdio server are its
commands. A separate server binary could silently deliver another version of the
methodology after a pin move." There are no workflow operations and no server.
The subject governs whether a new tool becomes a klarch command, and it is cited
in about nine other places. A reader considering issue@query@record-queries-through-mcp
would conclude that a server exists. The point about a separate server binary
skewing versions is worth keeping, reworded as a condition for a future server.

### 2. The checker requires an ignore rule the changelog no longer mentions (demonstrated, small)
crates/knowledge/check/src/check/agents.rs:43 fails a project without the
literal line /.knowledge-architect/state/. I made a project with
`init --docs-only`, deleted that line and `check` exited 1 with
".gitignore  ineffective or overly broad rules for machine information and Work state".
- The branch cut "and operation state" from the migration entry in
  crates/cli/CHANGELOG.md. "Next release" now names only the worktrees/ rule.
  Someone who edits .gitignore by hand from the changelog fails the check.
  Someone who uses `setup --apply` gets all three rules.
- The message (check/src/check/agents/finding.rs:46) names "Work state", an
  unreleased concept that no longer exists. It does not name the missing line.
- crates/knowledge/check/docs/design/agent-configuration.md:153 says state/ holds
  "Saved sessions, reports and other working evidence". Nothing writes those now.
  Its only writer is `setup --migrate` (create/src/setup.rs:94,317,369), which
  retains legacy files there.
The rule itself has to stay for now, as material/removal/execution.md:458 says.
Step 8 of the plan retires `setup --migrate`, the last writer. The plan does not
connect the two, so note there that the rule needs deciding with step 8.

### 3. Leftover wording that describes launching or operations (demonstrated, trivial)
- crates/cli/README.md, exit code table, row 0: "or an operation status returned
  to the caller". No command returns one.
- crates/knowledge/check/docs/design/agent-configuration.md:4: a project "chooses
  which workers it can launch". The same file, line 14 on, now says the list only
  selects who gets definitions.
- crates/cli/src/cli/mod.rs:128, shown in `klarch --help`: partition prints
  inventories "without launching workers". README:66 says "without dispatch".
  No command launches anything, so the contrast puzzles a newcomer. The changelog
  dropped the same phrase in this branch.
- crates/cli/CHANGELOG.md, Migration: "Repair invalid or ambiguous design subject
  identifiers before dispatch". Dispatch was the manager's. "before
  partitioning", as the query entry has it.

### 4. Placeholders: the plan leaves open what the release procedure settles (handoff)
docs/plans/native-delegation/README.md:177 says crates.io holds 0.0.0 placeholders
for "at least" execution and local-state and that the owner decides. The release
instructions already say that, after the merge of a branch removing a crate whose
only version is its placeholder, the owner deletes it on crates.io, and that the
session tells the owner as soon as the merge lands. The plan has no pointer to
this. Seven crates left. The publishing script in the owner's local
placeholder directory lists all seven. I did not query crates.io, so which were published
is unverified. Name the seven and link the procedure, or the notice is easily
lost at merge.

## Questions

### Architecture
- **harnesses without code: sound.** Files in transcript, worktree-pool, create,
  query, knowledge, methodology and the root cite it, so the stated condition for reconsidering
  it ("nobody but one neighbour consults it") is far from met. knowledge is a
  precedent for a component without a crate. Its README routes neighbouring
  questions to transcript, methodology and the root.
- **components.md** drops the removed subjects cleanly except finding 1.
- **`cli::Embedding`** loses `prefix`, whose only use was relaunching the
  executable. The three remaining fields are all read. Scaffold, doc example
  and README agree. Embedding is absent from v0.12.0, so no released caller breaks.
- **transcript and worktree-pool**: the crate roots now export what the command
  uses, close to v0.12.0's lists (worktree-pool adds `feature_paths`, which cli
  needs). `Evidence` keeps role and actor, which `--json` prints. No dead code:
  clippy over all targets is clean. No released item was removed by this branch.

### Fitness and the "never released" claim
Confirmed from the tags. No tag contains crates/orchestration, execution, agents,
journal, local-state or harnesses, and no tag's command enum has mcp, journal or
operation. v0.12.0 had agent-skills and `worklist`, whose retirement is
announced. Omitting the removed parts is right. The removed entry on managed
workers described only unreleased behaviour. The limit is the placeholders above.
README.md, CRATES-IO.md, the command list and `--help` describe the program as it
is, apart from finding 3. mcp, journal and operation exit 2 as unknown commands.

### Fit between parts
- `cargo klarch check` passes, and `commits origin/main..HEAD` passes for every
  commit.
- The release workflow's two crate lists match the workspace, and so does the
  test's copy in tools/xtask/tests/workflows.rs.
- The commit messages match what I sampled: the retained tests exist
  (codex.rs, event.rs, take.rs, release.rs), partition stays, the changelog
  announces no removal.
- introduction.txt, previous.txt and the AGENTS.md of the test projects still
  mention MCP and managed workers. They reproduce an older edition that the
  upgrade recognises. This is not a defect.

## Challenges the work withstood
- A closed issue about transcripts, transcript-tool-discovery, looked wrongly
  dropped with the journal. Its defect was in the journal's reader.
- The agent that hung on stdin lost its issue. The incident is in
  harnesses/docs/grounding/agent-commands.md with a newer trial.
- Unused dependencies: none found in the manifests, except regex and serde in
  tools/xtask, which my text search flagged. This branch did not touch them and
  I did not pursue it.

## What I ran, and gaps
Built the workspace. The full tests of cli, transcript, worktree-pool, testing,
create and xtask pass (test.log, exit 0, for all but xtask). Clippy clean. I did not
run the gates, build on Windows or macOS, query crates.io, or read the new
grounding pages and handbook changes closely, which other readers cover.
