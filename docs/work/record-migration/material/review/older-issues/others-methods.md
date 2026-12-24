# Older issues before 0.13.0: methodology, knowledge, knowledge-architect, harnesses

Question: which open issues are better solved before the release, quick to fix, or already settled?
Read at 2cd37811d (slot 4), all 56 issues in full, plus review.md, plan.md, contribute.md, introduction.md
and the issues on one-reader-per-question (fe8b78db2). agent-config has no open issue.
Bar used: the owner's Q1530 in docs/work/record-migration/README.md, hold the release only for instructions
that mislead or work against a goal. Handbook paths are under
crates/knowledge/methodology/src/handbook/bundle/ (B/ below).
Nothing was edited. The wordings are proposals.

## Better solved before the release

1. issue@knowledge-architect@retired-crates-remain-on-crates-io. Each placeholder says the next release will
   publish the crate. That is false for users as soon as 0.13.0 is out. Owner only: remove the names from
   their script, then delete the crates. The issue counts eight with `knowledge-architect-work`, but the owner was told of
   seven, and docs/design/versions-and-releases.md says seven. I did not query crates.io.
2. issue@methodology@passages-that-say-the-same-thing-twice, two of its smaller points.
   - B/implement.md:39-43. A consequential choice met during implementation is sent to the record, with no
     mention of the owner. AGENTS.md makes involving them mandatory. An earlier paragraph (:35-37) sends a
     failed premise to Design, so the gap is this case only. Add: "Bring it to the owner while they can still shape it, unless they
     left such choices to you."
   - B/setup.md:161. "Put standing reservations in the project introduction" leaves out permissions.
     B/contribute.md:31-32 relies on a standing delegation. Write "standing reservations and permissions,
     such as merging without asking".

## Quick

1. Same issue. crates/knowledge/methodology/src/handbook.rs:304 prints "The project has recorded no goals yet." and
   stops. Seen in a fresh `klarch init --docs-only`. Add: ask the owner before a choice that depends on one,
   and see the foundations reference. A test may compare the text. Not checked.
2. Same issue. B/introduction.md:71 (AGENTS.md "Before editing") uses "principal checkout" undefined. The only
   hint is in the last section. Define it there: the checkout that the linked worktrees belong to, first in
   `git worktree list`.
3. issue@methodology@two-methods-list-no-essential-responsibilities. The issue allows for the pages saying so.
   Add at the top of B/implement.md and B/plan.md that the page adds no mandatory responsibility and that
   those in AGENTS.md apply. Then it closes. This describes today's text and does not settle whether they should have some.
4. issue@methodology@recovering-context-after-compaction. B/project.md:162-165 restores methods and warns
   about lost conditions, but not that an owner's "yes" can outlive its question. Add: read the exchange with
   `{{command}} transcript show SESSION --conversation` before relying on such an answer. I ran it on the live
   coordinator session (Claude Code) and it read the file while in use. Codex was not tried. What compaction
   keeps remains unverified, so narrow the issue rather than close it.
5. issue@methodology@a-command-chained-after-a-failing-check-recurs. Our own guide.md:162-163 warns about `;`. Adopters get
   only the pipe advice in B/setup.md. After the gates command in B/integration.md add: run the next step only
   if it passed, joined with `&&` or in a separate call, because `;` runs it whatever the check found. About 20
   recorded cases, in two projects. The hook question stays open. A project that replaced this procedure
   will not get the sentence.
6. issue@methodology@preserving-work-evidence-in-history. Its last paragraph is out of date. B/review.md now
   says where to keep a summary without a plan and to save briefs that Codex encrypts. Delete the paragraph.

## Can close

1. issue@methodology@a-session-misinformed-about-its-machine-is-not-sent-to-the-local-notes. It asked for an
   occasion the session can see. AGENTS.md of every project now says to check local.md if present, with no
   condition on suspecting the machine (handbook.rs:367, seen in the fresh project). Nothing to keep. That a
   session follows it was not observed.
