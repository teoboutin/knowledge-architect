# Identifiers of the design subjects of `methodology`

Checkout: slot 1 at 47d2e4922. Read: **all 90 subjects, each whole**, with the area introductions.

| Kind | Count |
| --- | --- |
| The identifier misleads | 16 |
| The identifier tells too little | 8 |
| Left alone | 66, of which 14 are listed below as doubtful |

Limits of the method. `cargo klarch list` prints identifier and title together, so I never saw an identifier without its title. For the 72 subjects outside `instruction-delivery` I wrote my expectations down before opening the files (`expectations.txt` beside this report, for the plain names only "as named"). For the 18 in `instruction-delivery` I did not, so those judgements were made with the text already known. Whether an identifier misleads is my judgement, no other reader tried them.

Every proposed identifier was reported `free` by `cargo klarch id`. Citations are the count of `git grep -oF '<citation>' | wc -l`. It includes generated files (one of the 5 of `removing-what-nobody-used` is in docs/principles.md) and leaves out the `subject:` declaration.

## Need attention

| Entry (full citation) | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | --- |
| **Misleads** | | | | |
| `design@methodology@review-repair-appended-or-folded` | How to commit a repair after a review: as a new commit or folded into the old one. | Nothing about commits. One independent round is required, a reading of the repair is a choice, and how to tell whether earlier scrutiny still covers the result. | `when-a-repair-needs-another-review` | 6 |
| `design@methodology@session-carries-its-own-work` | We tell a session to do its own work, as 0.12 did. | The handbook gives no such advice about implementation, and whether to bring it back is open. It collects what we know for whoever decides. | `whether-to-hand-implementation-to-an-agent` | 3 |
| `design@methodology@record-searched-before-the-work` | One search of the record before the work is what we ask. | Nearly the reverse. Even a perfect first search misses the choices that come up later, so investigate again when the work changes. | `investigate-again-when-the-work-changes` | 10 |
| `design@methodology@removing-what-nobody-used` | We remove what nobody used. | No recorded use is far from enough to remove something. Find out what it was for and whether anyone knew of it. | `lack-of-use-does-not-justify-removal` | 5 |
| `design@methodology@search-record-kept-per-occasion` | A "search record", one per occasion, is a document we keep. | Keep the substantive reports of investigators and reviewers with the plan, and retire them with it. No search record exists. | `investigation-reports-kept-with-the-plan` | 3 |
| `design@methodology@documentation-lints-asked-where-the-review-relies` | Our reviews rely on documentation lints, and we ask projects to enable them there. | "None of our review roles assumes they are enabled." A lint reports where an item is defined, so a project enables it in the defining crate. | `documentation-lints-follow-definitions` (the present title) | 1 |
| `design@methodology@partition-by-argument` | Make one subject for each argument. | The boundary follows what a reader needs together. Arguments examined separately may well share a subject. | `subjects-follow-the-question-a-reader-brings` | 6 |
| `design@methodology@rejected-citation-direction` | A direction of citation that we rejected, or a rule on which side cites a rejected design. That rule went with the register `rejected`. | Explain an alternative that is likely to return beside the choice that beat it. | `rejected-alternatives-stand-beside-the-choice` | 0 |
| `design@methodology@summary-of-the-record` | There is a summary of the record. | Before each merge the agent tells the owner which entries entered, left or changed their meaning. | `owner-told-which-entries-changed-before-a-merge` | 2 |
| `design@methodology@observed-habits` | The list of what agents were seen to do. That is `register@agents@habit`. | What 0.13 lost by relaxing 0.12, which reviewer asks for it now, and why habits got a register. | `safeguards-lost-when-the-instructions-were-relaxed` | 10 |
| `design@methodology@tripwire-admission-test` | Tripwires exist and pass a test to enter their register. Both are retired. The mark is `tag:warning`. | Which failures deserve a warning, where it stands and when it goes. | `warnings-for-failures-nobody-would-notice` | 1 |
| `design@methodology@unrecognised-entries-reach-upstream` | Unknown *record entries* are reported to us. | It is about transcripts. The tool asks the agent to tell the *owner*, in two cases only, and sending anything outside stays the owner's decision. | `unknown-transcript-data-is-reported-where-it-is-met` | 1 |
| `design@methodology@release-maintenance-build` | How to build for a release, or to maintain released builds. | The maintenance program runs in Cargo's release *profile*, so that the gates do not overwrite the running binary. | `maintenance-program-runs-in-the-release-profile` | 0 |
| `design@methodology@no-security-axis` | Reviews have axes, and security is left out of them. | No *general* security reviewer. A named threat does get an expert reader, and the correctness role examines unsafe code. The title, "Choose checks for the failures that matter", misleads too, since it never mentions security and sounds like `design@methodology@choosing-verification`. | `no-general-security-reviewer` | 1 |
| `design@methodology@review-axes` | A list of axes that a review goes through. The handbook no longer uses the word, outside citations of this name. | That list grew by one after each failure and was dropped. Each question that the work raises gets its own reviewer. | `each-review-question-gets-its-own-reader` | 21 |
| `design@methodology@instruction-admission` | An instruction passes an admission test before it enters the handbook. | It rejects an answer per clause, and has to explain its own name: "Admission here means deciding what to offer, where and with what force." It is cited for what an agent would not think of, and for orders against advice. | `what-to-teach-agents-and-with-what-force` | 16 |
| **Tells too little** | | | | |
| `design@methodology@fork-choice-in-weak-form` | Nothing certain. In this project "fork" mostly means an agent that inherits the conversation, so one may think of that. "Weak form" had a meaning only in an earlier discussion. | Which choices the owner takes part in, which the agent makes and reports, and what an approval covers. | `which-choices-the-owner-takes-part-in` | 12 |
| `design@methodology@structure-the-flow` | Some flow gets a structure. | What makes a design discussion with the owner work: show that an idea was tested, open and close it visibly, build nothing meanwhile, small batches. | `what-makes-a-design-discussion-work` | 15 |
| `design@methodology@configured-workflow` | Something about settings. | Which instructions apply when several meet, and the three levels of authority they have. The title, "Preserve the configured workflow across environments", names the first part only, and is no clearer. | `how-much-authority-an-instruction-has` | 17 |
| `design@methodology@worker-lifetime-delivery` | Three nouns whose relation stays open. | An answer, the end of the work and a free checkout are three separate facts. | `a-report-does-not-prove-the-worker-stopped` | 2 |
| `design@methodology@convergence-count-scope` | Three nouns, all from an earlier audit procedure. | In later passes of an audit most findings can come from its own repairs, so a total says little about progress. | `an-audit-can-find-problems-its-repairs-made` | 6 |
| `design@methodology@execution-boundaries` | Perhaps where a process or a sandbox ends. | How to divide work, and that a useful review, commit and merge need not fall together. The title, "Where should work divide?", does not say it either. | `where-to-divide-work-for-review-and-merging` | 6 |
| `design@methodology@technical-understanding` | How much an owner or an agent understands. | A discussion settles the behaviour first and then the code, and either part can reopen the other. | `behaviour-discussed-first-and-then-the-code` | 6 |
| `design@methodology@evidence-scope` | Evidence of any kind about anything. | What a trial of an *instruction for agents* can show, and why we judge the quality of a method by real work and not by graded trials. .knowledge-architect/guide.md sends whoever tests agent behaviour here. | `quality-of-a-method-is-judged-in-real-work` | 5 |

