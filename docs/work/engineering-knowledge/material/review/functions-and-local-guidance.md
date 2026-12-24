**Verdict:** the sharing guidance works. A developer can make the decision, and the Architecture role gives a reviewer ways to spot the main mistakes. Most of `development.md` survived the move. I'd repair the mutation warning (finding 1) and the pipe advice (finding 2) first, because both miss cases that occur in this repository.

Handbook paths below are relative to `.knowledge-architect/handbook/`.

## Findings

### 1. The xtask README names too few inputs that can block recovery
**Demonstrated defect, medium.** `tools/xtask/README.md:42-52`

- **What it says:** the next `cargo x` can rebuild xtask if you change the mutation library or three transcript files. That reads as the full list.
- **What is true:** xtask also links `knowledge-architect` and `knowledge-architect-gates`. Through them it links nearly every library crate, including git, model, check, history and orchestration.
- **What I tried:** I put a syntax error in `crates/gates/src/lib.rs` with the mutation tool, then killed the run.

| Recovery | Result |
| --- | --- |
| `cargo x mutate restore` | Exit 101. `knowledge-architect-gates` did not compile, and the file stayed mutated. |
| A copy of the xtask binary made beforehand | Exit 0, file restored |

- **Consequence:** someone mutating `crates/gates` or `crates/git` checks the list, sees no match and skips the copy. The recovery command then fails when they need it.
- **Same exposure elsewhere:** `references/oracles.md:81-94` teaches `cargo klarch mutate`, which this checkout also builds from these crates. I inferred this from the alias and dependency tree, and did not run it.
- **What limits it:** the general advice in Implementation and the mutate README is correct. The old text had the same short list, but was about rebuild cost. The new text uses it for recovery.
- **Possible repair:** say that almost any library crate here is an input to both runners, and show the copy command.

### 2. The pipe advice omits how to apply it, and managed workers may not get the setting
**Demonstrated gap, medium.** `references/setup.md:130-141`

The owner wanted the unpiped-gates rule to rest on setup recommending `pipefail`.

- **No mechanism:** setup says to "configure the harness" but not how. This repository uses `"env": {"SHELLOPTS": "pipefail"}` in `.claude/settings.json`. Earlier setup guidance taught that, according to the plan's `material/first-contact/early-delivery.md`.
- **Workers:** in my own worker shell, `false | cat` returned 0. The Claude adapter launches workers with `--setting-sources ""` (`crates/harnesses/claude/src/lib.rs:71`), so project settings are not loaded. Setup never says to test a worker separately.
- **Consequence:** an adopter can pass the check in their session while a worker's `cargo klarch check | tail` still hides a failure.
- **Side effect not mentioned:** with `pipefail`, `git log --oneline | head -1` returned 141 although nothing was wrong. A reader could take that for a failed check.
- **Uncertainty:** a worker might inherit `SHELLOPTS` if its launcher exports it. This batch came from a Codex session, and I did not test a launch from Claude.

### 3. "Outside the principal checkout" no longer rules out the obvious worktrees
**Credible risk, low to medium.** `tools/xtask/README.md:44-46`

- **What was lost:** the old text explicitly included "the session's own in its feature worktree".
- **Two readings:** a feature worktree or pool slot is a separate Git checkout, so it can seem to be outside. On disk, both sit inside the principal checkout: `.knowledge-architect/worktrees/features/` and `.git/klarch/worktrees/`.
- **What I tried:** I removed the `x` alias from the configuration in this pool slot. `cargo x --help` still worked. In an exported copy under `/tmp`, the same removal gave "no such command".
- **Consequence:** the mutation appears to survive because the outer configuration supplies the setting.
- **What limits it:** the next sentence mentions the enclosing checkout, and Implementation says to verify the effective setting.
- **Possible repair:** say "outside its directory tree", and name feature worktrees and pool slots as inside it.

### 4. The release procedure still points to the retired guide
**Demonstrated stale pointer, low.** `.knowledge-architect/release.md:21-22`

- It says "Use development guidance for any code repair". No document has that name now. Pointing to Implementation and the repository guide would fix it.
- AGENTS.md sends someone adding a crate to `release.md`, which never mentions the new published-crate reference. The catalogue entry in AGENTS.md does lead there, so the route exists.

### 5. The sharing advice doesn't ask what sharing would cost
**Opportunity, low to medium.** `methods/implement.md:102-114`

I tried it on two real functions that quote a word for a shell:

- `quoted` in `crates/history/src/backup.rs:112`
- `quote` in `crates/orchestration/src/investigations/drive.rs:33`

The method helped. The history version leaves simple words unquoted for a command people read. The other always quotes, for a generated script. The display choice can vary, while the escaping is a mechanism they could share.

It then stops short. Neither crate depends on the other, so sharing needs a new dependency or a common home. "Share the rule when the answers must stay consistent" gives no help in weighing that against two small copies. The comment on `project_root` in `crates/gates/src/process.rs` shows that dependency independence matters here. One question would help: where would the shared code live, and who would then depend on it?

### 6. "The checker's own sources" is wider than it sounds
**Interpretation risk, low.** `.knowledge-architect/guide.md:144-146`

`cargo klarch check` lists 19 directories whose string literals it treats as data, including `crates/mutate`, `crates/journal` and `crates/execution`. A contributor there may not think of the code as the checker's. The new open issue defers where to teach this. Until then, the guide could say that the check output lists the directories.

## What held up

| Challenge | Result |
| --- | --- |
| Equal thresholds with different purposes | The sensor and plot example separates coincidence from a shared rule. |
| Reviewer facing one rule copied in two places | The existing "Change a shared invariant" question covers it. The new section covers entanglement, over-sharing and needless helpers. |
| A helper with one caller | The text supports a meaningful name without demanding a justification for each helper. |
| Published-crate reference | The text moved intact and is in the catalogue. The paths and searches I tried resolve. Breaking two of its citations made the checker fail, so they are still checked. |
| Scratch directory principle | It keeps the guard, static, prefix and `CARGO_TARGET_TMPDIR` advice. The lint message covers the common mistake for someone who never opens the guide. |
| Recursive gates, CI checks, checker changes | All three are in the guide. |
| Tool defects stay here | The guide and its cited design still cover this. |
| Gate pipe refusal | "On Unix" matches the code. |

## Difficulties with the assignment and tools

- **Transcript range:** lines 1–100 show an unrelated early discussion. The relevant exchange is at L89221–89366. Earlier reviewers reported the same problem.
- **Journal helper:** `./journal` works only from scratch, and my shell's directory changed between calls, so several calls failed.
- **Scratch folders:** `inputs/` and `supplements/` did not exist.

## Coverage and limits

- I read the full diff, the retired guide, the authoring and Implementation methods, the repository guide, and the changed parts of the other files. I also read the owner exchange and two earlier reports in full.
- `cargo klarch check` and the methodology tests passed, and the generated pages are current. I did not run the full gates.
- The experiments ran on Linux only. I did not add a crate by following the reference, or watch another agent use the guidance. The findings show what the text permits, not how often readers go wrong.
- The owner's answers were visible to me before I finished judging, so this is not a fresh newcomer's reading.
- **Possible side effect:** to stop my experiment I ran `pkill` on any process whose command was exactly `sleep 60`. It could have ended an identical command from another of your sessions. I saw no sign of that, but did not check beforehand.
- I restored the checkout and removed my temporary files. Nothing I started is still running, and I launched no paid work.
