# Identifiers that would mislead: knowledge-architect, knowledge, goals, principles, assumptions

Read at 47d2e4922 in slot 1.

I read 147 entries, all of them whole: 58 design subjects of knowledge-architect, 38 of knowledge, 28 goals, 14 principles and 9 assumptions.
The last two counts take in the entries that docs/principles.md and docs/assumptions.md collect from git, history and methodology.

| | Design, principles, assumptions | Goals (the owner decides) | Together |
| --- | --- | --- | --- |
| Misleads | 8 | 2 | 10 |
| Tells too little | 10 | 1 | 11 |
| Left alone, doubtful | 21 | 3 | 24 |
| Left alone, no doubt | | | 102 |

No assumption needs a rename. One title misleads (`agents-stretch-rigid-rules`, below).

How I worked: I listed the identifiers without their titles before I read the files. I had seen the goal titles already, since AGENTS.md lists them, so my reading of those names was not blind.
"Believes" is what I, one reader, expected. Nobody else was tried.
Citations are counted with `git grep -oF`, generated copies in AGENTS.md, docs/principles.md and docs/assumptions.md included. Every proposed name was free by `klarch id`, run with the binary already built in the slot.

## Design subjects and principles

### Misleads

| Entry | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | --- |
| `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote` | No write of a tool ever loses something a person wrote. | That absolute rule is the one it reports having narrowed in December ("a rule … under which nothing could ever be lost. It led to many guards"). Work is protected against ordinary mistakes, and disposable places are named: a person's file in a generated directory is deleted, a released slot is reset. | `tools-protect-work-outside-disposable-places` | 8 |
| `design@knowledge-architect@a-value-alone-is-checked-while-parsing` | Only single values are checked while parsing, and combinations of options later. | The opposite for combinations. "Two options that contradict each other" are refused before anything runs, and the code after the parse relies on it. What is left for later is whether a branch exists or a citation resolves. | `an-invalid-invocation-is-refused-while-parsing` | 8 |
| `design@knowledge-architect@doc-lints-table` | A table of lints about documentation. | Every crate takes the whole workspace table, which also forbids `unsafe` and `eprintln!`, and needs the `option_env!` line. Two of the three citations are about the whole table. | `every-crate-takes-the-workspace-lints` | 3 |
| `design@knowledge-architect@cause-text-by-fragment-unless-absence` | A test should match a fragment of the message. "Cause text" means nothing to a newcomer. | First compare the finding, which is a value. A fragment comes second, for mistakes that are in the text alone, and the whole text where something must be missing. | `tests-compare-the-finding-before-its-text` | 7 |
| `principle@migration-by-hand` | Migrations are done by hand. | Wider: justify any compatibility reader, fallback or converter by the problem it solves. It is also cited for fallbacks in our mocks, where nobody migrated by hand. Handling ordinary repairs without a converter is one of three parts, and automation is allowed for a substantial gain. | `compatibility-support-needs-a-reason` | 8 |
| `principle@incomplete-verification` | What to do when a verification was not complete. | Show the caller what any answer covers and supports, also "with complete coverage". It is about lookups and reviews as much as verification. | `answers-show-their-limits` | 6 |
| `design@knowledge@explicit-knowledge` | Knowledge should be written down and not stay tacit, the usual sense of the term. | Authors declare a meaning (an identifier, a tag, a reliance) so that a tool can select it, and an empty selection proves little. | `tools-select-only-declared-meanings` | 5 |
| `design@knowledge-architect@development-optimisation` | Making the development process more efficient, a plausible subject in this project. | The compiler's optimisation level in development builds: dependencies at 1, our crates at 0. | `dev-builds-optimise-only-dependencies` | 4 |

### Tells too little

| Entry | What the name makes one believe | What the entry says | Proposed identifier | Citations |
| --- | --- | --- | --- | --- |
| `design@knowledge@agents-stretch-rigid-rules` | Only an observation about agents. True, and not what most come for. | Also the home of the three levels (essential responsibility, plain instruction, guidance) and of when each is due. By my reading about ten of the citations are for the levels or for "the process matters in itself", and a reader cannot tell from the name that they are there. **The title "What do agents do with a rigid rule?" misleads in the same way.** Something like "How much authority should an instruction have?" would fit. Giving the levels a subject of their own is the alternative. I did not weigh it further. | `instructions-bind-no-more-than-they-need` | 19 |
| `design@knowledge-architect@output-nobody-reads` | Output that is useless and could go. | What a command does when the reader closed the pipe: no panic, exit 2, and `gates` and `mutate` go on. The least certain row, since most citing comments say it in words beside the name. | `a-closed-output-pipe-never-panics` | 18 |
| `design@knowledge-architect@ci-trigger-shape` | The events that start CI. | That, and which result permits a merge and why one job must be called `check`. Most citations are for those two. | `when-ci-runs-and-which-result-counts` | 10 |
| `design@knowledge-architect@development-scope` | Unclear: what is in scope for development? | For whom we build: Rust projects of the owner where agents do the work. Also which tools stand alone. | `built-for-rust-projects-developed-by-agents` | 9 |
| `design@knowledge-architect@ne-minimal` | Nothing. "ne" is an abbreviation of `non_exhaustive`. | Four types are `#[non_exhaustive]`, and elsewhere a compile error is wanted. | `few-public-types-are-non-exhaustive` | 8 |
| `design@knowledge-architect@ask-by-reliance` | Nothing definite. | We ask something of an adopting project only when a tool or a method relies on it. | `ask-a-project-only-what-we-rely-on` | 5 |
| `design@knowledge-architect@supported-clients` | Customers or API clients. | The supported harnesses. Everything else here says "harness" (`goal@supported-agent-harnesses`). | `only-claude-code-and-codex-are-supported` | 3 |
| `design@knowledge@choosing-structure` | How to structure a document. | Which distinctions the model should carry as fields, classes or relationships. | `which-distinctions-the-model-carries` | 2 |
| `design@knowledge-architect@recurring-work` | Automating recurring tasks, as in `goal@automate-recurring-tasks`. | The cost of what our product makes each session or owner repeat, and when repetition is worth it. | `who-pays-for-repeated-work` | 1 |
| `principle@additional-local-choice` | Nothing definite. | Keep as a local principle only what the shared methods should not teach, or our own success hides a gap. | `keep-local-only-what-the-handbook-should-not-teach` | 1 |

