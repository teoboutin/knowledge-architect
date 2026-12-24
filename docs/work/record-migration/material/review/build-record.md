# Record review: how we build and test (b9a02f4ea)

The owner's messages were copied into my context. I did not receive the working conversation.

Questions: is anything lost; is anything unsupported (quotations sampled in transcripts); do citing texts still hold;
is removing `consider-portability` sound; do the texts agree with code and configuration.

## Findings

### 1. The narrowed foreign-build refusal has no effect in this repository (demonstrated defect)
`design@check@a-foreign-build-is-refused` says that `show`, `id`, `issues`, `anchors`, `partition`, `changelog`, `transcript`, `worktree`
and the other `history` commands run with a build of another checkout. CHANGELOG.md, crates/cli/CHANGELOG.md, crates/cli/src/lib.rs and
71feed0cf say the same.
I built klarch in slot 5 and ran it in worktrees/features/record-migration. `show`, `issues`, `anchors`, `transcript list`, `worktree list`,
`history backups` and `history list-large-paths` all exit 2 with `"self" is only valid where the checker is built from this tree`.
Cause: dispatch.rs skips refuse_a_foreign_build, then calls refuse_another_version. Our manifest pins "self", which a foreign build never
satisfies. Only commands dispatched before the manifest (`mutate`) escape; I tried `mutate run --help` only.
The test in crates/testing/tests/binary.rs uses a mock project that does not pin "self", so it cannot see this.
Consequence: the case behind the owner's doubt (codex:01a27ad6 L61303), an agent here using another checkout's binary, is still refused,
now with advice that does not fit. The issue is closed and the owner agreed to Q1520 (c751a0e2 L12760).
Not tried: a project with an ordinary version pin, where the change should work.

### 2. Two owner quotations lost their qualification (demonstrated)
`development-optimisation`:
- "it is always worth it to ask for deps..." The owner wrote "Probably, it is always worth it..." (d0585b8d L3123). The page says they "think" it
  under the heading "Dependencies, always".
- "...a lesser part of the work done during test suite" stops mid-sentence, unmarked. It goes on ", and probably won't grow in share, since planned
  crates such as rewrite would probably end up with most of their work being spawning git subprocesses" (d0585b8d L3071). That speaks against
  the expectation quoted further down (79378b66 L2488, two weeks later). A reader deciding on level 1 should see both.

### 3. The condition for switching our crates to level 1 lost half its terms and a measured cost (demonstrated)
Old: switch if the local iteration is shorter AND the warm Linux job no longer, beyond the spread between samples. New: "When the Linux job is no slower with
it, nothing speaks for 0 any more", and release.md step 9 tells the agent to change the profile on that alone.
Something does speak for 0. build-today.md measured the first build at 139 s against 65 s (477 against 239 s of processor time), dff8505d3
19.9 against 11.4 s. The page gives first-build times for dependencies and omits these. Every new slot pays them.

### 4. The advice on build scripts contradicts the new grounding (demonstrated)
`a-build-is-tied-to-its-checkout`: a build script "would have to name the variable for itself". `shared-target-directory` shows that naming it reruns
the script without recompiling it. I reran the script: checkout b got "ran in b, source of a". The script must also read the variable.
The test in tools/xtask/tests/checkout.rs accepts the rerun line alone. We have no build script today, so this bites the first one added.

### 5. Stale or unsupported sentences (small)
- a-linked-manifest-splits-the-readers.md line 74: that Windows needs no goal of its own, "The owner said so in platforms-served". That page
  does not say it. The source is f12cd479 L205.
- crates/knowledge/check/src/commands/mod.rs line 48: main refuses a foreign build "before any command".
- tools/xtask/tests/apart_from_git.rs: without the runner a rebase "commits fixtures to the branch being rebased". build-today.md found that in the
  real rebase the branch had not moved. Commits appeared in another trial, with the variables set by hand.
- transcript issue the-transcripts-of-a-windows-machine-can-be-missed: platforms-served "includes" development on Windows. The page now says that is
  supported on Linux alone.
- run-apart-from-git.sh matches `*/deps/*` anywhere in the path. A program from a checkout below a directory named `deps` loses GIT_INDEX_FILE
  (tried). Rare.

## Knowledge at risk
`platform-skips` says 23 of 31 marks give no reference and that review does not notice. The issue that proposed a check for such marks
was deleted in 904585cd4, and I found no successor. The investigator had advised keeping it.

## What held
- Quotations opened in the transcripts: platform aim (1e82b811 L209), skips (L309, L471), "never claimed" (codex:01a27ad6 L38938), findings and repair
  texts (a3408280 L5), sweep (f12cd479 L792), "hard to rank", "remeasured", W (79378b66), toolchain pin (L4242), refusal doubt (L61303),
  "watched once in a while" and "not optimal" (d0585b8d L3144, L3155), whole/partial builds (5cd482cf L204), no Rust (c2ce8874 L2745),
  debatable linear history (L75729). Faithful, except finding 2.
- Removing `consider-portability`: sound. I found no owner request for it, no current text cites it outside plans, and `platforms-served` keeps the
  useful distinction (gates on three systems, workflow advice for Linux).
- No current text cites a removed subject outside plan material. `cargo klarch check` passes.
- Grounding scripts for Git's variables, shared target directories and sccache reproduce their tables.
- The refusing side of the command table matches dispatch.rs; `check` and `commits` refused when tried.
- The df1df700d repairs on Rust scope, linear history, headings and non-use agree with their sources.

## Not examined
Windows, macOS, CI, a full suite run, a real `git rebase -x`, timings, most mutations, the 425 negated fragments, every one of the 71 or so platform marks,
and b9a02f4ea beyond its diffstat, message and adoption.md.
