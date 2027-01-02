# Identifiers that would mislead: check, gates, cli, xtask

Checkout: pool slot 1 at 47d2e4922, read only. I read all 105 design subjects whole (check 79, gates 10, cli 11, xtask 5), after writing down
what I expected from each identifier alone (`expect.txt` beside this report). The titles of the check entries were on screen for part of them by then, so
those guesses were not fully blind.

- **13 mislead**
- **11 tell too little**
- **81 left alone**, of which 13 are listed as doubtful below

Every proposed identifier was reported free by `klarch id`, run with the release binary already present in the slot. Citations are counted with
`git grep -oF '<citation>' | wc -l`. The definition is not in the count, since it is written `subject:`. The two least certain rows of each group stand last in it.

## Entries that need attention

### The name misleads

| Entry | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | --- |
| `design@check@no-check-selected` | What happens when no check was selected, a state of a run. | A single check cannot be run alone. The option `--only` was removed. | `a-single-check-cannot-be-run-alone` | 1 |
| `design@check@index-takes-no-dry-run` | There is a command `index`, and this is about a missing option. `klarch index` is gone (`unrecognized subcommand`), replaced by `generate`. | Regeneration can destroy a direct edit or a stray file, so the check warns first. The missing preview is one section of six. | `regeneration-discards-hand-edits` | 9 |
| `design@check@index-staged-write` | `index --staged`, a retired command, or something that is staged by Git's index. | `generate --staged` computes from Git's index and writes only there. | `generate-staged-writes-only-the-index` | 9 |
| `design@check@check-publishes-the-generated-files-of-a-commit` | `klarch check` writes or publishes generated files for a commit. It writes none. | The history commands ask a function of the component Check what each replayed commit should contain. | `history-gets-generated-files-from-the-checker` | 9 |
| `design@check@message-references-resolve-in-either-tree` | Two trees count, the commit's and its parent's. A message citing a design that arrives later on the branch would fail. | Three trees count. The newest commit's was added, so that code can come before its design. | `messages-resolve-in-own-parent-or-newest-tree` | 10 |
| `design@check@labelled-lists-checked` | Labelled lists are a current form whose content is checked. | The bold-label lists ("Relies on") are retired and get reported, and so do malformed reliance bullets. | `retired-and-malformed-reliances-are-reported` | 2 |
| `design@check@tripwire-horizon-unchecked` | Entries have tripwires with a horizon, which nothing checks. | Tripwires of 0.12 are gone. Keep the sign beside the choice, drop the schedule. | `watch-for-a-sign-without-a-schedule` | 0 |
| `design@check@rejected-register` | There is a register of rejected designs. | It was retired. The reasoning belongs beside the choice, and a shared comparison gets a subject. The title asks only why it once existed, so it hides the answer too. | `rejected-alternatives-stay-beside-the-choice` | 1 |
| `design@check@shared-entry` | A record entry that several components share, since "entry" means that everywhere else here. | AGENTS.md and the handbook must match the edition that the sources and the running tool produce. | `handbook-pages-match-the-running-edition` | 11 |
| `design@check@links-are-navigation-rows` | A relative link is always a row in a list, so one in the running text of a README is wrong. | Relative links are fine anywhere in a README, an index.md or a working document, and a finding in other documents. The entry never mentions navigation rows. | `relative-links-only-in-readmes-and-working-documents` | 5 |
| `design@check@local-file-ignored` | The checker ignores local files. | The check requires rules in .gitignore for local.md and worktrees/, and reports such a file if it was ever committed. | `machine-files-must-be-git-ignored` | 6 |
| `design@gates@gates-scrub-rustc-bootstrap` | That variable is the only one removed. | Six Git variables are removed too, and most of the entry is about them. At least three of the six citations come for those. | `gates-drop-git-and-bootstrap-variables` | 6 |
| `design@check@only-check-compares-installed-files` | It concerns files that klarch installs, as 0.12 did with skills, or installed programs. | `commits` does not compare a commit's handbook with today's edition. Those pages are generated now. The word "only" is still true. | `an-old-commit-keeps-its-own-handbook` | 3 |

### The name tells too little

