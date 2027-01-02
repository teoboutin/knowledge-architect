# Proposed renames of existing entries

Seven investigators read all 813 entries on 2 January 2027, each alone, and compared the identifier with the text. Nothing is renamed. The full reports, with what each name makes a reader believe and the doubtful cases left alone, are in names-a.md to names-g.md beside this file.

- 96 mislead, with 386 citations to read again.
- 80 tell too little, with 348 citations.
- 3 goals, which are yours to decide, with 8 citations.

## Mislead

| Entry today | Proposed identifier | Citations | What the entry says |
| --- | --- | ---: | --- |
| design@methodology@review-axes | each-review-question-gets-its-own-reader | 21 | That list grew by one after each failure and was dropped. Each question that the work raises gets its own reviewer. |
| design@methodology@instruction-admission | what-to-teach-agents-and-with-what-force | 16 | It rejects an answer per clause, and has to explain its own name: "Admission here means deciding what to offer, where and with what force." It is cited for what an agent would not think of, and for orders against advice. |
| design@check@shared-entry | handbook-pages-match-the-running-edition | 11 | AGENTS.md and the handbook must match the edition that the sources and the running tool produce. |
| design@model@assembled-file-not-overwritten | no-assembled-changelog-with-missing-entries | 10 | `generate` replaces it each time. Writing is refused when an entry would be left out, and when a file written by hand stands there. "Assembled file" does not say changelog either |
| design@check@message-references-resolve-in-either-tree | messages-resolve-in-own-parent-or-newest-tree | 10 | Three trees count. The newest commit's was added, so that code can come before its design. |
| design@methodology@record-searched-before-the-work | investigate-again-when-the-work-changes | 10 | Nearly the reverse. Even a perfect first search misses the choices that come up later, so investigate again when the work changes. |
| design@methodology@observed-habits | safeguards-lost-when-the-instructions-were-relaxed | 10 | What 0.13 lost by relaxing 0.12, which reviewer asks for it now, and why habits got a register. |
| design@git@per-user-ignore-file-pinned | per-user-ignore-file-left-out | 10 | It is left out of every call. "Pinned" describes the setting `core.excludesFile=/dev/null` in the code. |
| design@check@index-takes-no-dry-run | regeneration-discards-hand-edits | 9 | Regeneration can destroy a direct edit or a stray file, so the check warns first. The missing preview is one section of six. |
| design@check@index-staged-write | generate-staged-writes-only-the-index | 9 | `generate --staged` computes from Git's index and writes only there. |
| design@check@check-publishes-the-generated-files-of-a-commit | history-gets-generated-files-from-the-checker | 9 | The history commands ask a function of the component Check what each replayed commit should contain. |
| design@testing@binary-tests-in-testing | where-a-new-test-goes | 8 | Where any new test goes. A test over a mock mostly calls the library and starts no program, and a test of the program without a mock goes in `cli`. It also tells which mock to use and whether a test is worth having |
| design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote | tools-protect-work-outside-disposable-places | 8 | That absolute rule is the one it reports having narrowed in December ("a rule … under which nothing could ever be lost. It led to many guards"). Work is protected against ordinary mistakes, and disposable places are named: a person's file in a generated directory is deleted, a released slot is reset. |
| design@knowledge-architect@a-value-alone-is-checked-while-parsing | an-invalid-invocation-is-refused-while-parsing | 8 | The opposite for combinations. "Two options that contradict each other" are refused before anything runs, and the code after the parse relies on it. What is left for later is whether a branch exists or a citation resolves. |
| principle@migration-by-hand | compatibility-support-needs-a-reason | 8 | Wider: justify any compatibility reader, fallback or converter by the problem it solves. It is also cited for fallbacks in our mocks, where nobody migrated by hand. Handling ordinary repairs without a converter is one of three parts, and automation is allowed for a substantial gain. |
| design@model@a-harvested-slice-is-frozen | material-is-kept-as-observed | 7 | Files in material/ stay out of the walk and define nothing, so evidence can be kept as observed. The entry says that its name comes from the directory harvested/ of 0.12 and "has no special meaning today" |
| design@model@cause-words-in-the-resolver | explanation-kept-with-its-condition | 7 | Any condition that Model detects comes with the text of what is wrong and of its repair. "This reaches well beyond citations", to changelogs and Cargo.toml |
| design@knowledge-architect@cause-text-by-fragment-unless-absence | tests-compare-the-finding-before-its-text | 7 | First compare the finding, which is a value. A fragment comes second, for mistakes that are in the text alone, and the whole text where something must be missing. |
| issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data | some-commands-print-instead-of-returning-a-result | 7 | The commands of check, query, worktree-pool and transcript already return an outcome. History and project creation print. **The title says "Most commands print", which the section "What exists" contradicts** |
| design@model@plan-item-scope | only-working-documents-cite-their-headings | 6 | A heading of a working document can have a name, and only working documents may cite it |
| design@model@relies-on-list | relies-on-belongs-to-the-innermost-declaration | 6 | Such a list at the end of the entry was given up. Each bullet belongs to the innermost principle, assumption or subject around it |
| design@check@local-file-ignored | machine-files-must-be-git-ignored | 6 | The check requires rules in .gitignore for local.md and worktrees/, and reports such a file if it was ever committed. |
| design@gates@gates-scrub-rustc-bootstrap | gates-drop-git-and-bootstrap-variables | 6 | Six Git variables are removed too, and most of the entry is about them. At least three of the six citations come for those. |
| design@methodology@review-repair-appended-or-folded | when-a-repair-needs-another-review | 6 | Nothing about commits. One independent round is required, a reading of the repair is a choice, and how to tell whether earlier scrutiny still covers the result. |
| design@methodology@partition-by-argument | subjects-follow-the-question-a-reader-brings | 6 | The boundary follows what a reader needs together. Arguments examined separately may well share a subject. |
| principle@incomplete-verification | answers-show-their-limits | 6 | Show the caller what any answer covers and supports, also "with complete coverage". It is about lookups and reviews as much as verification. |
| design@model@links-are-no-documents | symbolic-links-and-submodules-are-not-read | 5 | A symbolic link or a submodule is reported and not read |
| design@check@links-are-navigation-rows | relative-links-only-in-readmes-and-working-documents | 5 | Relative links are fine anywhere in a README, an index.md or a working document, and a finding in other documents. The entry never mentions navigation rows. |
| design@methodology@removing-what-nobody-used | lack-of-use-does-not-justify-removal | 5 | No recorded use is far from enough to remove something. Find out what it was for and whether anyone knew of it. |
| design@knowledge@explicit-knowledge | tools-select-only-declared-meanings | 5 | Authors declare a meaning (an identifier, a tag, a reliance) so that a tool can select it, and an empty selection proves little. |
| design@history@generated-files-regenerated-through-a-hook | a-merging-rewrite-writes-generated-files-again | 5 | No Git hook is involved. `cli` passes in a function, `TreeFixer`, and `move-commits` and `squash-scattered` call it for each new commit. |
| issue@git@paths-are-decoded-outside-the-listings | non-utf-8-and-backslash-names-lose-their-answer | 5 | One of its three cases is "The listings outside Unix". The effect is that a name that is not UTF-8, or holds a backslash on Windows, loses its answer |
| design@model@plans-dir-fixed | working-documents-live-in-docs-work | 4 | The fixed place is docs/work/. docs/plans/ is the old place, and is reported |
| design@model@plan-document-path-citation-refused | working-documents-cited-by-id-not-path | 4 | No file of a working document is cited by path from outside. Cite `work@<id>` |
| design@model@a-file-register-index-is-rows | registers-keep-no-committed-list | 4 | That generated table was removed. `show` derives the list when asked |
| design@model@harness-kinds | retired-instruction-kinds-stay-reserved | 4 | The words `skill`, `agent`, `primer` and `instructions` no longer name anything to cite, and stay reserved so that an old citation is reported |
| design@knowledge-architect@development-optimisation | dev-builds-optimise-only-dependencies | 4 | The compiler's optimisation level in development builds: dependencies at 1, our crates at 0. |
| design@transcript@show-redacts-private-data | redact-option-guarantees-nothing | 4 | Only `show --redact` redacts, and it "saves work and guarantees nothing". Names, tokens and IP addresses stay. |
| design@query@changelog-places-each-crate-by-its-own-preamble | changelog-entries-read-by-their-own-crate-s-categories | 4 | It decides how the entries of that crate are sorted into categories. The crates follow by name, and the entry argues against letting a changelog state their order. |
| grounding@methodology@workflow-consistency | misattributed-owner-words-and-conflicting-rules | 4 | Nine inconsistencies among copied rules, and owner citations that were only approvals or were altered. All four citers use it for the words of the owner, which neither name nor **title** ("Disagreements between instructions and what reports establish") mentions. |
| grounding@methodology@record-search-coverage | record-searches-by-teams-of-agents | 4 | How the graded searches by many agents, since retired, selected entries, what they missed and what they cost. `grounding@query@ways-to-search-a-record` is the one on today's command. |
| grounding@methodology@workflow-probes | early-counts-on-decisions-and-review-rounds | 4 | Mostly counts from before 0.13: disputes about splitting decisions, rounds of review, lengths of titles, beside two small probes. **The title** ("Following a format and tracking decisions") fits the first item only. |
| grounding@transcript@configuration-root | xdg-config-home-when-unset-or-relative | 4 | `XDG_CONFIG_HOME` counts only if set and absolute. It places our `redact.toml`. |
| issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit | no-cue-to-check-the-claims-of-a-commit-message | 4 | That rule was in the instructions up to 0.12. "The handbook does not ask the writer for it." Open is whether a cue at the commit would help |
| design@model@plan-document-kinds | one-identifier-for-a-whole-undertaking | 3 | The reverse. There is one kind of working document, and one identifier, `work@<id>`, covers all its files |
| design@model@plan-document-directory | a-working-document-owes-only-a-readme | 3 | A titled README.md is required, and the rest is free apart from files that are not documents, which go in material/ |
| design@model@record-migration-window | no-mode-lets-old-records-pass | 3 | There is none. The setting that gave one was removed before any release |
| design@mutate@git-converts-no-line-ending | patches-applied-without-git-conversions | 3 | We apply the patch in a repository of its own with every conversion off. Line endings are one of several |
| design@check@only-check-compares-installed-files | an-old-commit-keeps-its-own-handbook | 3 | `commits` does not compare a commit's handbook with today's edition. Those pages are generated now. The word "only" is still true. |
| design@methodology@session-carries-its-own-work | whether-to-hand-implementation-to-an-agent | 3 | The handbook gives no such advice about implementation, and whether to bring it back is open. It collects what we know for whoever decides. |
| design@methodology@search-record-kept-per-occasion | investigation-reports-kept-with-the-plan | 3 | Keep the substantive reports of investigators and reviewers with the plan, and retire them with it. No search record exists. |
| design@knowledge-architect@doc-lints-table | every-crate-takes-the-workspace-lints | 3 | Every crate takes the whole workspace table, which also forbids `unsafe` and `eprintln!`, and needs the `option_env!` line. Two of the three citations are about the whole table. |
| design@history@reword-takes-each-message-from-a-file | reword-takes-a-file-a-filter-or-a-replacement | 3 | A file, or `--replace` and `--filter`, which edit the present message and take their text from the command line. By the entry, 157 of 275 calls edited the old text with a script. |
| habit@agents@waits-for-a-prompt | raises-only-what-the-context-suggests | 3 | The agent does not raise an idea that nothing in its context suggests |
| habit@agents@leaves-an-issue-behind | leaves-an-issue-out-of-date | 3 | A change makes an open issue false, and nobody updates it |
| grounding@knowledge-architect@name-policy | what-justifies-reserving-a-crates-io-name | 3 | What the usage policy of crates.io says about holding a crate name. Do not shorten it to "forbids reserving names": versions-and-releases.md tells that we once read it too strictly and the owner corrected it. |
| issue@testing@a-test-of-what-klarch-does-runs-the-built-binary | run-most-klarch-tests-in-process | 3 | The reverse is wanted. Most should run in process, and several groups (lookups, transcript, check_outcome) already do |
| design@model@plan-register | work-in-progress-can-be-listed-and-cited | 2 | A working document, whether it holds a survey, an assessment or a plan, is an entry that can be listed and cited, so others discover the work |
| design@model@index-rows-from-walked-entries | broken-entries-stay-in-the-inventory | 2 | There is no index any more. The inventory keeps duplicate, unnamed and misplaced entries, so that they can be repaired |
| design@model@contribution-is-data | extensions-reach-the-model-as-data | 2 | What an extension declares (tables, paths, generated files) reaches Model as a plain value and not as a trait |
| design@check@labelled-lists-checked | retired-and-malformed-reliances-are-reported | 2 | The bold-label lists ("Relies on") are retired and get reported, and so do malformed reliance bullets. |
| design@methodology@summary-of-the-record | owner-told-which-entries-changed-before-a-merge | 2 | Before each merge the agent tells the owner which entries entered, left or changed their meaning. |
| design@query@query-depends-on-no-check | query-builds-without-the-checker | 2 | The crate Query does not depend on the crate Check. Lookups do refuse if the first three phases find anything. **The title misleads in the same way**, "Reading the record needs none of the checks". Perhaps "Query does not use the checker". |
| design@history@rewrites-that-keep-the-tip | rewrites-that-change-no-file-at-head | 2 | The branch moves to new commits. What stays is the content of the files at HEAD. Two neighbouring identifiers use "new tip" for the commit. |
| design@transcript@transcript-command-reads-any-project | what-the-transcript-reader-is-for | 2 | By default it searches those of the current project, and `--all-projects` the others. The entry says whom the reader serves, why it ships, that it works whatever harness is declared and without a manifest, and what it costs. |
| grounding@knowledge-architect@cleanup-guarantees | what-temporary-directory-crates-remove | 2 | Which of five crates for temporary directories remove what, and when. After a kill, some remove leftovers in a later run and `tempfile` does not. |
| grounding@cargo-reader@metadata-resolution | cargo-metadata-when-locked-or-offline | 2 | What `cargo metadata` writes, downloads or refuses under `--locked` and `--offline` |
| issue@testing@a-test-can-run-a-file-that-is-still-held-open | a-worktree-pool-test-failed-once-at-random | 2 | A test of worktree-pool failed once, which one is unknown. The open file is one of two suspected causes. The mechanism itself is established, for another test. The title also gives the suspicion |
| issue@methodology@passages-that-say-the-same-thing-twice | what-record-and-design-do-not-say | 2 | The true repetitions were removed and all eight proposed moves are settled. What is left is two gaps in Record and two in Design. **The title misleads in the same way** |
| issue@knowledge@the-documents-do-not-render-as-a-site | no-viewer-to-explore-or-publish-the-record | 2 | The owner replaced that idea on 17 December 2026 with a read-only viewer over the model, and documentation for users |
| design@model@design-principles | principles-and-assumptions-are-named-project-wide | 1 | How `principle@<id>` and `assumption@<id>` resolve. They are named for the whole project, so an argument can move to another component |
| design@model@the-manifest-walk-stops-at-what-it-cannot-read | manifest-search-stops-where-it-cannot-look | 1 | The search for the manifest in the directories above stops where it cannot look, and continues past what certainly holds no manifest |
| design@check@no-check-selected | a-single-check-cannot-be-run-alone | 1 | A single check cannot be run alone. The option `--only` was removed. |
| design@check@rejected-register | rejected-alternatives-stay-beside-the-choice | 1 | It was retired. The reasoning belongs beside the choice, and a shared comparison gets a subject. The title asks only why it once existed, so it hides the answer too. |
| design@methodology@documentation-lints-asked-where-the-review-relies | documentation-lints-follow-definitions | 1 | "None of our review roles assumes they are enabled." A lint reports where an item is defined, so a project enables it in the defining crate. |
| design@methodology@tripwire-admission-test | warnings-for-failures-nobody-would-notice | 1 | Which failures deserve a warning, where it stands and when it goes. |
| design@methodology@unrecognised-entries-reach-upstream | unknown-transcript-data-is-reported-where-it-is-met | 1 | It is about transcripts. The tool asks the agent to tell the *owner*, in two cases only, and sending anything outside stays the owner's decision. |
| design@methodology@no-security-axis | no-general-security-reviewer | 1 | No *general* security reviewer. A named threat does get an expert reader, and the correctness role examines unsafe code. The title, "Choose checks for the failures that matter", misleads too, since it never mentions security and sounds like `design@methodology@choosing-verification`. |
| design@query@inventory-before-validation | opening-a-register-lists-its-entries | 1 | The opposite. "No listing answers until the first three phases of the check pass." The rest is about what a listing shows. |
| grounding@methodology@review-scope | thaum-gives-no-reason-for-its-module-line-limit | 1 | thaum splits modules above 800 lines. No measurement or reason was recorded for the number, and one enum exceeds it whatever is moved. |
| grounding@methodology@compatibility-exceptions | rust-allows-some-breaking-changes-in-minor-releases | 1 | Two Rust RFCs list classes of breaking change that a minor release may make. The entry ends by saying that they never exempt a class of items. |
| grounding@model@bare-links | parentheses-in-a-commonmark-link-destination | 1 | Which characters, above all parentheses, a link target may hold without angle brackets |
| issue@check@a-submodule-is-a-project-of-its-own | what-is-a-submodule-to-its-project | 1 | It is undecided between two answers. Today nothing in a submodule is read |
| issue@cli@discover-and-read-project-knowledge | too-many-commands-read-the-record | 1 | Whether the commands that read the record can be fewer, namely whether `id` is still needed and `show` overlaps with `list` |
| issue@knowledge@custom-subject-registers | retire-heading-registers-for-explanations | 1 | Retire registers with `shape = "heading"` for explanations |
| issue@transcript@an-owner-line-may-not-be-the-owner-s-final-words | an-owner-line-may-not-be-typed-by-the-owner | 1 | Two fields of unknown meaning may say that the owner did not type the message |
| design@model@plan-model-first-class | readme-establishes-a-working-document | 0 | A directory in docs/work/ that holds a README.md is a working document, and one shared rule discovers them |
| design@check@tripwire-horizon-unchecked | watch-for-a-sign-without-a-schedule | 0 | Tripwires of 0.12 are gone. Keep the sign beside the choice, drop the schedule. |
| design@methodology@rejected-citation-direction | rejected-alternatives-stand-beside-the-choice | 0 | Explain an alternative that is likely to return beside the choice that beat it. |
| design@methodology@release-maintenance-build | maintenance-program-runs-in-the-release-profile | 0 | The maintenance program runs in Cargo's release *profile*, so that the gates do not overwrite the running binary. |
| design@worktree-pool@sessions-share-one-checkout | each-session-has-its-own-worktree | 0 | The opposite. Each session has a worktree of its own, and they share the clone. The title says so. |
| grounding@harnesses@lessons-of-our-launcher | questions-before-launching-agents-by-program | 0 | The launcher was removed in December 2026. The entry holds questions to settle before launching agents by program again. |
| issue@methodology@testing-infrastructure-guidance | how-to-test-interacting-services | 0 | Guidance on testing systems of interacting services, such as concurrency, load and expectations across services |
| issue@check@a-generated-index-at-a-rebase-stop-cannot-always-be-regenerated | generated-files-cannot-always-be-rebuilt-at-a-rebase-stop | 0 | "We no longer generate those indexes." The assembled changelog and the lists of principles and assumptions can still conflict |
| issue@model@tree-rs-holds-the-plans-layout-beside-the-declared-paths | tree-rs-mixes-work-layout-and-declared-paths | 0 | It is the layout of docs/work/, the working documents. "Plans" is the earlier name |
| issue@methodology@instruction-economy-across-the-installed-suite | what-reading-the-instructions-costs | 0 | What reading AGENTS.md, the handbook and the briefs costs, and whether less would do. No other text in the tree uses "installed suite" |