## Goals, for the owner

| Goal | What the name makes one believe | What the goal says | Possible identifier | Citations |
| --- | --- | --- | --- | --- |
| `goal@common-verification-gates` (misleads) | We supply gates that all projects have in common. | The project brings its own procedures, and we give a common way to run them. | `common-way-to-run-verification-gates` | 2 |
| `goal@documentation-stays-consistent` (misleads a little) | Documents agree with each other. | Also find unsupported claims and guesses recorded as reasons, and settle whether the record or the software is wrong. | `integrity-of-project-knowledge` | 4 |
| `goal@methods-and-project-knowledge` (tells too little) | We provide both. | Each should strengthen the other. | `methods-and-knowledge-strengthen-each-other` | 2 |

- **For:** each new name follows the goal's own title, so no commitment changes, and there are few places to reread. For the first, design@knowledge-architect@one-program-for-the-tools says why a project's gates are its own, which the present name contradicts.
- **Against:** AGENTS.md shows each goal's title beside its name to every session, so the name is seldom seen alone. For `documentation-stays-consistent`, the three citations outside AGENTS.md are all about pointers or quotations that go stale, and the present name fits these well.
- **My view:** the first is worth it, the third is cheap, the second is the closest call.

## Doubtful, left alone

Goals

- `goal@branch-work-shaped-for-review`: leaves out that the reader is a person, which is the point of the goal. Not false.
- `goal@the-workflow-leads-to-better-code`: the goal is about shared engineering knowledge, tests included, more than about the workflow.
- `goal@rust-projects`: could be read as "Rust only", which design@knowledge@goal-authority warns against. The name itself does not say so.

Design of knowledge-architect

- `platform-skips` (52 citations): could mean that a platform is skipped. The citing comments I saw say what the system lacks, which makes the sense clear.
- `blocking-jobs`: names the topic and not the answer, that Linux holds a merge, and Linux and Windows a release. That answer changes with the owner's choices.
- `api-facade`, `model-crate`, `testing-crate`, `target-directory`: bare topics, like the handbook's bad example `import-handling`. One can still guess what they are about. Take `target-directory` (1 citation) and `model-crate` (8) first if someone works on them. Good questions would be who may delete `target/` and why reading needs no checker.
- `tools-read-cargo-through-the-crate`: does not say which crate. The five citations are in `cargo-reader` itself, in two manifests that depend on it and in one design subject.
- `a-typed-command-returns-its-outcome`: "typed" could mean typed on a keyboard, as in `git-typed-by-hand`. The rest carries the answer.
- `package-include-whitelist`: says nothing of the crates.io page or the changelog per crate, for which others cite it.
- `git-typed-by-hand`: does not say that the danger is lost work.
- `changelog-section-fixed-at-release`: the form may still change. An exception, which belongs in the text.
- `no-history-beyond-the-branch`: does not say that it limits checks and not investigators. Another condition.
- `work-coordination`, `shared-product-scope`: vague, close to their subject, few citations.

Design of knowledge

- `validity-for-exploration`, with `principle@validate-before-exploration`: could suggest that a lookup refuses while a citation is broken, which was so until December. Validating first is still right, and only the consequence differs.
- `methods-together`: names one of two halves. The other is how to reach someone in the middle of other work.
- `contributor-familiarity`: does not say that the introduction has to supply it.
- `design-subjects`, `grounding-subjects`: name the kind and not the reason, that the problem stays when its solution goes, and that evidence can be reused.

Assumption

- `routine-agent-access`: access to what? With its kind, "agents have routine access" is near enough.

## Outside the share

- `design-area@knowledge-architect@naming-and-packaging` has the title "What users may rely on", and that is what most of it holds. Names are one subject of seven. An area's name is its file path, so the change would be a move.

## Limits

- I read every entry, but of the citing places only those of 28 entries, for some of them not all, and only the lines around the citation. The remarks on what citations are for rest on that, and "about ten" for `agents-stretch-rigid-rules` is a reading.
- I did not check whether the entries are true of the code, except that `crates/cli/src/cli` does declare conflicting options to clap.
- `target/release/klarch` was run and nothing was built or changed in the slot.