2. issue@methodology@the-installed-shell-commands-assume-a-posix-shell. The heredocs and `export` line are
   gone. SHELLOPTS is given only for a harness that starts Bash. design@knowledge-architect@platforms-served and the setup
   table say the workflow is supported on Linux alone, and keep the owner's later aim for Windows.
3. issue@methodology@this-repository-s-heads-await-the-design-record-axis. It inventories 0.12 heads. The
   names I searched survive only in issues and old plan material, and work@record-migration rewrote the
   subjects. Nothing to keep. Remove the citation at docs/roadmap.md:29.
4. issue@methodology@the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow. Its premise,
   that no installed text relies on `--merge-ready`, is false: B/integration.md runs it and covers a local and
   a remote base. Releasing has its own issue. One part is unmet: the owner's lead also named pull requests with
   CI, and there setup asks each project to write its own replacement. So either cut the issue down to that, or
   close it if the owner is content. Thaum's planned move to the shared gates is recorded there too. Repair the citations at
   docs/design/tools-and-workflow/project-scope-and-adoption.md:162 and
   docs/work/engineering-knowledge/first-contact.md:458.
5. issue@methodology@no-installed-procedure-runs-a-survey-of-prior-art. B/investigate.md now teaches surveys, which
   ideas transfer, and replacing an existing system, which is the Ventus lead. The case is told in
   investigation-and-review.md:436, which cites the issue and needs a new source. The owner once
   said they had plans for this, so ask before closing.

Already fixed on one-reader-per-question: Plan no longer gives the cold reader other work.

## Read and left for later

harnesses: a-dispatched-agent-can-hand-back-while-its-own-agents-run (upstream).
knowledge: custom-subject-registers (the changelog announces the direction, nothing is removed yet),
handbook-principle-fragments, no-command-renames-or-moves-an-entry-or-a-component, shape-of-the-goal-register,
sharing-tentative-observations, the-documents-do-not-render-as-a-site, validate-record-for-exploration (the roadmap
already says it need not hold the release), which-relations-should-guide-knowledge-selection.
knowledge-architect: a-minor-change-under-zero-x-may-take-the-patch-number (0.13.0 holds major changes, so it does
not affect this number), a-typed-command-prints-and-exits-rather-than-returning-data,
distribution-without-rust-extensions, linear-history-could-be-an-option, migration-cost-at-stability,
no-release-procedure-is-shipped-to-a-consuming-project.
methodology: a-head-s-measurement-says-nothing-of-its-magnitude, a-one-time-technical-setup-has-no-place-a-project-gets-it-from,
a-searcher-misjudges-an-entry-the-work-contradicts, a-target-project-collects-no-feedback-from-use,
audit-axes-beyond-the-design-record, co-development-through-a-cargo-patch, comments-that-record-old-verification,
cost-of-implementation-delegation, designing-pure-operations-around-typed-values, does-the-design-exchange-work,
explain-ci-setup-and-tradeoffs, help-projects-design-their-own-methods, how-parallel-work-is-partitioned-among-agents,
improving-performance-has-no-activity, instruction-economy-across-the-installed-suite, methods-beyond-software,
owner-knowledge-without-a-good-home, re-exported-interface-items-are-hard-to-see-from-the-defining-crate,
redesign-the-retrospective, review-input-can-exceed-a-workers-context, startup-instructions-by-role,
testing-infrastructure-guidance, the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit,
the-review-cost-counts-are-not-compared-yet, the-workflow-assumes-one-unnamed-owner,
verification-and-use-of-documented-tools, verify-before-relying-lapses-recur-beyond-the-claim-check,
when-should-a-refactor-share-one-branch, when-to-write-a-detailed-specification,
where-knowledge-goes-slips-recur-in-commit-messages-and-heads.

Side measurement for instruction-economy: AGENTS.md is 23,155 bytes in a fresh documentation-only project and
29,486 here on the review branch. Codex stops at 32 KiB by default.