## Tell too little

| Entry today | Proposed identifier | Citations | What the entry says |
| --- | --- | ---: | --- |
| design@knowledge@agents-stretch-rigid-rules | instructions-bind-no-more-than-they-need | 19 | Also the home of the three levels (essential responsibility, plain instruction, guidance) and of when each is due. By my reading about ten of the citations are for the levels or for "the process matters in itself", and a reader cannot tell from the name that they are there. **The title "What do agents do with a rigid rule?" misleads in the same way.** Something like "How much authority should an instruction have?" would fit. Giving the levels a subject of their own is the alternative. I did not weigh it further. |
| design@knowledge-architect@output-nobody-reads | a-closed-output-pipe-never-panics | 18 | What a command does when the reader closed the pipe: no panic, exit 2, and `gates` and `mutate` go on. The least certain row, since most citing comments say it in words beside the name. |
| design@methodology@configured-workflow | how-much-authority-an-instruction-has | 17 | Which instructions apply when several meet, and the three levels of authority they have. The title, "Preserve the configured workflow across environments", names the first part only, and is no clearer. |
| design@model@grammars-not-prefixes | parsers-find-the-prose-in-source-files | 15 | The parser of the language tells prose from data in a source file, where an early checker looked at how a line begins. It also says which strings are read |
| design@methodology@structure-the-flow | what-makes-a-design-discussion-work | 15 | What makes a design discussion with the owner work: show that an idea was tested, open and close it visibly, build nothing meanwhile, small batches. |
| design@methodology@fork-choice-in-weak-form | which-choices-the-owner-takes-part-in | 12 | Which choices the owner takes part in, which the agent makes and reports, and what an approval covers. |
| design@check@the-regime-has-no-opt-out | no-switch-turns-off-a-rule | 11 | A project can exclude a file, and cannot turn off a rule. |
| design@cli@setup-ownership | adoption-keeps-what-the-project-wrote | 11 | What `init` and `setup` keep, move or refuse among files that the project already has. |
| design@check@plain-word-lint | an-id-used-as-a-plain-word-is-reported | 10 | The identifier of an entry used as an ordinary word is reported. |
| design@knowledge-architect@ci-trigger-shape | when-ci-runs-and-which-result-counts | 10 | That, and which result permits a merge and why one job must be called `check`. Most citations are for those two. |
| design@knowledge-architect@development-scope | built-for-rust-projects-developed-by-agents | 9 | For whom we build: Rust projects of the owner where agents do the work. Also which tools stand alone. |
| design@check@fix-refusal-mixed-state | fix-refuses-to-spoil-a-partial-commit | 8 | It refuses only if a file it would write differs from what the staged tree needs. The entry argues against the broader refusal, and never uses "mixed state". |
| design@knowledge-architect@ne-minimal | few-public-types-are-non-exhaustive | 8 | Four types are `#[non_exhaustive]`, and elsewhere a compile error is wanted. |
| design@model@home-at-the-carrier-path | register-in-a-location-s-own-directory | 7 | With `dir = "."` a register takes a location's own directory, and the location can carry nothing else |
| design@model@at-span-candidate-rule | a-citation-is-known-by-its-first-word | 7 | The word before the first at sign tells a citation from an email address or a package version |
| grounding@methodology@audit-findings | what-repeated-audits-and-goal-reviews-found | 7 | Counts from old audits and goal reviews: many late findings lay in text that earlier repairs had written, and few warnings were needed. The title "What repeated scrutiny exposed" adds little. Three of the seven citations want only the passage on warnings, which could be an entry of its own. |
| design@check@checked-sentinel-values | self-and-fixture-pins-are-confirmed-by-the-build | 6 | `"self"` and `"fixture"` may replace the version pin if the location of the build confirms them. |
| design@methodology@convergence-count-scope | an-audit-can-find-problems-its-repairs-made | 6 | In later passes of an audit most findings can come from its own repairs, so a total says little about progress. |
| design@methodology@execution-boundaries | where-to-divide-work-for-review-and-merging | 6 | How to divide work, and that a useful review, commit and merge need not fall together. The title, "Where should work divide?", does not say it either. |
| design@methodology@technical-understanding | behaviour-discussed-first-and-then-the-code | 6 | A discussion settles the behaviour first and then the code, and either part can reopen the other. |
| design@worktree-pool@slot-pruning | prune-removes-old-slots-and-reports | 6 | `prune` also deletes scratch directories, which can hold the only copy of a report. Who may do that is half of the entry. |
| design@model@establish-subject-structure | files-found-first-maps-give-the-order | 5 | Files are discovered by path, the maps are checked against them and give the reading order, and damage withholds the register |
| design@mutate@hard-kill-leaves-the-command | what-a-stopped-run-leaves | 5 | What each way of stopping a run leaves in the file and running, including Ctrl-C, after which the tool restores the file |
| design@check@reference-shape-outside-span | a-citation-without-backticks-is-reported | 5 | A complete citation written without backticks is reported. |
| design@check@agents-table | harness-list-decides-which-agents-are-written | 5 | The harness list in the manifest decides which agent definitions are written. AGENTS.md is required in every case. |
| design@methodology@evidence-scope | quality-of-a-method-is-judged-in-real-work | 5 | What a trial of an *instruction for agents* can show, and why we judge the quality of a method by real work and not by graded trials. .knowledge-architect/guide.md sends whoever tests agent behaviour here. |
| design@knowledge-architect@ask-by-reliance | ask-a-project-only-what-we-rely-on | 5 | We ask something of an adopting project only when a tool or a method relies on it. |
| design@transcript@transcript-labels-in-code | each-line-says-who-wrote-it | 5 | Each printed line has a label for who wrote it, and where that comes from. This is what someone who quotes the owner relies on. |
| grounding@methodology@intake-reliability | how-far-session-reports-could-be-trusted | 5 | 14 of 40 findings in retrospective reports would have been recorded or applied wrongly |
| design@model@what-the-model-represents | model-keeps-what-it-could-not-read | 4 | What could not be read, or was refused, is kept beside the rest, so that no gap passes for a fact |
| design@mutate@report-not-gate | a-verdict-shows-its-evidence | 4 | How far to trust a verdict. It carries its evidence on the same line, needs a baseline that passes, and is sometimes withheld |
| design@check@generated-header-at-an-unassembled-path | a-leftover-assembled-changelog-is-reported | 4 | An assembled changelog that is no longer generated is reported for deletion. |
| grounding@methodology@shared-wording | copied-instructions-drifted-and-lost-conditions | 4 | Copies of a rule lost a condition, contradicted each other or drifted from the design |
| grounding@version-control@commit-messages | a-commit-message-can-change-when-read-or-written | 4 | Git alters the bytes of a message when it prints or writes one |
| design@model@an-unresolved-reference-is-reported | broken-citation-says-which-part-failed | 3 | The finding names the first part that failed, since each needs another repair, and begins with reading the passage again |
| design@model@names-collected-where-declared | rust-names-count-only-where-declared | 3 | Names of Rust items, collected for extensions at the declaration and not at each use |
| design@knowledge-architect@supported-clients | only-claude-code-and-codex-are-supported | 3 | The supported harnesses. Everything else here says "harness" (`goal@supported-agent-harnesses`). |
| grounding@methodology@trial-of-the-challenge | trial-of-telling-agents-to-challenge-the-owner | 3 | Two texts asking an agent to challenge the owner were compared, and the trial could not tell them apart |
| grounding@harnesses@native-delivery-trial | role-definitions-arrived-whole-in-trials | 3 | In 33 launches on each harness the agents received their exact role definition and the project map |
| grounding@check@version-compatibility | which-releases-cargo-considers-compatible | 3 | Which version bumps Cargo treats as incompatible |
| issue@query@warning-outline-for-review | a-review-can-miss-a-removed-warning | 3 | A reviewer who sees only the changed revision can miss a warning that the change removed |
| issue@check@handbook-edit-before-regeneration | regeneration-can-delete-handbook-edits | 3 | `generate` and `check --fix` can delete a direct edit or an untracked file in the handbook |
| issue@check@a-plain-hash-item-name-is-read-by-nothing | a-hash-slug-for-a-work-heading-is-unchecked | 3 | A `#slug` for a heading of a working document is not checked |
| design@xtask@release-comparisons | release-checks-that-need-no-reader | 2 | The release checks that need no judgement: citations in the program, package contents, state of crates.io. |
| design@methodology@worker-lifetime-delivery | a-report-does-not-prove-the-worker-stopped | 2 | An answer, the end of the work and a free checkout are three separate facts. |
| design@knowledge@choosing-structure | which-distinctions-the-model-carries | 2 | Which distinctions the model should carry as fields, classes or relationships. |
| design@transcript@what-makes-a-replacement-miss | what-makes-a-redaction-miss | 2 | What the redaction lets through or replaces wrongly. The title has the same gap, "What can make a replacement miss?" |
| grounding@methodology@report-custody | agent-reports-can-get-lost-on-the-way | 2 | Reports were condensed, emptied, overwritten or lost. An agent reliably writes its file when the assignment names it. |
| grounding@methodology@stable-goals | goals-stay-precise-without-naming-a-solution | 2 | Other fields keep a goal precise and lasting by naming no solution |
| grounding@harnesses@claude-worktree-transcript | a-branch-filter-can-miss-a-worktree-session | 2 | The stored branch can be `HEAD`, so a filter by branch misses the session |
| grounding@harnesses@second-agents-file | reading-in-another-checkout-can-add-its-agents-file | 2 | Reading a file in a slot adds that slot's AGENTS.md, and its skills, to the agent's context |
| grounding@version-control@writing-refs | writing-a-symbolic-ref-changes-its-target | 2 | Writing or deleting a symbolic ref acts on its target unless `--no-deref` is given |
| grounding@knowledge-architect@required-checks | which-github-checks-satisfy-a-merge-requirement | 2 | Which results GitHub counts for a merge requirement. A skipped job counts, a run started by hand does not. |
| grounding@knowledge-architect@cache-reuse | which-ci-runs-can-restore-a-build-cache | 2 | Which runs of GitHub Actions can restore a build cache, what it holds and when it goes |
| issue@check@citation-regime-over-any-pinned-text | verify-quotes-against-a-pinned-external-text | 2 | Offer Thaum's check of verbatim quotes against a pinned copy of an external text to every project |
| issue@git@the-worktree-prefix-is-decoded | a-non-utf-8-directory-breaks-some-commands | 2 | Several commands exit 2 if the project lies in a directory whose name is not UTF-8 |
| issue@methodology@verification-and-use-of-documented-tools | how-much-to-verify-a-documented-tool | 2 | Agents may study a tool's implementation where its documentation would do. How much checking pays? |
| issue@mutate@a-list-of-mutations-runs-as-a-loop-of-the-session | no-stored-list-of-mutations-to-run | 2 | A project cannot store its mutations and run them all |
| design@model@resolver-outcome | resolver-returns-target-or-cause | 1 | It returns the target or a typed cause, and the caller decides whether that is an error |
| design@model@foundations-read-typed | declarations-read-once-for-every-reader | 1 | The declarations in subjects, and who relies on them, are read and collected once, and every reader uses that |
| design@mutate@mutation-command | the-caller-writes-the-mutation | 1 | Why a tool replaces the revert by hand, and why the caller writes the mutation |
| design@check@inputs-are-gathered | run-inputs-are-never-built-by-hand | 1 | Callers and tests obtain the inputs of a run from a tree, so that a new field breaks nobody. |
| design@check@trait-defaults | a-hook-behind-a-verdict-has-no-default | 1 | A hook of an extension whose answer feeds a verdict gets no default. |
| design@knowledge-architect@recurring-work | who-pays-for-repeated-work | 1 | The cost of what our product makes each session or owner repeat, and when repetition is worth it. |
| principle@additional-local-choice | keep-local-only-what-the-handbook-should-not-teach | 1 | Keep as a local principle only what the shared methods should not teach, or our own success hides a gap. |
| design@transcript@transcript-query-verbs | finding-a-session-and-what-an-answer-misses | 1 | Which files belong to a project, what an empty answer did not search, and how to find a session |
| grounding@methodology@nested-activities | edits-made-without-reading-the-governing-skill | 1 | Six Rust edits and the design entries of three sessions were written without loading the skill that governed them. The title says "How instructions reached contributors", and the entry is about cases where they did not. |
| grounding@methodology@workspace-examples | what-cargo-allows-across-crate-boundaries | 1 | Cargo's rules on path dependencies and cycles between crates, then two projects as examples |
| grounding@harnesses@claude-workflows | a-claude-workflow-keeps-its-agents-replies | 1 | The Workflow tool gives the session only what its script returns, never the replies of the agents |
| grounding@cargo-reader@pin-change | cargo-run-updates-the-lock-after-an-edited-pin | 1 | `cargo run` resolves an edited pin and writes `Cargo.lock` before the program starts, so a `--locked` call inside it passes |
| grounding@model@line-boundaries | a-lone-carriage-return-ends-a-commonmark-line | 1 | In CommonMark a carriage return alone ends a line, and a reader that splits at line feeds misses it |
| grounding@knowledge-architect@test-selection | cargo-test-passes-when-no-test-matches | 1 | `cargo test` exits 0 when no test has the given name. nextest does not. |
| issue@mutate@two-limits-found-while-reading-the-last-repairs | mutate-misses-late-failures-and-refuses-double-dash-patches | 1 | A verdict can miss a late failure, and `--patch` refuses to remove a line that starts with `-- ` |
| issue@query@premise-limit-summary | a-premise-summary-repeats-titles-without-their-place | 1 | The summary of a premise's limits can print one title three times and not say which part each qualifies |
| issue@methodology@audit-axes-beyond-the-design-record | how-to-find-where-a-project-misses-its-goals | 1 | How to look at a project as a whole for where it misses its goals or contradicts itself, and what earlier audits taught |
| grounding@methodology@minor-verdicts | requirements-overlooked-in-long-search-reports | 0 | Requirements were overlooked among hundreds of light remarks in search reports |
| grounding@knowledge-architect@step-shell | github-steps-get-pipefail-only-with-explicit-bash | 0 | A step of GitHub Actions gets `pipefail` only if it names `shell: bash` |
| issue@model@declarations-can-lose-shared-qualifications | a-principle-read-alone-can-miss-its-shared-limits | 0 | A principle or an assumption read alone, or in the collection, omits a limit that stands in the introduction |
| issue@knowledge@handbook-principle-fragments | include-a-project-principle-in-a-handbook-page | 0 | A project cannot put its own principle into a handbook page without keeping a paraphrase |
| issue@methodology@designing-pure-operations-around-typed-values | where-separating-logic-from-effects-pays | 0 | Where the separation of logic from effects pays in real code. It also holds the idea of a builder of test projects |

## Goals

| Entry today | Proposed identifier | Citations | What the entry says |
| --- | --- | ---: | --- |
| goal@documentation-stays-consistent | integrity-of-project-knowledge | 4 | Also find unsupported claims and guesses recorded as reasons, and settle whether the record or the software is wrong. |
| goal@common-verification-gates | common-way-to-run-verification-gates | 2 | The project brings its own procedures, and we give a common way to run them. |
| goal@methods-and-project-knowledge | methods-and-knowledge-strengthen-each-other | 2 | Each should strengthen the other. |