| Entry | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | --- |
| `design@check@the-regime-has-no-opt-out` | Nothing. "Regime" is explained nowhere in the entry. Elsewhere I found it in one sentence of Check's README and in an issue about quotations. | A project can exclude a file, and cannot turn off a rule. | `no-switch-turns-off-a-rule` | 11 |
| `design@check@checked-sentinel-values` | Some special value is checked somewhere. | `"self"` and `"fixture"` may replace the version pin if the location of the build confirms them. | `self-and-fixture-pins-are-confirmed-by-the-build` | 6 |
| `design@check@reference-shape-outside-span` | Hard to guess without knowing "shape" and "span". | A complete citation written without backticks is reported. | `a-citation-without-backticks-is-reported` | 5 |
| `design@check@plain-word-lint` | A lint for plain language. | The identifier of an entry used as an ordinary word is reported. | `an-id-used-as-a-plain-word-is-reported` | 10 |
| `design@check@generated-header-at-an-unassembled-path` | A header in some odd place. Nothing says changelog. | An assembled changelog that is no longer generated is reported for deletion. | `a-leftover-assembled-changelog-is-reported` | 4 |
| `design@check@inputs-are-gathered` | Inputs of something are collected. | Callers and tests obtain the inputs of a run from a tree, so that a new field breaks nobody. | `run-inputs-are-never-built-by-hand` | 1 |
| `design@check@agents-table` | Some table about agents. | The harness list in the manifest decides which agent definitions are written. AGENTS.md is required in every case. | `harness-list-decides-which-agents-are-written` | 5 |
| `design@check@fix-refusal-mixed-state` | `--fix` refuses whenever staged and unstaged changes mix. | It refuses only if a file it would write differs from what the staged tree needs. The entry argues against the broader refusal, and never uses "mixed state". | `fix-refuses-to-spoil-a-partial-commit` | 8 |
| `design@xtask@release-comparisons` | A release is compared with the previous one. | The release checks that need no judgement: citations in the program, package contents, state of crates.io. | `release-checks-that-need-no-reader` | 2 |
| `design@cli@setup-ownership` | Who is responsible for setup. | What `init` and `setup` keep, move or refuse among files that the project already has. | `adoption-keeps-what-the-project-wrote` | 11 |
| `design@check@trait-defaults` | Something about default methods, without which trait or what rule. | A hook of an extension whose answer feeds a verdict gets no default. | `a-hook-behind-a-verdict-has-no-default` | 1 |

The 24 renames would touch 136 citations.

## Doubtful, and left alone

- `design@check@unanchored-path-first-segment-here`: cryptic, but "unanchored path" tells the subject. The next candidate if you want more, 5 citations.
- `design@check@staged-tree-source`: sounds like an internal type, yet one guesses `check --staged`.
- `design@check@design-layout-migration`: names a topic only. Nothing cites it, and the title is clear.
- `design@xtask@gates-list-primary-home`: "primary home" hints at a second home, which the entry denies. It still leads to the right place.
- `design@gates@doc-gate-denial`: terse. One guesses that the doc gate denies warnings, which is right.
- `design@check@findings-ordered-where-collected`: says where the order is made and not that findings of one family stay together. True all the same.
- `design@check@fix-scope`: general, but means what one expects, the repairs that `--fix` may make.
- `design@check@category-order-in-preamble`: the whole opening of a changelog is compared, not only the order. Incomplete, not false.
- `design@check@a-frozen-file-is-guarded-by-the-review`: "frozen" comes from a retired directory, but `design@model@a-harvested-slice-is-frozen` uses it today. Judge the two together.
- `design@check@a-foreign-build-is-refused`: since December 2026 commands that only read still run. That is an exception, and the refusal remains the lesson.
- `design@check@installed-binary-version-check`: the binary is usually built by Cargo and not installed. The subject is still clear.
- `design@check@library-versions-compared`: does not say which libraries, or that Cargo.lock is compared with the pin. Near enough.
- `design@check@backticked-bare-id`: guessable alone. Its two sibling lints are in the table, so you may prefer one wording for the three.

## Titles

Most titles are questions that fit their entries. I found one worth changing, of `design@check@rejected-register`, as said in its row.

## Limits

I did not read all places that cite these entries, only a sample for nine of them, so I cannot say which passages would need more than the new name.
One reader made these judgements. The line between "too little" and "merely not perfect" is the least certain part, above all for the last two rows of each group.
