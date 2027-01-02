# Issue identifiers that would mislead

Checkout: pool slot 1 at 47d2e4922. I read all 126 open issues that `cargo klarch list issue` prints, each of them whole. The issue files inside the mock
projects of crates/testing/tests/projects/ are test data and left out.

- **15 mislead.**
- **13 tell too little.**
- **98 I left alone.** 15 of them were doubtful and are listed below.

Two titles mislead as well: those of `a-typed-command-prints-…` and `passages-that-say-the-same-thing-twice`. One more states a suspicion as a fact, that of `a-test-can-run-a-file-…`.

How I read: for an identifier that is a sentence, the expectation was that sentence. For the 41 others I wrote it down first (expectations.md beside this file).
I had already seen about 30 titles in the listing by then, so for those the reading was not blind.

`cargo klarch id` reports every proposed name free. Citations are occurrences of the full citation by `git grep -oF`, over the whole tree.

## Entries that need attention

The component stands in the citation. M is misleads, L is tells too little. Within each kind, the strongest cases come first.

| | Entry | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | --- | ---: |
| M | `issue@check@a-submodule-is-a-project-of-its-own` | It is settled that a submodule counts as its own project | It is undecided between two answers. Today nothing in a submodule is read | `what-is-a-submodule-to-its-project` | 1 |
| M | `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` | Every typed command prints, the opposite of `design@knowledge-architect@a-typed-command-returns-its-outcome` | The commands of check, query, worktree-pool and transcript already return an outcome. History and project creation print. **The title says "Most commands print", which the section "What exists" contradicts** | `some-commands-print-instead-of-returning-a-result` | 7 |
| M | `issue@testing@a-test-of-what-klarch-does-runs-the-built-binary` | A rule, or a fact: such a test has to start the binary | The reverse is wanted. Most should run in process, and several groups (lookups, transcript, check_outcome) already do | `run-most-klarch-tests-in-process` | 3 |
| M | `issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit` | Our instructions have a claim check, read at the start | That rule was in the instructions up to 0.12. "The handbook does not ask the writer for it." Open is whether a cue at the commit would help | `no-cue-to-check-the-claims-of-a-commit-message` | 4 |
| M | `issue@git@paths-are-decoded-outside-the-listings` | The listings are free of the fault | One of its three cases is "The listings outside Unix". The effect is that a name that is not UTF-8, or holds a backslash on Windows, loses its answer | `non-utf-8-and-backslash-names-lose-their-answer` | 5 |
| M | `issue@testing@a-test-can-run-a-file-that-is-still-held-open` | The cause is known | A test of worktree-pool failed once, which one is unknown. The open file is one of two suspected causes. The mechanism itself is established, for another test. The title also gives the suspicion | `a-worktree-pool-test-failed-once-at-random` | 2 |
| M | `issue@cli@discover-and-read-project-knowledge` | A wish for a way to discover and read knowledge | Whether the commands that read the record can be fewer, namely whether `id` is still needed and `show` overlaps with `list` | `too-many-commands-read-the-record` | 1 |
| M | `issue@knowledge@custom-subject-registers` | Projects should be able to declare subject registers, which they can | Retire registers with `shape = "heading"` for explanations | `retire-heading-registers-for-explanations` | 1 |
| M | `issue@methodology@passages-that-say-the-same-thing-twice` | The methods still repeat themselves | The true repetitions were removed and all eight proposed moves are settled. What is left is two gaps in Record and two in Design. **The title misleads in the same way** | `what-record-and-design-do-not-say` | 2 |
| M | `issue@methodology@testing-infrastructure-guidance` | Guidance on a project's own test infrastructure | Guidance on testing systems of interacting services, such as concurrency, load and expectations across services | `how-to-test-interacting-services` | 0 |
| M | `issue@knowledge@the-documents-do-not-render-as-a-site` | We want to render the documents as a site | The owner replaced that idea on 17 December 2026 with a read-only viewer over the model, and documentation for users | `no-viewer-to-explore-or-publish-the-record` | 2 |
| M | `issue@transcript@an-owner-line-may-not-be-the-owner-s-final-words` | The owner may change their mind later | Two fields of unknown meaning may say that the owner did not type the message | `an-owner-line-may-not-be-typed-by-the-owner` | 1 |
| M | `issue@check@a-generated-index-at-a-rebase-stop-cannot-always-be-regenerated` | Generated indexes exist | "We no longer generate those indexes." The assembled changelog and the lists of principles and assumptions can still conflict | `generated-files-cannot-always-be-rebuilt-at-a-rebase-stop` | 0 |
| M | `issue@model@tree-rs-holds-the-plans-layout-beside-the-declared-paths` | tree.rs knows the layout of plans | It is the layout of docs/work/, the working documents. "Plans" is the earlier name | `tree-rs-mixes-work-layout-and-declared-paths` | 0 |
| M | `issue@methodology@instruction-economy-across-the-installed-suite` | An installed suite (of skills) exists | What reading AGENTS.md, the handbook and the briefs costs, and whether less would do. No other text in the tree uses "installed suite" | `what-reading-the-instructions-costs` | 0 |
| L | `issue@mutate@two-limits-found-while-reading-the-last-repairs` | Two limits, of something | A verdict can miss a late failure, and `--patch` refuses to remove a line that starts with `-- ` | `mutate-misses-late-failures-and-refuses-double-dash-patches` | 1 |
| L | `issue@query@premise-limit-summary` | No guess | The summary of a premise's limits can print one title three times and not say which part each qualifies | `a-premise-summary-repeats-titles-without-their-place` | 1 |
| L | `issue@query@warning-outline-for-review` | A list of warnings, for some review | A reviewer who sees only the changed revision can miss a warning that the change removed | `a-review-can-miss-a-removed-warning` | 3 |
| L | `issue@check@handbook-edit-before-regeneration` | A step to do before regenerating | `generate` and `check --fix` can delete a direct edit or an untracked file in the handbook | `regeneration-can-delete-handbook-edits` | 3 |
| L | `issue@check@citation-regime-over-any-pinned-text` | No guess. "Regime" and "pinned text" need the Thaum background | Offer Thaum's check of verbatim quotes against a pinned copy of an external text to every project | `verify-quotes-against-a-pinned-external-text` | 2 |
| L | `issue@methodology@audit-axes-beyond-the-design-record` | No guess. "Axes" is a term of the earlier review method | How to look at a project as a whole for where it misses its goals or contradicts itself, and what earlier audits taught | `how-to-find-where-a-project-misses-its-goals` | 1 |
| L | `issue@model@declarations-can-lose-shared-qualifications` | No guess at which declarations | A principle or an assumption read alone, or in the collection, omits a limit that stands in the introduction | `a-principle-read-alone-can-miss-its-shared-limits` | 0 |
| L | `issue@knowledge@handbook-principle-fragments` | Principles cut into fragments | A project cannot put its own principle into a handbook page without keeping a paraphrase | `include-a-project-principle-in-a-handbook-page` | 0 |
| L | `issue@git@the-worktree-prefix-is-decoded` | An internal step, with no sign that it is a fault | Several commands exit 2 if the project lies in a directory whose name is not UTF-8 | `a-non-utf-8-directory-breaks-some-commands` | 2 |
| L | `issue@check@a-plain-hash-item-name-is-read-by-nothing` | No guess. "Item" is from the plan items of earlier versions | A `#slug` for a heading of a working document is not checked | `a-hash-slug-for-a-work-heading-is-unchecked` | 3 |
| L | `issue@methodology@verification-and-use-of-documented-tools` | Something about tools and verification | Agents may study a tool's implementation where its documentation would do. How much checking pays? | `how-much-to-verify-a-documented-tool` | 2 |
| L | `issue@mutate@a-list-of-mutations-runs-as-a-loop-of-the-session` | Someone runs mutations in a loop, no sign of what is wanted | A project cannot store its mutations and run them all | `no-stored-list-of-mutations-to-run` | 2 |
| L | `issue@methodology@designing-pure-operations-around-typed-values` | A design technique is to be taught, which it already is | Where the separation of logic from effects pays in real code. It also holds the idea of a builder of test projects | `where-separating-logic-from-effects-pays` | 0 |