Together 155 citations. Three entries hold 54 of them: `review-axes`, `configured-workflow` and `instruction-admission`. If you cannot do all, the first eight rows cost 34 and give a reader the most wrong beliefs.

Before renaming, note that `instruction-admission`, `review-axes` and `structure-the-flow` each answer several questions, and their citations rely on different parts. So each citing sentence may deserve a different reading, and a later split would change the names again.

## Doubtful, left alone

- `design@methodology@consumer-interface-argued-from-goals` (5) — The main answer is that `pub` in Rust promises nothing to consumers, and the interface is found by its use. Goals appear only as what names the consumers, so the name is narrow and not false. The first I would add, as `rust-pub-is-not-a-promise-to-consumers` (free).
- `design@methodology@guidance-selection` (18) — The name hides the answer, that the reader chooses and no tool does, and also that it holds why principles are read in full and the 40,000-byte limit, for which several places cite it. README.md uses it as its example. No single name covers this, so look first at whether the subject should be split.
- `design@methodology@root-introduction` (10) — One can guess that it is about AGENTS.md. The title, "Publish the introduction and handbook together", covers only its first part.
- `design@methodology@module-split-guidelines` (10) — The identifier is a fair hint. The title, "Identify preparation before the change", tells nothing about modules and deserves a repair.
- `design@methodology@component-cut-grounds` (7) — "Cut" could be read as removal. "Component" and "grounds" still lead to the right subject.
- `design@methodology@main-session-model` (1) — Could mean a concept of the main session. The title settles it.
- `design@methodology@routine-tool-permissions` (2) — Does not give the answer, that permissions are left to the operator. The subject is guessable.
- `design@methodology@goal-one-meaning-any-breadth` (4) — Cryptic at first, but it does state the answer.
- `design@methodology@repair-decisions` (5) — Could mean deciding on repairs. Close enough to a repair that brings a new decision.
- `design@methodology@reasoning-behind-tests` (4) — Leaves out that an author sees each new test fail once, for which it is cited. That is a part, and the name is true.
- `design@methodology@grounds-for-a-choice` (5) — Near to `designs-rest-on-argument`. The difference, real reasons against invented ones, shows only in the title.
- `design@methodology@plan-lifetime` (13) — Mostly cited for archiving a discussion, which the name does not suggest. It is true of the whole.
- `design@methodology@authoring-occasion` (5) — Does not say authoring of what. In `methodology` one guesses instructions.
- `design@methodology@agent-definitions` (14) — A topic without its answer, but a reader finds what they expect.
