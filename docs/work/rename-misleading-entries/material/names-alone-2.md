# Do 85 identifiers tell the truth to someone who sees only them?

Checked at 833bf52e3 in worktrees/slots/2, every entry read from `cargo klarch show`. Beliefs were written first, in beliefs.md
(sha256 56544664575d..., unchanged since). Entry texts are in shown/.

| Class | Count |
| --- | ---: |
| True and useful | 82 |
| True but too empty | 1 |
| Misleading | 2 |

## Problem cases

### `design@model@only-working-documents-cite-their-headings` (misleading)

- **Believed** (medium): only headings of working documents can be cited, elsewhere one cites entries. Second guess: a working document may cite only its own headings.
- **Says:** a heading of a working document may be cited from any working document, another undertaking's included, and from nowhere else. A commit message or a design has to cite the whole document.
- **Why it fails:** "their" points to the document that cites. The second guess denies what the entry allows, and the first misses what it forbids.
- **Proposed:** `work-headings-are-cited-only-by-working-documents`

### `grounding@methodology@how-far-session-reports-could-be-trusted` (misleading by half)

- **Believed** (high): how reliable agents' session reports were when checked.
- **Says:** that in "Prior intake" (14 of 40 findings would have been recorded or applied wrongly). The other half, "Owner reports", holds what the owner told us about the earlier workflow, such as the cost of dividing work and weak adaptation to surprises.
- **Why it matters:** three of the five entries citing it use only the owner's half: `design@knowledge@precision-and-discretion`, `design@methodology@delegating-investigations` and `design@methodology@whether-to-hand-implementation-to-an-agent`. Someone looking for that evidence would pass over the name. "Could be trusted" also reads as a judgement on the owner's words, once the reader gets there.
- **Proposed:** `what-session-and-owner-reports-established`. Splitting the entry would be cleaner, since each half could then have an exact name. That is a change of content, for the caller to decide.

### `grounding@methodology@what-cargo-allows-across-crate-boundaries` (too empty)

- **Believed** (low): visibility, the orphan rule or cyclic dev-dependencies.
- **Says:** a published crate cannot depend on a crate given only by a path, cycles are allowed only through dev-dependencies, and such a cycle links two copies of a library. Then two projects as examples. Nothing on visibility or the orphan rule.
- **Why it fails:** "across crate boundaries" suggests items and types, where the entry is about dependencies. The only entry citing it uses the rule on cycles.
- **Proposed:** `cargo-limits-path-dependencies-and-cycles`

None of the three proposed names occurs in the tree (git grep). I did not run the checker with them.

## Weaker names that I would leave

Numbers refer to the table: 17, 41, 54, 64 and 82. Each was true and let me decide whether to open the entry. The table has the remarks.

## Limits

- AGENTS.md was in my context from the start, with the goal titles, the project map and the working rules. So 7 was not blind, and names about methods were easier for me than for a stranger. The Git status shown to me also named the branch and its recent commits.
- One reader, one classification. "High" sureness was right about the subject in every case except 51.
- The rest of a name's text, such as an exception it leaves out, was not counted as a fault, as asked.
- I skimmed the longest entries' later paragraphs for a conflict with the name, and did not judge the texts themselves.

## Every entry

"As believed" means the entry teaches what I had written.