Two notes for the renames.

- **`a-typed-command-prints-…`:** I avoided naming history and project creation in the identifier. `mutate` has a print module of its own (crates/mutate/src/print.rs), and the entry says nothing of it, so its list may be incomplete. I did not examine that further.
- **`passages-that-say-the-same-thing-twice`:** its first section says how the page sees itself, and `issue@methodology@how-many-examples-do-the-methods-need` cites it for how examples are judged. So the text needs a small edit with the rename. I did not check whether the four gaps still exist. If they do not, the issue can close.

## Doubtful, left alone

- `issue@mutate@a-mutation-of-a-manifest-leaves-the-lock-file-rewritten`: true, but one of three cases, and "manifest" can be taken for knowledge-architect.toml. `unexplained-effects-of-mutating-a-build-file` is free (3 citations). The closest case to the table.
- `issue@methodology@improving-performance-has-no-activity`: could be read as "nobody works on performance". "Activity" is still our word for what a method supports, so the component helps. `no-method-for-improving-performance` is free (3 citations).
- `issue@check@a-linked-manifest-splits-the-readers`: "readers" means our commands. Obscure, not false. The entry now also holds the larger proposal to refuse every symbolic link. `commands-disagree-on-a-symlinked-manifest` is free (2 citations).
- `issue@knowledge-architect@distribution-without-rust-extensions`: the main question is an installed klarch in place of an embedded one. Most of its 6 citations concern retiring extensions, which the name does say.
- `issue@mutate@the-hand-mutation-fails-in-several-ways-on-windows`: "hand mutation" is an older name of the tool, still used in two test attributes. The component tells it.
- `issue@history@the-dropped-options-of-reword-wait-for-triage`: they are options of `tcfd` that we did not port, and two belong to other commands. Close enough.
- `issue@history@the-plan-names-no-other-ref-in-the-range`: "the plan" is the preview of a rewrite. The component tells it.
- `issue@mutate@a-mutation-of-several-files`, `issue@check@cross-project-references`, `issue@cli@init-rust-into-an-existing-cargo-workspace` and `issue@transcript@a-project-level-redaction-file-beside-the-user-level-one`: each names something that does not exist as if it did. The word "issue" in the citation corrects that.
- `issue@methodology@preserving-work-evidence-in-history`: the question is which evidence helps later. The topic can be guessed.
- `issue@methodology@how-parallel-work-is-partitioned-among-agents`: sounds like an explanation, and the entry says that nothing is designed. The topic is right.
- `issue@methodology@does-the-design-exchange-work`: "design exchange" means the method Discuss. It can be guessed.
- `issue@methodology@a-target-project-collects-no-feedback-from-use`: "target project" is an older word for an adopting project. The statement holds.

## Limits

I judged names against what the entries say, and did not check the entries against the code. Exceptions are the grep for the printing modules, and for uses of "installed suite", "hand mutation" and generated indexes.
Nothing was changed in the checkout. The checker was built into the target/ directory of this scratch directory.
