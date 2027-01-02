# Grounding subjects whose identifier would mislead

Read at 47d2e4922. All 132 entries read whole, as listed by `cargo klarch list grounding`.

| Kind | Entries | Citations to read again |
| --- | ---: | ---: |
| Misleads | 11 | 26 |
| Tells too little | 22 | 49 |
| Left alone | 99 | |

Limits. The listing prints identifier and title together, so I saw the titles before I wrote down what each bare identifier suggests. For names that seemed plain I wrote nothing down. My reading is that of one person, and the border between "tells too little" and "not perfect" is soft. I did not check the findings themselves. Citations are occurrences in tracked files by `git grep -oF`. The proposed names were all free in `cargo klarch id`.

## Misleading

| Entry | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | ---: |
| `grounding@methodology@review-scope` | How much one review should cover | thaum splits modules above 800 lines. No measurement or reason was recorded for the number, and one enum exceeds it whatever is moved. | `thaum-gives-no-reason-for-its-module-line-limit` | 1 |
| `grounding@methodology@compatibility-exceptions` | Exceptions to our own promise of compatibility. **The title misleads too**: "Which public items users can rely on". | Two Rust RFCs list classes of breaking change that a minor release may make. The entry ends by saying that they never exempt a class of items. | `rust-allows-some-breaking-changes-in-minor-releases` | 1 |
| `grounding@methodology@workflow-consistency` | That the workflow is consistent, or how we keep it so | Nine inconsistencies among copied rules, and owner citations that were only approvals or were altered. All four citers use it for the words of the owner, which neither name nor **title** ("Disagreements between instructions and what reports establish") mentions. | `misattributed-owner-words-and-conflicting-rules` | 4 |
| `grounding@methodology@record-search-coverage` | What `klarch search` covers | How the graded searches by many agents, since retired, selected entries, what they missed and what they cost. `grounding@query@ways-to-search-a-record` is the one on today's command. | `record-searches-by-teams-of-agents` | 4 |
| `grounding@methodology@workflow-probes` | Trials of the present workflow | Mostly counts from before 0.13: disputes about splitting decisions, rounds of review, lengths of titles, beside two small probes. **The title** ("Following a format and tracking decisions") fits the first item only. | `early-counts-on-decisions-and-review-rounds` (a split would allow a better one) | 4 |
| `grounding@knowledge-architect@name-policy` | Our policy for names, for example of entries or crates | What the usage policy of crates.io says about holding a crate name. Do not shorten it to "forbids reserving names": versions-and-releases.md tells that we once read it too strictly and the owner corrected it. | `what-justifies-reserving-a-crates-io-name` | 3 |
| `grounding@knowledge-architect@cleanup-guarantees` | That some cleanup is guaranteed, of anything | Which of five crates for temporary directories remove what, and when. After a kill, some remove leftovers in a later run and `tempfile` does not. | `what-temporary-directory-crates-remove` | 2 |
| `grounding@transcript@configuration-root` | Where Claude Code or Codex keeps its configuration and sessions, the subject of this component | `XDG_CONFIG_HOME` counts only if set and absolute. It places our `redact.toml`. | `xdg-config-home-when-unset-or-relative` | 4 |
| `grounding@model@bare-links` | URLs written without link syntax | Which characters, above all parentheses, a link target may hold without angle brackets | `parentheses-in-a-commonmark-link-destination` | 1 |
| `grounding@cargo-reader@metadata-resolution` | The `resolve` graph, which is in `grounding@cargo-reader@metadata-output` | What `cargo metadata` writes, downloads or refuses under `--locked` and `--offline` | `cargo-metadata-when-locked-or-offline` | 2 |
| `grounding@harnesses@lessons-of-our-launcher` | That we have a launcher | The launcher was removed in December 2026. The entry holds questions to settle before launching agents by program again. | `questions-before-launching-agents-by-program` | 0 |

## Telling too little

