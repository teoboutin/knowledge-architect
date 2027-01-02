# Do 86 identifiers tell the truth to someone who sees only them?

Read at 833bf52e3 in slot 1.

## Result

- 81 true and useful.
- 3 true but too empty or ambiguous to decide whether to open the entry.
- 2 misleading, each through one word. Their main claim is true.

No identifier claims the opposite of its entry. One pair of identifiers cannot be told apart, see "A near twin".

## The problem cases

| Citation | What I believed | What the entry says | Proposal |
| --- | --- | --- | --- |
| `design@history@a-merging-rewrite-writes-generated-files-again` (misleading) | A rewrite that merges commits together generates the files again (medium). | It holds for any rewrite that uses Git's merge, and the opening example swaps two commits. Someone who reorders commits would think that it does not concern them. | `moving-or-folding-commits-writes-generated-files-again` |
| `design@gates@gates-drop-repository-and-bootstrap-variables` (misleading) | Gates remove variables that come from the bootstrap of our tool (high). | The variable is `RUSTC_BOOTSTRAP`, which makes a stable compiler accept unstable features. The part on the repository was right. | `gates-drop-git-repository-variables-and-rustc-bootstrap` |
| `design@history@rewrites-that-change-no-file-at-head` (empty) | Something about such rewrites, perhaps that they need less checking (low). | They need no clean tree, cannot conflict and leave generated files alone. They are checked strictly, so my guess was wrong. The name gives the subject and no claim. | `a-rewrite-that-keeps-head-s-files-needs-no-clean-tree`, which also pairs with its neighbour `a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip` |
| `design@methodology@documentation-lints-follow-definitions` (ambiguous) | Lints follow the definitions of terms, or perhaps apply where an item is defined (low). | The second. Rust and Clippy report nothing about an undocumented item that a crate re-exports from another. | `documentation-lints-miss-re-exported-items` |
| `design@knowledge-architect@who-pays-for-repeated-work` (empty) | Who bears the cost of repeated work should decide a design (low). | Count what each session, worker and owner has to repeat, and check where the work went when a change saves one of them effort. The name asks the question without a hint of the answer. | `count-the-work-every-session-repeats` |

A search of the slot found none of the five proposals in use. I did not try the renames with the checker.
The choice between "empty" and "useful" is a judgement. Several names in the list give only a subject, such as
`which-choices-the-owner-takes-part-in`. I counted those as useful, because they were enough to decide whether to open the entry.

## A near twin

`design@check@rejected-alternatives-stay-beside-the-choice` is in the list, and
`design@methodology@rejected-alternatives-stand-beside-the-choice` also exists. They differ in one word besides the component.
Each name is true. The first tells where the entries of the retired register of rejected designs went, the second how to
explain an alternative with the choice. A reader cannot pick between them, and someone who cites from memory can hit the wrong one without a finding
if they also take the other component. For the first I propose `the-register-of-rejected-designs-was-retired`.

I compared all identifiers of subjects, principles and assumptions by shared words and by spelling.
Among 689, this is the only pair so close, apart from `failed-cargo-is-an-error` and `failed-git-is-an-error` beside `failed-git-or-cargo-is-an-error`, which I did not read. Pairs that mean the same in other words would not show.

## Conditions and limits

- `beliefs.md` was written before I opened any entry, list or history, then made read-only. Its checksum still matches `beliefs.sha256`.
- The reading was not fully blind. AGENTS.md, with the titles of the goals, the project map and some method text, was in my context, and so were the titles of five
  recent commits, which told me that entries had been renamed. This matters for goal 7 and helps with the project's vocabulary everywhere. A stranger would do worse.
- I saw the names as one list. Neighbours with related names can have helped.
- I read the body of every entry and judged the name against it. I did not check whether the entries themselves are true.
- After I had classified the entries, a search showed me two rows of the earlier naming tables in docs/work/rename-misleading-entries. They concern the near twin alone.
- I changed nothing in the slot. `entries/` holds the output of `show` for each citation.

## All 86

The belief itself stands in `beliefs.md` under the same number. An empty remark means that the entry says what I believed.

