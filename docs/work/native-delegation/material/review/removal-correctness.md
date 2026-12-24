# Correctness review of b12a4c865 against origin/main (3073f9161)

## Questions given

1. Does what remains work, and would its tests notice if it stopped?
2. Did deleting a test, or a module with its tests, drop coverage of behaviour that still exists?
3. Does anything left refer to, or need, something removed? Is anything still dead?

I started without the author's conversation. My context held the owner's global
CLAUDE.md, AGENTS.md and the branch's commit list, but no exchange about the work.
I read part of the branch's plan after forming the list of mutations.

## Conclusion

What remains works. I found no functional defect and no dependency on a removed
part. Two deleted transcript tests were the only cover for Codex behaviour that
still exists, and the replacement test does not restore it. One matters: the rule
that private reasoning stays out of transcripts now has no test.

## Findings

### 1. Nothing now tests that Codex reasoning stays out of a transcript (coverage lost, demonstrated)

`crates/transcript/src/reader/codex.rs:330` drops a `response_item` of type
`reasoning`. The design promises it: "Exclude private reasoning"
(crates/transcript/docs/design/general/the-transcripts.md:63).

Mutation: `"reasoning" => Some((Label::Agent, p.to_string(), None))`. `transcript
show` and `search` would then present reasoning as the agent's words.

| Tree | Result |
| --- | --- |
| main | caught by `command::review::tests::captured` ("private-marker") |
| this branch | survives every test of transcript, testing and xtask |

The deleted test covered it through the shared decoder. A `reasoning` row and an
absence assertion in `one_answer_and_the_whole_mcp_call`
(crates/testing/tests/transcript/codex.rs) would restore it.

The second form, a completed item of type `Reasoning` (codex.rs:171), was
untested on main too. The same mutation survives on both. One row more covers it.

### 2. The replacement test no longer checks that known Codex records give no gap (coverage lost, demonstrated)

The deleted `codex_keeps_one_answer_and_the_full_mcp_observation` also asserted
that its ordinary records produced no gap. Its replacement checks one answer and
the MCP call only.

Mutation: remove `"task_complete"` from the ignored kinds at codex.rs:119-124. The
answer still appears once, but each finished Codex turn adds an "unclassified
record" gap.

| Tree | Result |
| --- | --- |
| main | caught by the deleted test |
| this branch | survives every test of transcript, testing and xtask |

Consequence: false notices of missing evidence, which a transcript reviewer is
told to inspect. Asserting that the output holds no "unclassified" would restore it.
The author's own mutation, decoding `task_complete` as a message, is different.

### 3. `Manifest::serves_codex` lost its last production caller (dead code, small)

crates/knowledge/model/src/manifest.rs:806. On main its one caller was
crates/cli/src/cli/operation/workers.rs:24. Only crates/knowledge/model/src/manifest/tests.rs
uses it now. It is public, so the compiler stays silent. Keeping it beside
`serves_claude` may be deliberate. That is a choice, not a defect.

### 4. The comment on `Embedding` describes a removed field (small)

crates/cli/src/cli/dispatch.rs:3 says "Build inventory and invocation convention
supplied by the embedding program". The invocation convention was `prefix`, which
this branch removes.

### 5. The new take test covers less than its first sentence says (already so on main, small)

`a_failed_take_keeps_its_warnings` (crates/worktree-pool/src/take.rs) tests
`take_slots`. It says a failed take "still names the old holders". The printing is
in `take`. Printing warnings only on success survives the tests of worktree-pool,
testing and cli. The deleted test did not reach that loop either, so the branch
lost nothing here.

## What I checked

- `cargo build --workspace --all-targets --locked`: no warning. `cargo test
  --workspace --locked --no-fail-fast`: all pass. `cargo klarch check`: no findings.
- `cargo check -p` on each of the 14 published crates alone passes, so none
  relied on features the removed crates enabled.
- Release workflow: both lists hold the 14 crates left in the workspace. The order
  is unchanged apart from the deletions. tools/xtask/tests/workflows.rs agrees.
- Read in full: the diffs of cli, transcript, worktree-pool, query, methodology,
  create's scaffold and testing, with the deleted transcript tests and mcp.rs. In
  ground.rs I read the partition and closed-reader tests and the names and
  comments of the others. For delivery I read test names and comments, and no code
  of it remains.
- Every library item the deleted files imported still has another caller, except
  `serves_codex`. A scan of names whose use fell found nothing else newly dead. It
  reports names left with four uses or fewer, so it can miss a common name.

Mutations the tests on this branch caught: attribution of peer, unknown, agent and
injected entries. JSON actor and recorded role. An unanswered Codex call. A dropped
MCP result. A repeated Codex answer. Cuts lost in `thin`. Stale-lease warnings. The
exit code of a second release. The version and foreign-build refusals in
`dispatch`. The exit code on a closed stdout. `partition --bodies`. Issue filters.

Survivors that are not losses of this branch:

| Mutation | On main |
| --- | --- |
| Coordinator messages attributed to the owner | survives too |
| A failed MCP call shown as successful | survives too |
| Codex `recorded_role` taken from the type alone | survives too |
| Suggested build jobs computed from one core | not run, code only moved |
| `mutate` without its foreign-build refusal | not run, code unchanged |

For main I ran the library tests of transcript and testing and the integration
tests transcript and transcript_redact.

Remaining mentions of MCP, `guidance` and paging in
crates/knowledge/methodology/src/introduction.txt, previous.txt and the five test
projects are older editions used to recognise an upgrade. The ignore rule for
.knowledge-architect/state/ is still written by setup. The branch's report
material/removal/execution.md:458 says setup keeps recovery files there. I did not
trace that myself.

## Not established

- `cargo publish --dry-run` needs the network and I ran it offline, so packaging is
  unchecked. The release procedure runs it.
- Windows and macOS: I relied on the gate log's Windows clippy line. It records no
  tests on either system.
- I started no real harness session.
- I did not check crates.io for the state of the placeholders.

Logs and scripts are beside this file: test.log, mut1.log, mut2.log, mut-main.log,
mut-head.log, mut.py, mutmain.py. The slot is clean at b12a4c865 and no process of
mine is left running.