| Entry | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | ---: |
| `grounding@methodology@audit-findings` | Findings of some audit, perhaps still open | Counts from old audits and goal reviews: many late findings lay in text that earlier repairs had written, and few warnings were needed. The title "What repeated scrutiny exposed" adds little. Three of the seven citations want only the passage on warnings, which could be an entry of its own. | `what-repeated-audits-and-goal-reviews-found` | 7 |
| `grounding@methodology@intake-reliability` | Nothing, unless one knows the "intake" of 0.12 | 14 of 40 findings in retrospective reports would have been recorded or applied wrongly | `how-far-session-reports-could-be-trusted` | 5 |
| `grounding@methodology@shared-wording` | That texts share phrases | Copies of a rule lost a condition, contradicted each other or drifted from the design | `copied-instructions-drifted-and-lost-conditions` | 4 |
| `grounding@methodology@nested-activities` | Tasks within tasks | Six Rust edits and the design entries of three sessions were written without loading the skill that governed them. The title says "How instructions reached contributors", and the entry is about cases where they did not. | `edits-made-without-reading-the-governing-skill` | 1 |
| `grounding@methodology@report-custody` | Who keeps reports | Reports were condensed, emptied, overwritten or lost. An agent reliably writes its file when the assignment names it. | `agent-reports-can-get-lost-on-the-way` | 2 |
| `grounding@methodology@minor-verdicts` | A term of the retired graded searches | Requirements were overlooked among hundreds of light remarks in search reports | `requirements-overlooked-in-long-search-reports` | 0 |
| `grounding@methodology@trial-of-the-challenge` | Which challenge? | Two texts asking an agent to challenge the owner were compared, and the trial could not tell them apart | `trial-of-telling-agents-to-challenge-the-owner` | 3 |
| `grounding@methodology@stable-goals` | That goals must not change, a reading the entry rejects | Other fields keep a goal precise and lasting by naming no solution | `goals-stay-precise-without-naming-a-solution` | 2 |
| `grounding@methodology@workspace-examples` | Sample workspaces | Cargo's rules on path dependencies and cycles between crates, then two projects as examples | `what-cargo-allows-across-crate-boundaries` | 1 |
| `grounding@harnesses@native-delivery-trial` | "Native" and "delivery" speak only to who knew our own launcher | In 33 launches on each harness the agents received their exact role definition and the project map | `role-definitions-arrived-whole-in-trials` | 3 |
| `grounding@harnesses@claude-workflows` | Ways of working with Claude | The Workflow tool gives the session only what its script returns, never the replies of the agents | `a-claude-workflow-keeps-its-agents-replies` | 1 |
| `grounding@harnesses@claude-worktree-transcript` | Where the transcript of a worktree session is, which is in `grounding@harnesses@session-files` | The stored branch can be `HEAD`, so a filter by branch misses the session | `a-branch-filter-can-miss-a-worktree-session` | 2 |
| `grounding@harnesses@second-agents-file` | A second file of what kind? | Reading a file in a slot adds that slot's AGENTS.md, and its skills, to the agent's context | `reading-in-another-checkout-can-add-its-agents-file` | 2 |
| `grounding@version-control@commit-messages` | Our conventions for commit messages. `design-area@check@commit-messages` has the same name and is about them. | Git alters the bytes of a message when it prints or writes one | `a-commit-message-can-change-when-read-or-written` | 4 |
| `grounding@version-control@writing-refs` | How refs are written in general | Writing or deleting a symbolic ref acts on its target unless `--no-deref` is given | `writing-a-symbolic-ref-changes-its-target` | 2 |
| `grounding@check@version-compatibility` | Which klarch versions work with a record | Which version bumps Cargo treats as incompatible | `which-releases-cargo-considers-compatible` | 3 |
| `grounding@cargo-reader@pin-change` | A pin of what? **The title misleads**: the entry does not say which binary runs. | `cargo run` resolves an edited pin and writes `Cargo.lock` before the program starts, so a `--locked` call inside it passes | `cargo-run-updates-the-lock-after-an-edited-pin` | 1 |
| `grounding@model@line-boundaries` | Lines of what? | In CommonMark a carriage return alone ends a line, and a reader that splits at line feeds misses it | `a-lone-carriage-return-ends-a-commonmark-line` | 1 |
| `grounding@knowledge-architect@test-selection` | How to choose tests | `cargo test` exits 0 when no test has the given name. nextest does not. | `cargo-test-passes-when-no-test-matches` | 1 |
| `grounding@knowledge-architect@required-checks` | Which checks a contributor must run here | Which results GitHub counts for a merge requirement. A skipped job counts, a run started by hand does not. | `which-github-checks-satisfy-a-merge-requirement` | 2 |
| `grounding@knowledge-architect@cache-reuse` | A cache of Cargo, sccache or CI, and the first two have entries of their own | Which runs of GitHub Actions can restore a build cache, what it holds and when it goes | `which-ci-runs-can-restore-a-build-cache` | 2 |
| `grounding@knowledge-architect@step-shell` | A step of what? | A step of GitHub Actions gets `pipefail` only if it names `shell: bash` | `github-steps-get-pipefail-only-with-explicit-bash` | 0 |

## Doubtful, left alone

- `grounding@version-control@exit-codes`: says little, but Git is clear from the component. `same-exit-code-for-no-and-failure` would tell more.
- `grounding@version-control@unfinished-operations`: a forced checkout is not in the name. What it is about can still be guessed.
- `grounding@version-control@worktree-lock`: could be taken for the lock of our worktree pool. The entry is about Git's own command, and that it is no lock between processes is partly inferred there, so a name should not state it as settled.
- `grounding@harnesses@bash-tool-shell`: the topic can be guessed. Its title says that `set -e` "has no effect", a little more than observed, since it works in a script and in `bash -c`.
- `grounding@harnesses@agents-file-hidden`: does not say what hides it. The fact is there.
- `grounding@harnesses@native-agent-definitions`: narrower than the entry, which also has limits on writing, numbers of agents and long reports. Seven citations, and nobody would believe something false.
- `grounding@harnesses@codex-history-discovery`: suggests where the files are. The entry compares what Codex's interface returns with the files, which is near enough.
- `grounding@harnesses@session-identity`: a topic and not the answer, that agents share the identifier of their session.
- `grounding@methodology@goal-evaluation`: could mean reviewing the text of a goal. The entry is on how one shows that a goal is met.
- `grounding@methodology@goal-review-methods`: two questions, conflicts and when to stop. The name covers both loosely.
- `grounding@methodology@plan-audit-results`: would say more as `plan-audits-caught-mistaken-premises`.
- `grounding@knowledge-architect@workflow-triggers`: "workflow" is also our own word. "Triggers" points to GitHub.
- `grounding@knowledge-architect@memory-exhaustion`, `grounding@knowledge-architect@termination-evidence`, `grounding@knowledge-architect@waiting-for-a-machine`: general, and still true of what they hold.
- `grounding@cargo-reader@file-patterns`: no mention of `include` and `exclude`. The component narrows it enough.
- `grounding@version-control@hidden-index-state`: its first section, that `git status` writes the index, is outside both name and title.
- Names of areas and of files were not in my share, and I did not judge them.