| | Citation | Certainty | Class | Remark |
| --- | --- | --- | --- | --- |
| 1 | `design@check@handbook-must-match-its-sources-and-the-running-tool` | high | useful |  |
| 2 | `design@check@regeneration-discards-hand-edits` | high | useful |  |
| 3 | `design@check@history-gets-generated-files-from-the-checker` | medium | useful |  |
| 4 | `design@check@relative-links-only-in-readmes-and-working-documents` | high | useful | An index.md may hold them too, and goal files may link to what lies below them. |
| 5 | `design@check@retired-and-malformed-reliances-are-reported` | high | useful |  |
| 6 | `principle@answers-show-their-limits` | high | useful |  |
| 7 | `goal@common-way-to-run-verification-gates` | high | useful | Not blind, I had seen the title. |
| 8 | `design@model@rust-names-count-only-where-declared` | medium | useful |  |
| 9 | `design@model@principles-and-assumptions-read-once-for-every-reader` | medium | useful | The first meaning, one parse shared by all. |
| 10 | `issue@model@a-principle-read-alone-can-miss-its-shared-limits` | high | useful |  |
| 11 | `habit@agents@leaves-an-issue-out-of-date` | high | useful |  |
| 12 | `design@model@assembled-changelog-written-only-if-nothing-is-lost` | high | useful |  |
| 13 | `design@model@model-explains-the-problems-it-detects` | high | useful |  |
| 14 | `design@model@a-relies-on-bullet-belongs-to-the-innermost-entry` | high | useful |  |
| 15 | `design@model@working-documents-live-in-docs-work` | high | useful |  |
| 16 | `design@model@file-registers-keep-no-committed-list` | medium | useful | `show` derives the list on request. |
| 17 | `design@methodology@owner-told-which-entries-changed-before-a-merge` | high | useful | The commit message holds the same for others. |
| 18 | `design@methodology@documentation-lints-follow-definitions` | low | empty | See below. |
| 19 | `design@methodology@unknown-transcript-data-is-reported-where-it-is-met` | high | useful |  |
| 20 | `grounding@methodology@thaum-gives-no-reason-for-its-module-line-limit` | high | useful |  |
| 21 | `design@mutate@patches-applied-without-git-conversions` | high | useful |  |
| 22 | `design@mutate@a-verdict-shows-its-evidence` | high | useful |  |
| 23 | `design@mutate@the-caller-writes-the-mutation` | high | useful |  |
| 24 | `design@gates@gates-drop-repository-and-bootstrap-variables` | high | misleading (one word) | See below. |
| 25 | `design@methodology@safeguards-lost-when-the-instructions-were-relaxed` | medium | useful |  |
| 26 | `design@methodology@subjects-follow-the-question-a-reader-brings` | high | useful |  |
| 27 | `grounding@methodology@misattributed-owner-words-and-conflicting-rules` | high | useful |  |
| 28 | `issue@methodology@no-cue-to-check-the-claims-of-a-commit-message` | high | useful |  |
| 29 | `design@model@retired-instruction-kinds-stay-reserved` | high | useful | The reserved words are `skill`, `agent`, `primer`, `instructions` at the start of a citation. |
| 30 | `design@model@a-working-document-owes-only-a-readme` | high | useful |  |
| 31 | `design@model@work-in-progress-can-be-listed-and-cited` | high | useful |  |
| 32 | `design@model@extensions-reach-the-model-as-data` | medium | useful | Confirmed, although I was unsure. |
| 33 | `design@model@manifest-search-stops-where-it-cannot-look` | high | useful | It goes on past what certainly holds no manifest. |
| 34 | `issue@testing@run-most-klarch-tests-in-process` | high | useful |  |
| 35 | `grounding@version-control@a-commit-message-can-change-when-read-or-written` | high | useful |  |
| 36 | `design@knowledge-architect@tools-protect-work-outside-disposable-places` | medium | useful | Confirmed. Generated files and released slots are the disposable places. |
| 37 | `design@knowledge-architect@tests-compare-the-finding-before-its-text` | high | useful |  |
| 38 | `design@knowledge-architect@dev-builds-optimise-only-dependencies` | high | useful |  |
| 39 | `grounding@knowledge-architect@crates-io-policy-on-reserving-a-name` | high | useful |  |
| 40 | `design@knowledge-architect@when-ci-runs-and-which-result-counts` | high | useful |  |
| 41 | `grounding@transcript@xdg-config-home-when-unset-or-relative` | high | useful |  |
| 42 | `issue@transcript@an-owner-line-may-not-be-typed-by-the-owner` | high | useful |  |
| 43 | `design@transcript@what-makes-a-redaction-miss` | medium | useful | Also what makes it replace too much. |
| 44 | `design@git@per-user-ignore-file-left-out` | high | useful |  |
| 45 | `issue@git@a-non-utf-8-directory-breaks-some-commands` | high | useful |  |
| 46 | `design@cli@adoption-keeps-what-the-project-wrote` | high | useful | `init` refuses a few paths instead. |
| 47 | `design@methodology@maintenance-program-runs-in-the-release-profile` | medium | useful | Confirmed, for every project with the generated aliases. |
| 48 | `issue@methodology@what-reading-the-instructions-costs` | high | useful |  |
| 49 | `design@methodology@which-choices-the-owner-takes-part-in` | high | useful |  |
| 50 | `design@methodology@where-to-divide-work-for-review-and-merging` | high | useful |  |
| 51 | `design@methodology@quality-of-a-method-is-judged-in-real-work` | high | useful |  |
| 52 | `grounding@methodology@repeated-instructions-drifted-and-lost-conditions` | high | useful |  |
| 53 | `design@methodology@a-report-does-not-prove-the-worker-stopped` | high | useful |  |
| 54 | `grounding@methodology@goals-stay-precise-without-naming-a-solution` | medium | useful | The survey is of published literature. |
| 55 | `grounding@methodology@edits-made-without-reading-the-governing-skill` | high | useful |  |
| 56 | `grounding@harnesses@role-definitions-arrived-whole-in-trials` | high | useful |  |
| 57 | `grounding@harnesses@reading-in-another-checkout-can-add-its-agents-file` | high | useful |  |
| 58 | `design@worktree-pool@each-session-has-its-own-worktree` | high | useful |  |
| 59 | `grounding@model@parentheses-in-a-commonmark-link-destination` | high | useful |  |
| 60 | `issue@model@tree-rs-mixes-work-layout-and-declared-paths` | high | useful |  |
| 61 | `design@model@register-in-a-location-s-own-directory` | medium | useful | With `dir = "."`. |
| 62 | `design@model@files-found-first-maps-give-the-order` | medium | useful |  |
| 63 | `design@model@broken-citation-says-which-part-failed` | high | useful |  |
| 64 | `design@check@harness-list-decides-which-agents-are-written` | high | useful |  |
| 65 | `grounding@check@which-releases-cargo-considers-compatible` | high | useful |  |
| 66 | `issue@check@a-hash-slug-for-a-work-heading-is-unchecked` | medium | useful | Confirmed. |
| 67 | `design@check@a-new-run-input-breaks-no-caller` | medium | useful | Confirmed. |
| 68 | `design@query@changelog-entries-read-by-their-own-crate-s-categories` | high | useful |  |
| 69 | `design@query@opening-a-register-lists-its-entries` | high | useful |  |
| 70 | `issue@query@a-premise-summary-repeats-titles-without-their-place` | medium | useful | Confirmed. |
| 71 | `issue@methodology@how-to-find-where-a-project-misses-its-goals` | high | useful |  |
| 72 | `issue@methodology@where-separating-logic-from-effects-pays` | high | useful | Also holds an idea for a builder of test projects. |
| 73 | `grounding@cargo-reader@cargo-run-updates-the-lock-after-an-edited-pin` | high | useful |  |
| 74 | `design@check@rejected-alternatives-stay-beside-the-choice` | high | useful | True, but see the near twin below. |
| 75 | `design@check@keep-the-sign-of-a-tripwire-not-its-schedule` | low | useful | Exactly what I guessed with low certainty. The doubt came from "tripwire", a retired word. |
| 76 | `design@check@no-switch-turns-off-a-rule` | high | useful |  |
| 77 | `design@check@fix-refuses-to-spoil-a-partial-commit` | high | useful |  |
| 78 | `design@knowledge-architect@built-for-rust-projects-developed-by-agents` | high | useful |  |
| 79 | `design@knowledge-architect@ask-a-project-only-what-we-rely-on` | high | useful |  |
| 80 | `grounding@knowledge-architect@which-github-checks-satisfy-a-merge-requirement` | high | useful |  |
| 81 | `design@knowledge-architect@who-pays-for-repeated-work` | low | empty | See below. |
| 82 | `grounding@knowledge-architect@github-steps-get-pipefail-only-with-explicit-bash` | high | useful |  |
| 83 | `issue@knowledge@explore-the-record-and-publish-documentation` | high | useful |  |
| 84 | `design@knowledge@when-the-model-should-carry-a-distinction` | high | useful |  |
| 85 | `design@history@a-merging-rewrite-writes-generated-files-again` | medium | misleading (one word) | See below. |
| 86 | `design@history@rewrites-that-change-no-file-at-head` | low | empty | See below. |