| No. | Citation | Belief | Class | What the entry says against it |
| ---: | --- | --- | --- | --- |
| 1 | `design@check@a-message-may-cite-what-its-commit-removes-or-a-later-one-adds` | A commit message may cite an entry that the same commit removes or that a later commit of the branch adds; the check accepts it. high | useful | As believed. One limit: a later commit still citing the closed issue is reported. |
| 2 | `design@check@generate-staged-writes-only-the-index` | `generate --staged` writes the generated files into the Git index and leaves the working tree alone. high | useful | As believed. |
| 3 | `design@check@files-of-one-machine-stay-out-of-commits` | Files that belong to one machine (local.md, pools, scratch) are kept out of commits, by ignore rules or a check. medium | useful | As believed. It names local.md and the worktree pool, and requires the rule in the root .gitignore. |
| 4 | `design@check@an-old-commit-keeps-its-own-handbook` | When an old commit is checked or rebased, it is judged against the handbook it was generated with, not the current one. medium | useful | Close. An old commit is not compared with its own edition either; `commits` checks that the pages exist and their links work, and accepts the wording. |
| 5 | `principle@compatibility-and-converters-need-a-reason` | Do not keep compatibility layers or write converters unless there is a concrete reason. high | useful | As believed. |
| 6 | `principle@keep-local-only-what-the-handbook-should-not-teach` | A project keeps as its own local instruction only what the shared handbook should not teach; everything else goes upstream. high | useful | As believed. |
| 7 | `goal@methods-and-knowledge-strengthen-each-other` | Methods and project knowledge should strengthen each other. high | useful | As believed, but not blind: AGENTS.md was in my context. |
| 8 | `design@model@resolver-returns-target-or-cause` | The citation resolver returns either the target found or the cause of the failure, not just none/bool. high | useful | As believed. |
| 9 | `grounding@model@a-lone-carriage-return-ends-a-commonmark-line` | CommonMark counts a lone CR as a line ending. high | useful | As believed. |
| 10 | `habit@agents@raises-only-what-the-context-suggests` | Agents raise only points suggested by what is in their context; they do not think of absent concerns. medium | useful | As believed. |
| 11 | `design@xtask@release-checks-that-need-no-reader` | Which release checks can be automated since they need no person to read. medium | useful | As believed. `cargo x release-checks`. |
| 12 | `design@model@material-is-not-checked-and-defines-nothing` | Files classified as "material" (raw sources) are not checked and their contents define no citable entries. high | useful | As believed. |
| 13 | `design@model@only-working-documents-cite-their-headings` | Only in working documents can headings be cited; elsewhere it is entries. medium (could be: only working documents may cite their own headings) | misleading | See the problem cases. |
| 14 | `design@model@symbolic-links-and-submodules-are-not-read` | The model does not follow or read symlinks and submodules. high | useful | As believed. |
| 15 | `design@model@working-documents-cited-by-id-not-path` | Working documents are cited by an id, not by file path. high | useful | As believed. |
| 16 | `design@methodology@investigation-and-review-reports-kept-with-the-plan` | Reports of investigations and reviews are kept in the directory of the plan they served. high | useful | As believed. |
| 17 | `issue@methodology@what-record-and-design-do-not-say` | Gaps in the methods Record and Design: questions they leave unanswered. medium | useful | As believed, because I knew the methods by name. In lower case "record" and "design" can also be read as the project record and its designs. |
| 18 | `design@methodology@warnings-for-failures-nobody-would-notice` | Put warnings in the handbook only for failures nobody would notice themselves. medium | useful | As believed. It is about `tag:warning` in the record, where I had guessed the handbook. |
| 19 | `design@methodology@no-general-security-reviewer` | Why the handbook has no general security reviewer role. high | useful | As believed. |
| 20 | `grounding@methodology@rust-allows-some-breaking-changes-in-minor-releases` | Rust's semver rules permit some breaking changes in minor releases. high | useful | As believed. |
| 21 | `design@mutate@what-can-leave-a-mutant-or-a-command-behind` | The circumstances in which the mutate tool can leave a mutated source or a running process behind. high | useful | As believed. |
| 22 | `issue@mutate@no-stored-list-of-mutations-to-run` | Mutate has no stored list of mutations for a project to run again. high | useful | As believed. |
| 23 | `issue@mutate@mutate-misses-late-failures-and-refuses-double-dash-patches` | Mutate misses failures that come late, and refuses patches with lines beginning with a double dash. high | useful | As believed. |
| 24 | `design@methodology@investigate-again-when-the-work-changes` | Investigate anew when the work changes direction or brings a new choice. high | useful | As believed. |
| 25 | `design@methodology@when-a-repair-needs-another-review` | When repairing a review finding calls for a further review. high | useful | As believed. |
| 26 | `design@methodology@lack-of-use-does-not-justify-removal` | That nobody used something is not reason enough to remove it. high | useful | As believed. |
| 27 | `grounding@methodology@what-record-searches-by-many-agents-missed-and-cost` | What many agents searching the record missed, and what the searches cost. high | useful | As believed. |
| 28 | `design@methodology@whether-to-hand-implementation-to-an-agent` | How to decide whether implementation is handed to an agent or kept by the main session. high | useful | As believed. |
| 29 | `design@model@one-identifier-for-a-whole-undertaking` | One identifier covers a whole undertaking (plan, its reports, its files). medium | useful | As believed. |
| 30 | `design@model@no-mode-lets-old-records-pass` | There is no legacy/lenient mode in which old-format records pass. high | useful | As believed. |
| 31 | `design@model@broken-entries-stay-in-the-inventory` | Entries that are malformed still appear in the inventory. high | useful | As believed. |
| 32 | `design@model@principles-and-assumptions-are-named-project-wide` | Principles and assumptions are named without a component, unique across the project. high | useful | As believed. |
| 33 | `design@testing@where-a-new-test-goes` | Where to put a new test (unit, crate, testing crate). high | useful | As believed. |
| 34 | `issue@testing@a-worktree-pool-test-failed-once-at-random` | A test of the worktree pool failed once, not reproducibly, cause unknown. high | useful | As believed. |
| 35 | `grounding@version-control@writing-a-symbolic-ref-writes-its-target` | In Git, writing a symbolic ref writes through to the ref it points to. high | useful | As believed. |
| 36 | `design@knowledge-architect@an-invalid-invocation-is-refused-while-parsing` | Invalid command line invocations are refused at argument parsing rather than later. high | useful | As believed. |
| 37 | `issue@knowledge-architect@some-commands-print-instead-of-returning-a-result` | Some commands print directly instead of returning a result value. high | useful | As believed. |
| 38 | `design@knowledge-architect@every-crate-takes-the-workspace-lints` | Every crate inherits the workspace's lints. high | useful | As believed. |
| 39 | `grounding@knowledge-architect@what-temporary-directory-crates-remove` | What crates such as tempfile remove and when, or fail to remove. high | useful | As believed. It is a comparison of five crates. |
| 40 | `design@transcript@redact-option-guarantees-nothing` | The transcript tool's redact option gives no guarantee that secrets are gone. high | useful | As believed. |
| 41 | `design@transcript@what-the-transcript-reader-is-for` | The purpose of the transcript reader. high about the subject, low about the content | useful | Right subject, and I could not tell the content. Enough to decide whether to open it. |
| 42 | `design@transcript@each-printed-line-is-labelled-by-author` | Each line printed by the transcript reader carries a label of who wrote it. high | useful | As believed. |
| 43 | `design@transcript@finding-a-session-and-what-an-answer-misses` | How a session is found, and what the answer may leave out. medium | useful | As believed. |
| 44 | `issue@git@non-utf-8-and-backslash-names-get-a-wrong-answer` | Git names that are non-UTF-8 or have backslashes get a wrong answer from our tools. high | useful | As believed. |
| 45 | `issue@cli@can-fewer-commands-read-the-record` | Question whether the commands that read the record (show, search, list...) could be fewer. high | useful | As believed. |
| 46 | `design@methodology@rejected-alternatives-stand-beside-the-choice` | Rejected alternatives are recorded next to the choice, not in a separate place. high | useful | As believed. |
| 47 | `issue@methodology@how-to-test-interacting-services` | Open question: how to test services that interact; the handbook lacks advice. high | useful | As believed. |
| 48 | `design@methodology@how-much-authority-an-instruction-has` | Instructions have graded authority: binding, plain, guidance. high | useful | As believed. |
| 49 | `design@methodology@an-audit-can-find-problems-its-repairs-made` | An audit can find problems that the repairs of earlier audits introduced. high | useful | As believed. |
| 50 | `design@methodology@behaviour-discussed-first-and-then-the-code` | Discuss behaviour with the owner first and then the code structure. high | useful | As believed. |
| 51 | `grounding@methodology@how-far-session-reports-could-be-trusted` | How reliable agents' session reports (retrospectives) were when checked. high | misleading | See the problem cases. |
| 52 | `grounding@methodology@trial-of-telling-agents-to-challenge-the-owner` | Results of a trial in which agents were told to challenge the owner. high | useful | As believed. |
| 53 | `grounding@methodology@agent-reports-can-get-lost-on-the-way` | Agents' reports may fail to reach the caller. high | useful | As believed. |
| 54 | `issue@methodology@how-much-to-verify-a-documented-tool` | Open question: how much to verify a tool whose documentation already describes it. low (or a tool we document?) | useful | As believed, with low sureness: "a documented tool" could also be a tool that we document. |
| 55 | `grounding@harnesses@questions-before-launching-agents-by-program` | Questions to settle before launching harness agents programmatically. medium | useful | As believed. |
| 56 | `grounding@harnesses@a-branch-filter-can-miss-a-worktree-session` | Filtering sessions by branch can miss a session that worked in a worktree. high | useful | As believed. |
| 57 | `grounding@harnesses@a-claude-workflow-hides-its-agents-replies` | Claude Code workflows do not show replies of their agents to the caller. high | useful | As believed. |
| 58 | `design@worktree-pool@prune-removes-old-slots-and-reports` | `prune` removes old pool slots and also old reports. high | useful | As believed. |
| 59 | `design@model@readme-establishes-a-working-document` | The presence of a README makes a directory a working document. high | useful | As believed. |
| 60 | `design@model@parsers-find-the-prose-in-source-files` | Parsers of languages are used to find the prose (comments) in source files. high | useful | As believed. It also covers strings in code. |
| 61 | `design@model@a-citation-is-known-by-its-first-word` | A citation is recognised by its first word, the kind before the @. high | useful | As believed. |
| 62 | `design@model@model-keeps-what-it-could-not-read` | The model keeps and exposes what it could not read, rather than dropping it. high | useful | As believed. |
| 63 | `design@check@a-citation-without-backticks-is-reported` | A citation written without backticks is reported by the check. high | useful | As believed. |
| 64 | `design@check@a-leftover-assembled-changelog-is-reported` | An assembled changelog left over is reported. medium (assembled when?) | useful | As believed. "Assembled" is understood only by someone who knows that changelogs are assembled from several crates. |
| 65 | `issue@check@regeneration-can-delete-handbook-edits` | Regenerating the handbook can delete edits somebody made in it. high | useful | As believed. |
| 66 | `issue@check@verify-quotes-against-a-pinned-external-text` | Wish: check quotes against a pinned version of an external text. high | useful | As believed. |
| 67 | `design@check@a-hook-behind-a-verdict-has-no-default` | A hook (trait method) that a verdict depends on has no default implementation, so implementers must decide. medium | useful | As believed. |
| 68 | `design@query@query-builds-without-the-checker` | The query crate builds without depending on the checker. high | useful | As believed. |
| 69 | `issue@query@a-review-can-miss-a-removed-warning` | A review can fail to notice that a warning was removed from instructions/docs. medium | useful | As believed. |
| 70 | `grounding@methodology@what-cargo-allows-across-crate-boundaries` | What Cargo/Rust allows across crate boundaries (visibility, orphan rule, cyclic dev-dependencies). low | too empty | See the problem cases. |
| 71 | `grounding@methodology@requirements-overlooked-in-long-search-reports` | Requirements were overlooked when buried in long search reports. high | useful | As believed. |
| 72 | `grounding@cargo-reader@cargo-metadata-when-locked-or-offline` | How `cargo metadata` behaves with --locked or --offline. high | useful | As believed. |
| 73 | `design@check@a-single-check-cannot-be-run-alone` | The check command cannot run a single check alone, by choice. high | useful | As believed. |
| 74 | `issue@check@what-is-a-submodule-to-its-project` | Open question: what a submodule is to the project that contains it, for the checker. high | useful | As believed. |
| 75 | `issue@check@generated-files-cannot-always-be-rebuilt-at-a-rebase-stop` | At a stop in a rebase, generated files sometimes cannot be rebuilt. high | useful | As believed. |
| 76 | `design@check@an-id-used-as-a-plain-word-is-reported` | An entry's id used as a plain word in prose is reported. high | useful | As believed. |
| 77 | `design@check@self-and-fixture-pins-are-confirmed-by-the-build` | Pins to our own repository or in fixtures are confirmed by the build, not by looking upstream. medium | useful | As believed. The build location confirms the words "self" and "fixture". |
| 78 | `design@knowledge-architect@few-public-types-are-non-exhaustive` | Few public types are marked #[non_exhaustive], and why. high | useful | As believed. |
| 79 | `design@knowledge-architect@only-claude-code-and-codex-are-supported` | Only Claude Code and Codex are supported harnesses. high | useful | As believed. |
| 80 | `grounding@knowledge-architect@which-ci-runs-can-restore-a-build-cache` | Which CI runs can restore a build cache (branch scoping). high | useful | As believed. |
| 81 | `grounding@knowledge-architect@cargo-test-passes-when-no-test-matches` | `cargo test` with a filter that matches nothing passes. high | useful | As believed. |
| 82 | `design@knowledge@declare-a-meaning-so-tools-can-select-it` | When something has a meaning tools need, declare it explicitly so tools can select by it. medium, rather abstract | useful | As believed, and abstract. The entry is about tags on headings, such as `tag:warning`. |
| 83 | `issue@knowledge@retire-heading-registers-for-explanations` | Plan to retire registers made of headings where the content is explanation. medium | useful | As believed. |
| 84 | `issue@knowledge@include-a-project-principle-in-a-handbook-page` | Wish: include a principle of the project in a handbook page. high | useful | As believed. |
| 85 | `design@history@reword-takes-a-file-a-filter-or-a-replacement` | The `reword` command takes its message from a file, a filter or a replacement. high | useful | As believed. |
