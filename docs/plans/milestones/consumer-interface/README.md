# The consumer interface: what a project's intended consumers use is argued from its goals and recorded in heads, and everything else is internal

## Status and audience

This milestone document is the plan of the work that defines a project's **consumer interface**:
the part of what a project exposes that its goals name an intended consumer for. Everything else is
**internal**: it earns no design head by entry test 1 and no compatibility shim, and a change to it
that no consumer meets earns no changelog entry and no version bump; a change to it that a consumer
meets is entered in the interface crate the consumer meets it through. The first slice puts the rule into the installed text, for every target
project; the second brings this repository to it. The document leaves the repository in a commit
of its own once its last slice has landed and every default it lists is ruled, cited as
`milestone@plans@consumer-interface`.

- It is written for a session that did not witness the design discussion that produced it.
- Where it, or one of its slice specs, and a design home disagree on a point its section "What is
  already decided" does not list as reversed or rewritten, the design home wins, and the
  disagreement is a defect of the plan.
- Every name it uses is defined in it, under Names or New names, in one place, or exists in the
  tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits. D1 to D13 of "Defaults awaiting the owner" are ruled.
- It was assembled from the transcript of one session. The discussion begins at the owner's message
  that opens "I want to discuss the definition of public API in a project following the klarch
  workflow", a pasted text, and ends at the owner's word on the last checkpoint, the message that
  opens "1. indeed my newer words replace those of that time." Find the session by that opening
  message. It holds five messages of the owner up to that word, and one more the owner typed while
  the session was mid-turn in round 1: the rounds below, each named by its opening words. "The
  reply to round n" is every message of the session between round n and round n+1; the reply to
  R5 came after the last checkpoint, so the committed transcript does not hold it, and
  `argument@consumer-interface@arg-50` is its whole record.

| round | the owner's message opens with |
| --- | --- |
| R1 | "I want to discuss the definition of public API in a project following the klarch workflow", with the message typed mid-turn, "These instructions would not apply only to klarch, but also to target projects" |
| R2 | "agreed shipping release and changelog skills can be left for later" |
| R3 | "consumer-goals-asked-at-goal-setting agreed it belongs in the goal setting skill" |
| R4 | "consumer-scope-in-goal-review yes I meant review, and agreed on A" |
| R5 | "1. indeed my newer words replace those of that time." |

The threads and the arguments are in [deliberation](deliberation.md), those of the slices
included, since this document cites each thread, per
`skill@knowledge-architect-planning@spec-contents`; no slice has a `deliberation.md`. The generated lines of the discussion's record search are [the discussion's
search](search/discussion-1.txt), and the trimmed transcript is [the transcript](transcripts/1.txt).

## How the work is done

Read `skill@knowledge-architect-planning@working-a-slice` whole before each slice, and follow it.
Two additions bind this milestone:

1. **Each edit of the installed text is argued from the side of a target project other than
   knowledge-architect**, following what knowledge-architect asks, per
   `path@agent-skills@CLAUDE.md`, section "Editing an installed skill or agent", read whole before
   slice 1, and `principle@installed-text-works-with-what-an-installing-project-holds`: the edited
   instruction is followed, and gives the result it intends, with none of this repository's record.
   Each slice-1 step below states that argument.
2. **Snippets of proposed text in these documents are illustrations of a shape**, never authority:
   each is written under `skill@knowledge-architect-agent-configuration` at its step, and its
   wording is the step's.

## Names

| name | what it names |
| --- | --- |
| the installed text | the files under `path@agent-skills@content/`, `path@agent-skills@fragments/` and `path@agent-skills@snippets/`, which `cargo klarch install-agent-skills` copies under .claude |
| the head-entry-tests fragment | `path@agent-skills@fragments/head-entry-tests.md`, the three entry tests of a design head; its five hosts are listed by `FRAGMENT_HOSTS` in `path@agent-skills@src/lib.rs` |
| entry test 1 | test 1 of the head-entry-tests fragment, "reversing it would change **an interface others consume**…" |
| the fragment of losing alternatives | `path@agent-skills@fragments/losing-alternatives.md`, whose test 1 reads "it would change an interface others consume, as entry test 1 of `primer@design-heads` defines it" |
| the fragment of the owning Component | `path@agent-skills@fragments/owning-component.md` |
| the goal standard | `path@agent-skills@fragments/goal-standard.md` |
| step 1 | step 1 of `skill@knowledge-architect-goal-setting@drawing-out-intent`, "Ask the owner to state their intent" |
| the asks list | `skill@knowledge-architect-setup@asks-of-a-project` |
| the design-record axis | the section "The design-record axis" of `skill@knowledge-architect-project-audit`, `skill@knowledge-architect-project-audit@design-record-axis` |
| a crate-level doc | the `//!` lines at the top of a crate's src/lib.rs, which docs.rs renders, or, where the crate has no library target, at the top of each of its binary crate roots, such as tools/xtask's src/main.rs and src/bin/fake_cargo.rs |
| a crates.io page | a crate's CRATES-IO.md, per `design@knowledge-architect@crates-io-page-file`; every one is citation-free at the level `all` of `[walk.citation-free]` in knowledge-architect.toml |
| the adopting projects | rootpoint, ventus and thaum |
| the fragment of a split's reach | `path@agent-skills@fragments/split-reach.md`, which the development skill's section "A module with a signal for a split" includes |
| the module guidelines | the development skill's section "A module with a signal for a split", which includes `path@agent-skills@fragments/module-split.md` and the fragment of a split's reach; the skill's description calls it so |
| a skill's or an agent's source | the file under `path@agent-skills@content/skills/` or `path@agent-skills@content/agents/` named by the skill's or the agent's name without the prefix `knowledge-architect-`: the setup skill's source is `path@agent-skills@content/skills/setup/SKILL.md`, the code-claims reviewer's `path@agent-skills@content/agents/code-claims-reviewer.md` |
| the four issues | `no-head-states-which-public-items-a-consumer-may-rely-on`, closed in the branch that adds this document; `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` and `issue@knowledge-architect@command-output-is-not-declared-a-contract`, narrowed in that branch; and `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to` |

## What the work is

**Today neither the installed text nor this repository says which part of a project's public
surface its consumers are meant to use.**

- **The installed text.** Entry test 1 counts "an interface others consume: a type or a signature
  that crosses the boundary of a separately built unit (a crate, a package, a library, a module
  others import), a file format, a document grammar, a command line", lines 7 to 9 of the
  head-entry-tests fragment. "Others" is undefined, so in a workspace of several crates every `pub`
  item of every crate passes. The same undefined word is in the fragment of losing alternatives, line
  24; in the goal standard, line 51, "an interface others consume earns a design head"; in
  `agent@knowledge-architect-code-claims-reviewer`, its description and line 20, "where the diff
  changes a public interface others consume, such as a published crate's library API"; and in the
  review skill's table of axes, the code-claims row, its last cell, "where the diff writes a
  statement about code or changes a public interface others consume". The fragment of the owning Component, line 10, calls a depending Component "a consumer
  of its interface". `skill@knowledge-architect-component-creation`, line 44 of its source, counts
  "the consumers outside it that the project's record names". The installed text says nothing of
  semver, deprecation or backward compatibility: a search of the installed text's source for
  "semver", "deprecat" and "backward" returns nothing. (Measured with
  `grep -rniE "semver|deprecat|backward" crates/agent-skills/content crates/agent-skills/fragments crates/agent-skills/snippets`.)
- **The behaviour, reported by the owner from sessions in target projects**, this one included,
  `argument@consumer-interface@arg-1` and `argument@consumer-interface@arg-53`, and seen also in
  Python projects, which are no target projects and are no part of the evidence: agents keep compatibility shims, deprecated aliases and
  near-duplicate functions for code no intended consumer uses, or refuse to change it; changelogs
  gain entries no consumer meets; interfaces between internal crates gain design heads. The
  mechanism, stated by the session and not contested: agents treat every item the language makes
  reachable as consumed, because no text says which items intended consumers use.
- **This repository.** `design@knowledge-architect@versioning-policy` classes "the library APIs"
  with no list of crates. `design@knowledge-architect@entry-owning-component` writes an entry in
  "the crate whose public surface the consumer meets the change through", so a change of `git`'s
  API owes an entry in `git`. `design@knowledge-architect@api-facade` has each crate root publish
  "what its consumers meet". The adopting projects depend on four crates alone,
  `knowledge-architect`, `knowledge-architect-gates`, `knowledge-architect-mutate` and
  `knowledge-architect-testing`, `argument@consumer-interface@arg-8`; thaum's extension reaches
  `Model`, `Manifest`, `Finding` and `Document` through `cli`'s re-export,
  `argument@consumer-interface@arg-50`. These are observations that agree with the list the goals
  give, never its ground: `goal@serves-one-kind-of-project` rules out narrowing what
  knowledge-architect covers on what the projects that exist today use.

**Outside the work:**

- **A release and changelog procedure shipped to target projects**: later, on the owner's word in
  R2, under `goal@generic-tools-and-procedures-are-shipped`;
  `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project` holds it
  (`thread@consumer-interface@installed-or-local-scope`).
- **Which command data gets a machine-readable form or a library function**: stays with
  `issue@knowledge-architect@command-output-is-not-declared-a-contract`, which slice 2 narrows to
  that question (`thread@consumer-interface@command-output-scope`).
- **The agent bundler's goal**: a later goal of the owner; the bundler's items enter the consumer
  interface when it does, `argument@consumer-interface@arg-21`; the bundler's work is
  `issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`.
- **A narrower view of a re-exported type**, such as an extension seeing the entity table and the
  anchors through a view rather than as they are: stays with
  `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to`,
  `argument@consumer-interface@arg-50`.
- **An audit pass that reads only the entries a rule change affects**: stays with
  `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects`, on the owner's
  word in R5, `argument@consumer-interface@arg-51`.
- **The design skill's contract test of bounded work**, "No other Component and no consumer has to
  adapt": unchanged, since it bounds a piece of work, not what a project promises,
  `argument@consumer-interface@arg-17`; `design@agent-skills@bounded-path-in-design` is read, and
  needs no change.
- **A check of the manifest or of the changelog that refuses an entry in an internal crate**:
  not built; its question stays open, in the issue slice 2's harvest opens; see "Losing
  alternatives".

## What is already decided

**The design rests on**, and does not argue again:

- the goals: `goal@serves-one-kind-of-project`, whose "That is admitted and never owed" makes use
  outside a target project, or where a project does not follow an ask, no obligation; `goal@every-target-project-can-adopt-it`, which a
  version and its changelog serve; `goal@agents-work-without-drift`;
  `goal@generic-tools-and-procedures-are-shipped`; `goal@projects-add-their-own-checks`;
- the principles: `principle@integrated-test-through-public-api`, whose "public API" keeps its
  Rust meaning, its "a consumer of the project" argued again in slice 2; `principle@ask-by-reliance`;
  `principle@installed-text-works-with-what-an-installing-project-holds`;
- the heads of the installed text's record: `design@agent-skills@behaviour-additions-need-real-use`,
  which the owner's report meets, `argument@consumer-interface@arg-29` and
  `argument@consumer-interface@arg-53`;
  `design@agent-skills@audit-triggers`; `design@agent-skills@term-defined-at-first-load`;
  `design@agent-skills@asks-stated-in-installed-text`; `design@agent-skills@shared-text-fragment`;
  `design@agent-skills@bounded-path-in-design`;
- this repository's heads: `design@knowledge-architect@version-lockstep`,
  `design@knowledge-architect@api-facade`, `design@knowledge-architect@the-binary-crate-keeps-the-package-name`,
  `design@knowledge-architect@capability-cost-before-migration`,
  `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`,
  `design@model@absent-version-section`, `design@knowledge-architect@crates-io-page-file`;
- the rejected designs: `rejected@check@doc-hidden-test-items`,
  `rejected@agent-skills@head-repaired-only-when-touched`,
  `rejected@agent-skills@head-rules-one-fragment`.

**The rule that a thread's slug goes to the entry of one of its decisions is removed**, on the
owner's reopening, in a change of its own before this milestone: it is now the design not kept
`rejected@agent-skills@thread-slug-is-entry-id`. Each harvest row maps each thread to the entries it
gives, each entry slug naming its decision.

**The decisions the work reverses or rewrites**, each with the texts its change repairs and the
slice that judges or updates each, are listed in each slice's spec: the installed text's in
`spec@consumer-interface@installed-rule`, this repository's in
`spec@consumer-interface@klarch-conformance`. In short:

| decision | change | slice |
| --- | --- | --- |
| `design@agent-skills@a-head-is-owed-by-an-entry-test` | test 1 restated over the consumer interface, in the head of its reading of test 1 that slice 1's conforming step cuts out of it | 1 |
| `design@agent-skills@code-claims-scope` | the reviewer's check reads the consumer interface, in `design@agent-skills@documentation-completeness-read-on-the-consumer-interface-alone`, cut out of it by slice 1's conforming step and harvest | 1 |
| `design@agent-skills@dependency-decision-home` | "a consumer of its interface" becomes "a dependent" | 1 |
| `design@knowledge-architect@versioning-policy` | the table classes what the consumer interface does | 2 |
| `design@knowledge-architect@changelog-entries` | entries only for changes of the consumer interface | 2 |
| `design@knowledge-architect@entry-owning-component` | its rule kept, its examples moved to the interface crates | 2 |
| `design@knowledge-architect@changelog-per-published-crate` | argued again: its reader of one crate's package | 2 |
| `design@knowledge-architect@facade-role-modules-per-kind-of-use` | argued again: `check` internal, `testing` left out | 2 |
| `design@check@the-facade-publishes-what-a-consumer-needs` | argued again: a frontend that is no command line leaves it, since no goal names one; `create` internal | 2 |
| `design@model@model-facade` | split in three by slice 2's conforming step, which public items in the new head `design@model@public-for-a-dependent-across-a-crate-boundary` and the entity table public as it is in the new head `design@model@model-publishes-its-entity-table-as-is`; its wording on what makes an item public, then in the first new head, rewritten at step 4 | 2 |
| `design@query@a-function-takes-a-configured-manifest` | its ground re-pointed from an undrafted intent to the root head | 2 |
| `principle@an-operation-in-git-s-terms-is-the-library-s` | its clause "a function stays public whether or not a crate of the workspace calls it", argued again under `skill@knowledge-architect-design` | 2 |
| `principle@integrated-test-through-public-api` | its "a consumer of the project" argued again under `skill@knowledge-architect-design`, keeping "benefits its consumers, such as those who write extensions" | 2 |
| `rejected@knowledge-architect@narrowing-instead-of-documenting` | its scope restated by item: an item of the consumer interface stays inside it wherever it is defined, and an internal item of `git`, `check` or `model` falls outside it; cited afterwards by the head whose argument decides its question, or leaving the `rejected` home where none does | 2 |
| `design@knowledge-architect@internals-included-not-exported` | argued again, reversed if its ground falls | 2 |
| `helper-exported-from-a-published-library` | argued again with the head above; leaves the `rejected` home if the head is reversed, since its design is then built | 2 |

**The verdicts of the discussion's record search whose outcome changed the design, a thread or the
work**, with that outcome; the other verdicts, and which entry was a seed or a pull-in, are [the
discussion's search](search/discussion-1.txt):

| entry | verdict | outcome |
| --- | --- | --- |
| `design@knowledge-architect@versioning-policy` | conflicts, check-reversal | rewritten in slice 2 |
| `design@knowledge-architect@changelog-entries` | conflicts, check-reversal, with a question on which section a Migration entry names | rewritten in slice 2; the question is answered by the owner's R5 point 3: the entry names the design-record axis, so the head's rule on a Migration entry stands |
| `design@knowledge-architect@entry-owning-component` | conflicts, check-reversal | its rule kept, `argument@consumer-interface@arg-38`; its examples rewritten in slice 2 |
| `design@knowledge-architect@changelog-per-published-crate` | conflicts, check-reversal | argued again in slice 2 |
| `design@knowledge-architect@the-binary-crate-keeps-the-package-name` | conflicts, check-reversal | the session's example corrected, `argument@consumer-interface@arg-36`; `check` internal, `argument@consumer-interface@arg-35`; the head is kept unchanged |
| `design@knowledge-architect@internals-included-not-exported` | conflicts, check-reversal | new thread `thread@consumer-interface@xtask-reaches-internals` |
| `helper-exported-from-a-published-library` | brings-back, new-argument-needed | argued again with the head above, in slice 2 |
| `rejected@knowledge-architect@narrowing-instead-of-documenting` | brings-back, new-argument-needed | its scope restated in slice 2 |
| `principle@an-operation-in-git-s-terms-is-the-library-s` | conflicts, check-reversal | its clause argued again in slice 2, under `skill@knowledge-architect-design` |
| `design@check@the-facade-publishes-what-a-consumer-needs` | conflicts, with a question on a frontend that is no command line | argued again in slice 2: no goal names a frontend that is no command line, so it leaves the head under the rule; Q1 of the reply to R1 asked about other crates, `argument@consumer-interface@arg-21`, and answers nothing here |
| `design@model@model-facade` | conflicts, check-reversal | its wording rewritten in slice 2 |
| `design@query@a-function-takes-a-configured-manifest` | conflicts, check-reversal | its ground rewritten in slice 2 |
| `design@agent-skills@a-head-is-owed-by-an-entry-test` | conflicts, check-reversal | rewritten in slice 1 |
| `design@agent-skills@code-claims-scope` | conflicts, check-reversal | rewritten in slice 1 |
| `design@agent-skills@dependency-decision-home` | conflicts, check-reversal | "dependent", `argument@consumer-interface@arg-40`; slice 1 |
| `design@agent-skills@losing-alternatives-filter` | conflicts, check-reversal | the fragment of losing alternatives is not edited, `argument@consumer-interface@arg-41`; the head defers to entry test 1 by the same words, so its text is unchanged |
| `design@agent-skills@split-reach-rule` | conflicts, check-reversal | the instruction against shims states that a split's re-export is none, `argument@consumer-interface@arg-39`; slice 1 |
| `design@agent-skills@goal-standard-rules` | conflicts, check-reversal | step 1 keeps questions with an explanation and no binding "must", `argument@consumer-interface@arg-34`, on the owner's R5 point 4; the head stands unchanged |
| `rejected@agent-skills@head-repaired-only-when-touched` | brings-back | the Migration entry names the design-record axis, `argument@consumer-interface@arg-33`; the rejected design stays rejected |
| `no-head-states-which-public-items-a-consumer-may-rely-on`, closed | closes, with a question on the owner's earlier word | closed in the branch that adds this document, by the commit "[knowledge-architect] The issue on which public items a consumer may rely on is closed: the milestone of the consumer interface schedules its work", since this document schedules its work, per `skill@knowledge-architect-planning@spec-or-milestone`; its closing condition, the root head and the versioning rewrite, is slice 2's work, on the owner's R5 point 1, `argument@consumer-interface@arg-31` |
| `issue@knowledge-architect@command-output-is-not-declared-a-contract` | trigger-met | narrowed in the branch that adds this document, its scheduled part pointing here; slice 2's step 8 narrows it to the machine-readable forms once the head exists, `argument@consumer-interface@arg-43` |
| `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` | touches | stays open, narrowed in the branch that adds this document, its scheduled part pointing here; slice 2's step 8 finishes the narrowing once the root head exists, `argument@consumer-interface@arg-43` |
| `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to` | depends-on, with a question on `model` | stays open; `model` internal as a crate, since no goal names an intended consumer of it and a project's build names `knowledge-architect`, per `design@knowledge-architect@the-binary-crate-keeps-the-package-name`; its re-exported types interface at `cli`'s path; `argument@consumer-interface@arg-50`'s measurement is an observation that agrees; slice 2 updates the issue's text on the closed option |
| `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects` | trigger-met | stays open: the full axis is named, on the owner's R5 point 3 |
| `issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head` | trigger-met | stays on its own re-entry point, since the fragment is not edited, `argument@consumer-interface@arg-41` |
| `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it` | trigger-met | the heads slice 2 rewrites are listed for the design-record auditor before the work, per `skill@knowledge-architect-planning@cutting-steps-and-slices`; a bundle it finds gets a conforming step there; the issue stays open |
| `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` | touches, with a question on a frontend that is no command line | no goal names such a frontend, so the question finds no intended consumer; the issue is unchanged but its line 44, which slice 2's step 8 reads |
| `design@model@absent-version-section` | constrains | an internal crate's changelog holds no section for a version with no entry, `argument@consumer-interface@arg-37` |
| `principle@ask-by-reliance` | constrains | the consumer interface head is an ask, `argument@consumer-interface@arg-42` |
| `rejected@agent-skills@head-rules-one-fragment` | constrains | the installed text's names and section slugs are consumer interface, `argument@consumer-interface@arg-35` |

**The heads the work or its harvest will touch without reversing or rewriting them** are listed in
each slice's spec.

## Criteria

### A version and a changelog tell an intended consumer everything moving to it may change for it `##consumer-told-by-version`

Binding, from `goal@every-target-project-can-adopt-it`. Satisfied by
`thread@consumer-interface@changelog-scope-by-interface` with
`thread@consumer-interface@consumer-interface-record`: every change of the consumer interface,
wherever its code lands, is entered in the interface crate the consumer meets it through, and a
change of the installed text in `agent-skills`, the crate that ships that text, per
`design@knowledge-architect@changelog-entries`.

### An agent tells whether an item is in the consumer interface by reading a recorded statement, not by guessing at use `##interface-read-not-guessed`

Binding, from `goal@agents-work-without-drift`. Satisfied by
`thread@consumer-interface@consumer-interface-record` and
`thread@consumer-interface@internal-item-marking`: the heads list it, and the crate-level doc an
agent editing the crate reads states the status.

### Use outside a target project, or where a project does not follow an ask, is admitted and never owed `##outside-use-never-owed`

Binding, from `goal@serves-one-kind-of-project`, whose words name use outside a target project and
use where a project does not follow an ask. Inside a target project that follows every ask, an item
no goal needs is internal by the rule's own argument,
`thread@consumer-interface@consumer-interface-rule`, not by this goal, so no reading of the goal is
taken.

### "Public API" keeps its Rust meaning, so an internal crate's integrated tests still drive its facade `##public-keeps-rust-meaning`

Binding, from `principle@integrated-test-through-public-api`. Satisfied by
`thread@consumer-interface@interface-terms`: "public" keeps Rust's visibility, and the principle's
"a consumer of the project" is argued again in slice 2, step 5, under
`skill@knowledge-architect-design`, so that the one sense "consumer" keeps in the installed text bars
no integrated test of an internal crate; the principle's installed copy changes with it, in that
step, so the two texts never disagree at a merge.

### Marking costs few lines and does not go stale as items are added `##marking-stays-current`

Weighed. Satisfied by `thread@consumer-interface@internal-item-marking`: one line per crate, and
one per internal module of a crate in the consumer interface, and an item added under it inherits
its status.

## New names, in one place

```text
# Terms, defined in the head-entry-tests fragment (slice 1); no coined terms entry in the primer
consumer interface      what a project's goals name an intended consumer for
internal                everything a project exposes outside its consumer interface
dependent               a Component that depends on another (replaces "consumer" in that sense)

# New design heads, each slug naming its decision, checked free with `cargo klarch id` when this
# document was repaired, and checked again at its harvest; the harvest rows map each thread to them
`path@agent-skills@docs/design/what-earns-a-record.md`   slice 1: `design@agent-skills@consumer-interface-argued-from-goals`,
                        `design@agent-skills@consumer-interface-and-internal-terms`, `design@agent-skills@consumer-interface-recorded-in-heads`;
                        each only where an entry test passes:
                        `design@agent-skills@crate-status-line-cites-the-interface-head`,
                        `design@agent-skills@re-exported-item-is-interface-at-the-consumer-s-path`;
                        slice 1, its conforming step: `design@agent-skills@entry-test-1-covers-every-kind-of-interface`,
                        `design@agent-skills@entry-test-2-counts-the-sites-of-one-reason`,
                        `design@agent-skills@entry-test-2-counts-each-instruction-text-as-a-site`,
                        `design@agent-skills@entry-test-3-counts-measured-behaviour`,
                        `design@agent-skills@owner-intent-earns-no-head`; its harvest, where the reading
                        has its own head: `design@agent-skills@entry-test-1-reads-the-consumer-interface`
`path@agent-skills@docs/design/goals.md`   slice 1, its conforming step:
                        `design@agent-skills@interface-kind-is-a-goal-outcome-by-the-purpose-test`
`path@agent-skills@docs/design/reviews.md`   slice 1, its conforming step:
                        `design@agent-skills@code-claims-reads-documentation-completeness`; its
                        harvest: `design@agent-skills@consumer-interface-documentation-completeness-is-reviewed`,
                        `design@agent-skills@documentation-completeness-read-on-the-consumer-interface-alone`
`path@agent-skills@docs/design/development.md`           slice 1, its harvest:
                        `design@agent-skills@documentation-lints-fail-through-the-clippy-gate`;
                        not written, each stated by the development skill alone, so entry test 2
                        fails: `internal-change-keeps-no-shim`, `internal-status-marked-by-scope`
`path@knowledge-architect@docs/design/naming-and-packaging.md`   slice 2: `design@knowledge-architect@this-repository-s-consumer-interface`,
                        `design@knowledge-architect@printed-output-internal-unless-named`
`path@agent-skills@docs/design/what-earns-a-record.md` or the home the harvest's subject judgement gives,
                        slice 1: `design@agent-skills@consumer-scope-met-at-pin-move`; not written, a
                        choice of the work's order that no text applies, so no test passes:
                        `consumer-rule-installed-before-release-procedure`
`path@agent-skills@docs/design/goals.md`   slice 1, not written, each stated by goal-setting alone, so
                        entry test 2 fails: `goal-setting-asks-the-consumer-questions`,
                        `consumer-questions-are-guidance-not-rules`
`path@knowledge-architect@docs/design/components.md`   slice 2, only where step 6 reverses its head:
                        `maintenance-tool-uses-exports`
`path@model@docs/design/the-crate.md`   slice 2, its conforming step: `design@model@public-for-a-dependent-across-a-crate-boundary`,
                        `design@model@model-publishes-its-entity-table-as-is`
`path@agent-skills@docs/design/shipped-set.md`   slice 2: `design@agent-skills@installed-text-is-the-crate-s-consumer-interface`
slice 2, its conforming step, beside the heads they are split out of:
                        `design@knowledge-architect@skill-change-is-a-patch` and `design@knowledge-architect@documentation-lints-on-every-crate`, in
                        versions-and-releases.md and build-and-tests.md of the root;
                        `design@knowledge-architect@a-refused-argument-combination-is-a-domain-type` and
                        `design@knowledge-architect@a-value-alone-is-checked-while-parsing`, in the root's components.md, D3;
                        `design@transcript@show-bounds-by-the-owner-s-typed-text`, in the transcript design home;
                        `design@history@history-prints-text-alone`, in the history design home

# Existing names the work uses
FRAGMENT_HOSTS          `path@agent-skills@src/lib.rs`
knowledge_architect::{Model, Manifest, Finding, Document, FindError, CHECKER_VERSION, MANIFEST_NAME}, ::extension, ::document
                        `path@cli@src/lib.rs`, re-exported from knowledge-architect-check, which defines
                        some and re-exports others from knowledge-architect-model; the whole list is
                        `path@cli@tests/public_paths.rs`
knowledge_architect::extension::{Entry, EntryKind}
                        defined in knowledge-architect-git, re-exported by check's module `extension`
knowledge_architect::component_dir
                        `path@cli@src/lib.rs`, a function of cli's own
knowledge_architect::cli
                        `path@cli@src/lib.rs`, cli's own module, `pub mod cli;`
```

The record thread is `thread@consumer-interface@consumer-interface-record`, the rule thread
`thread@consumer-interface@consumer-interface-rule`, the shim thread
`thread@consumer-interface@internal-change-no-shim` and the marking thread
`thread@consumer-interface@internal-item-marking`. Each harvest row maps its threads to the slugs
its entries take, `#<thread> → <entry slug>`.

## Decided design

The design of the threads both slices build on is here; each other thread's is in the spec of the
slice that builds it: `thread@consumer-interface@head-test-reads-the-interface`,
`thread@consumer-interface@internal-change-no-shim`,
`thread@consumer-interface@consumer-goals-asked-at-goal-setting` and
`thread@consumer-interface@consumer-scope-in-goal-review` in
`spec@consumer-interface@installed-rule`; `thread@consumer-interface@changelog-scope-by-interface`,
`thread@consumer-interface@command-output-scope` and
`thread@consumer-interface@xtask-reaches-internals` in
`spec@consumer-interface@klarch-conformance`.

### The rule: the consumer interface is what the goals name an intended consumer for

`thread@consumer-interface@consumer-interface-rule`, approved on the owner's word in R2.

- **The shape.** An item is in a project's consumer interface only where a goal needs it there, or
  where the goals support an intended consumer of it. Everything else the project exposes is
  internal: it earns no design head by entry test 1, a change to it keeps no compatibility shim,
  and a change to it that no consumer meets owes no changelog entry and no version bump, while one
  a consumer meets is entered in the interface crate the consumer meets it through. An item enters
  the consumer interface when a goal supporting it enters the project.
- **Goals name the consumers and the use, never the items.** A goal stands for a skeleton project,
  and does not change when an item is added or changed, `argument@consumer-interface@arg-20`; a head
  names the items, `thread@consumer-interface@consumer-interface-record`.
- **An item no goal covers is internal.** Where the owner wants it in the consumer interface, the
  route is drafting a goal under `skill@knowledge-architect-goal-setting`, never a head that
  declares it interface on intent alone, since the installed rule "The owner's intent earns no head
  of its own" already says so; the installed text states the route in one place, the head-entry-tests
  fragment, beside that rule, `argument@consumer-interface@arg-25`, and every other text that needs
  it points there.
- **The decisions it carries:**
  - the consumer interface is argued from the goals; nearest rival, semver for every public item,
    with documented exceptions, the shape Rust itself follows, since its own policy declares classes
    of breaking changes allowed in minor releases, `argument@consumer-interface@arg-54`; defeated by
    the rule's own argument: a promise on items no goal needs costs shims, changelog entries and
    heads that no intended consumer reads, the behaviour the work removes,
    `argument@consumer-interface@arg-1`; and by the owner's argument that semver only for
    documented items is more natural for a project that serves a specific purpose and use case,
    while Rust serves many different users, shapes and environments and is very large, so that
    maintaining the documentation of what is public would be the harder method there,
    `argument@consumer-interface@arg-55`, and that per-crate promises cannot be kept in a
    project split into many crates, `argument@consumer-interface@arg-56`; the session's link to the rule: a project of a specific
    purpose is one whose goals name its consumers and their use; a published crate that disclaims its API,
    `argument@consumer-interface@arg-11`, is a precedent of wording; `goal@serves-one-kind-of-project`
    covers use outside a target project alone, so it is no ground here, whatever
    `argument@consumer-interface@arg-11` said;
  - goals never list items: no new decision, since
    `design@agent-skills@goal-outcome-survives-empty-skeleton` already rules that a goal names no
    part whose existence comes from a design choice, on the argument the owner gave again in R2,
    `argument@consumer-interface@arg-20`; the harvest cites that head and restates nothing;
  - an item no goal covers goes to goal-setting: no new decision, since it follows from the
    installed rule that the owner's intent earns no head of its own,
    `argument@consumer-interface@arg-25`.

### The record: heads list the interface, and a status line marks each crate

`thread@consumer-interface@consumer-interface-record`, approved on the owner's word in R2, with the
corrections of `argument@consumer-interface@arg-35` and `argument@consumer-interface@arg-50`.

- **The root's design home holds one head** listing the Components, and for a Rust project the
  crates, in the consumer interface, each argued from the goals; a goal is drafted where a
  Component the owner wants in has none, `argument@consumer-interface@arg-31`.
- **A Component holds a head saying which part of it is consumer interface**, where not all of it
  is. A ruling by scope, such as "every item of this module", is admitted.
- **Each crate's crate-level doc carries one line stating its status**, citing the head, since the
  crate-level doc is what an agent editing the crate reads, `argument@consumer-interface@arg-13`: a
  crate in the consumer interface says it is part of the consumer interface, and an internal crate
  carries the internal wording. How a line is placed and worded is
  `thread@consumer-interface@internal-item-marking`.
- **It is an ask of every target project**, per `principle@ask-by-reliance`, since the installed
  rule relies on goals that name the consumers and on a head that lists the interface, with no other
  mode shipped: it is listed where the setup skill lists the asks, and read at adoption and at each
  pin move, per `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`,
  `argument@consumer-interface@arg-42`. Slice 1 states it, and its harvest writes the agent-skills
  head that states the ask, as the principle requires of the head that creates the reliance.
- **A re-exported item is consumer interface at the path the consumer uses, with every method a
  consumer can call on it there**, whatever crate holds the method's code, except, on a type that is no
  trait object and dereferences to none, the methods of a trait only an internal crate makes
  nameable, `argument@consumer-interface@arg-50`, as
  `design@agent-skills@re-exported-item-is-interface-at-the-consumer-s-path` says. The position
  first read "with every public method of its type"; a measurement corrected it, a method of a
  trait, called on a value of a re-exported type that is no trait object and dereferences to none,
  being callable only where the trait is in scope, so such a method of a trait only an internal
  crate makes nameable is out of a consumer's reach, and the session applied the correction, per
  `primer@owner-word-premise`. A narrower ruling on part of a re-exported type is a later decision,
  outside the work.
- **The installed text's skill names, agent names and section slugs**, which a project's own text
  cites, are part of this repository's consumer interface, `argument@consumer-interface@arg-35`.
- **This repository's list**, which slice 2's root head argues from the goals: the consumer interface crates are
  `knowledge-architect` (cli: every command and option, the manifest, the output a head names, and
  the library at `knowledge_architect::…`, its root and its modules `extension`, `document` and
  `cli`), `knowledge-architect-testing`, `knowledge-architect-gates` and
  `knowledge-architect-mutate`, with the installed text's names above. Internal: `check`, `model`,
  `git`, `cargo-reader`, `query`, `transcript`, `worktree-pool`, `create`, `history`, and `agent-skills` as a
  library, though the text it installs is consumer interface, entered in its own changelog, per
  `design@knowledge-architect@changelog-entries`. The mapping is in
  `spec@consumer-interface@klarch-conformance`, "Mapping tables". An internal status is argued from
  the goals, as no goal naming an intended consumer of the crate, and for `check`, `model` and
  `git`, whose items `cli` and `testing` re-export, also
  from `design@knowledge-architect@the-binary-crate-keeps-the-package-name`, under which a project's
  build names `knowledge-architect` and no crate of the checks; what the adopting projects depend on,
  `argument@consumer-interface@arg-8`, is an observation that agrees, never a premise, since
  `goal@serves-one-kind-of-project` rules out narrowing what knowledge-architect covers on what the
  projects that exist today need.
- **The decisions it carries:**
  - heads record the interface, and the head that records it states the ask, per
    `principle@ask-by-reliance`; nearest rival, a manifest key declaring a Component internal, with
    a check refusing a changelog entry in it; it is a checker feature for every project, ranked below
    heads alone while no leak is observed, which no goal ranks: the session's ranking, `argument@consumer-interface@arg-13`; its question stays
    open, in the `deferred` issue slice 2's harvest opens;
  - a status line in the crate-level doc; rival, the heads alone, which an agent editing a crate
    does not read, `argument@consumer-interface@arg-13`;
  - re-exported items are interface at the consumer's path; rival, `model` as a consumer interface
    crate; defeated because no goal names an intended consumer of `model` as a crate: an extension
    is written against `knowledge_architect::…`, the package a project's build names, per
    `design@knowledge-architect@the-binary-crate-keeps-the-package-name`; that thaum's `Cargo.toml`
    files name no such crate, `argument@consumer-interface@arg-50`, agrees, as an observation;
  - the consumer interface head is an ask; rival, a mode shipped for a project without it, of which
    none exists, `argument@consumer-interface@arg-42`.

### The marking: by scope, at crate or module level

`thread@consumer-interface@internal-item-marking`, approved on the owner's word in R2.

- **Each crate carries one status line, in its crate-level doc**: a crate in the consumer interface
  says it is part of the consumer interface, citing the head, and an internal crate carries the
  internal wording below. An internal module inside a crate that is consumer interface carries the
  internal wording once, in the module's doc. An item's doc comment carries it only as an exception
  inside an interface module. An item added under a marked scope inherits its status.
- **The wording follows the Rust prior art** of a published crate that disclaims its API: the crate
  serves the project's own crates, is not intended for use outside the project, and its API, except
  an item a crate in the consumer interface re-exports, may change in any release with no entry in
  its changelog, as `design@agent-skills@crate-status-line-cites-the-interface-head` has the
  installed rule word it. The exception names no item: which re-exported items are interface rests
  on the reviews and on the heads listing the consumer interface, for now, on the owner's ruling
  given while the branch of the documentation-lint ask, PR #118, was under work, before slice 2
  began; `issue@agent-skills@re-exported-interface-items-are-hard-to-see-from-the-defining-crate` stays
  open on it. An illustration of a shape, not authority:

  ```rust
  //! Internal: knowledge-architect's own crates use this library, and it is not intended for use
  //! outside knowledge-architect. Its API, except an item a crate in the consumer interface
  //! re-exports, may change in any release, with no entry in its changelog, per
  //! `design@knowledge-architect@<the consumer interface head>`.
  ```

  and, for a crate in the consumer interface:

  ```rust
  //! Part of knowledge-architect's consumer interface, per
  //! `design@knowledge-architect@<the consumer interface head>`.
  ```

- **An internal crate's crates.io page says what the crate is, in words, citing nothing**: a crate
  of knowledge-architect's own tools, which `design@knowledge-architect@crates-io-page-file` admits
  as what the crate is; it is citation-free at the level `all`, `argument@consumer-interface@arg-35`.
  That it is not intended for use outside those tools, and that its API may change with no changelog
  entry, state what a user may rely on, so they stay in the crate-level doc alone, since the page
  restates no contract.
- **`#[doc(hidden)]` is not used**, per `rejected@check@doc-hidden-test-items`.
- **The decisions it carries:** marking by scope; nearest rival, a sentence on every item, the
  owner's R1 proposal; defeated because an item added without the sentence reads as interface, the
  reverse of the default, `argument@consumer-interface@arg-14`.

### The terms

`thread@consumer-interface@interface-terms`, approved on the owner's word in R2.

- **"Consumer interface"** names what a project's goals name an intended consumer for: items,
  commands, options, manifest keys, file formats, document grammars, and the output a head names.
  **"Internal"** names the rest. **"Public"** keeps its Rust meaning of visibility, so
  the "public API" of `principle@integrated-test-through-public-api` is unchanged: an internal
  crate's integrated tests still drive its public API.
- **The term is defined in the head-entry-tests fragment**, which the primer delivers, so every
  session holds it; the primer's coined terms gain no entry, per
  `design@agent-skills@term-defined-at-first-load`, `argument@consumer-interface@arg-40`.
- **"Consumer" keeps one sense in the installed text**: an intended consumer. A passage that calls a
  depending Component "a consumer" says "dependent". The installed copy of
  `principle@integrated-test-through-public-api` follows the principle as slice 2, step 5, argues it
  again.
- **The decisions it carries:** "consumer interface" and "internal"; nearest rivals,
  external/internal and stable/unstable, which the owner doubted in R1, "unstable" implying the item
  will stabilize, `argument@consumer-interface@arg-5`, "external" being also, by the session's
  argument at the assembly, which the discussion did not make, ambiguous with an external crate;
  "supported", which suggests a support service; "contract", already the word for a function's
  caller obligations and a README's contract, `argument@consumer-interface@arg-15`. The term defined
  in the head-entry-tests fragment, with no coined terms entry: no new decision, a member of
  `design@agent-skills@term-defined-at-first-load`, which the fragment the primer delivers meets;
  rival, a coined terms entry in the primer, `argument@consumer-interface@arg-40`. A depending
  Component is "a dependent"; rival, "consumer" kept in both senses, which
  `design@agent-skills@term-defined-at-first-load` asks to keep apart,
  `argument@consumer-interface@arg-40`; recorded in the rewritten
  `design@agent-skills@dependency-decision-home`.

### The scope: installed now for every target project; the release procedure later

`thread@consumer-interface@installed-or-local-scope`, approved on the owner's word in R2.

- **The core rule ships in the installed text now**: the definition, entry test 1, the record and
  the marking, the instruction against shims, the code-claims reviewer's check, goal-setting's
  questions, the ask, and the Migration entries. It acts through text already installed,
  `argument@consumer-interface@arg-10`.
- **The changelog and version-bump consequences are this repository's own policy**, slice 2's. A
  release and changelog procedure shipped to target projects is later work, on the owner's word in
  R2, `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`; it would
  carry generic steps, the versioning and publishing policy staying with each project, per
  `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`.
- **The decision it carries:** the rule now, the procedure later; rival, waiting for a shipped
  release procedure, the owner's R1 hesitation; defeated because the core rule acts through text
  already installed and nothing in it waits on the procedure, `argument@consumer-interface@arg-10`.

## Mapping tables

The work's total functions are in `spec@consumer-interface@klarch-conformance`: each crate of this
repository to its status, and each kind of change to the changelog it is entered in. Slice 1 needs
none.

## Losing alternatives

- **Semver for every public item, with documented exceptions**, Rust's shape, whose RFC 1105 and
  RFC 1122 declare classes of breaking changes allowed in minor releases,
  `argument@consumer-interface@arg-54`, against this milestone's semver only for documented items,
  everything else internal: lost to `thread@consumer-interface@consumer-interface-rule` on the
  rule's own argument, a promise on items no goal needs costing shims, entries and heads no intended
  consumer reads, `argument@consumer-interface@arg-1`; and on the owner's argument that the second
  is more natural for a project that serves a specific purpose and use case, while for Rust, very
  large and serving many different users, shapes and environments, maintaining the documentation of
  what is public would be the harder method, `argument@consumer-interface@arg-55`; and on the
  owner's argument that per-crate promises cannot be kept in a project split into many crates,
  `argument@consumer-interface@arg-56`. A
  published crate that disclaims its API, `argument@consumer-interface@arg-11`, is a precedent of
  wording.
- **Items listed in goals**: lost to `thread@consumer-interface@consumer-interface-rule`; goals stand
  for a skeleton project and do not change when items change, `argument@consumer-interface@arg-20`.
- **The item-by-item opt-in, binding once documented as more stable**, the owner's earlier word in
  the issue on the same question: superseded by the owner's newer word, R5 point 1, under
  `thread@consumer-interface@consumer-interface-record`, `argument@consumer-interface@arg-31`.
- **A manifest key declaring a Component internal, with a check refusing a changelog entry in it**:
  lost to `thread@consumer-interface@consumer-interface-record`; a checker feature for every
  project, ranked below heads alone while no leak is observed, `argument@consumer-interface@arg-13`.
  Its question stays open, so it stays in the plan and in the `deferred` issue slice 2's harvest
  opens, per `design@agent-skills@losing-shape-test`.
- **A sentence on every internal item**: lost to `thread@consumer-interface@internal-item-marking`;
  an item added without it reads as interface, `argument@consumer-interface@arg-14`.
- **`#[doc(hidden)]`**: lost to `thread@consumer-interface@internal-item-marking`, per
  `rejected@check@doc-hidden-test-items`.
- **The terms external/internal, stable/unstable, "supported" and "contract"**: lost to
  `thread@consumer-interface@interface-terms`, `argument@consumer-interface@arg-5` and
  `argument@consumer-interface@arg-15`.
- **A coined terms entry in the primer for the term**: lost to
  `thread@consumer-interface@interface-terms`; the fragment the primer delivers defines it,
  `argument@consumer-interface@arg-40`.
- **`model` as a consumer interface crate**: lost to
  `thread@consumer-interface@consumer-interface-record`; no goal names an intended consumer of
  `model` as a crate, and a project's build names `knowledge-architect`, per
  `design@knowledge-architect@the-binary-crate-keeps-the-package-name`; that no consumer's
  `Cargo.toml` names it, `argument@consumer-interface@arg-50`, is an observation that agrees.
- **Waiting for a shipped release and changelog procedure before installing the rule**: lost to
  `thread@consumer-interface@installed-or-local-scope`, `argument@consumer-interface@arg-10`.
- The losing alternatives of the threads one slice builds are in that slice's spec.

Each alternative above is judged by the recording tests of
`skill@knowledge-architect-decision-recording` for a `rejected` entry at the harvest of the slice
named in the milestone's harvest row below.

## Readings

The work reads no external specification the project implements. The Rust prior art of
`argument@consumer-interface@arg-11` is a precedent of wording, not a specification: the README of
the crate `find-msvc-tools`, read in the local cargo registry. Rust's RFC 1105 and RFC 1122, quoted
in `argument@consumer-interface@arg-54` with their URLs, are read as statements of Rust's own
compatibility policy, the documented exceptions of the nearest rival of the rule; the project
implements neither.

## Premortem

The design shipped and failed; the causes the reply to R4 named, `argument@consumer-interface@arg-48`:

1. **An item a real consumer relied on was marked internal and changed with no entry**, such as a
   printed line thaum parses. Stresses `thread@consumer-interface@consumer-interface-rule` and
   `thread@consumer-interface@command-output-scope`. A consumer reports it as a request, so it is
   not silent. Verdict: named as a cause for slice 2's harvest to judge as a tripwire, probably
   none.
2. **Goals too thin to scope the interface, so agents still argue it too wide.** Stresses
   `thread@consumer-interface@consumer-scope-in-goal-review`: rival B coming back. Verdict: named as
   a cause for slice 1's harvest to judge as a tripwire; what would bring B back is a consumer
   interface argued on a goal set too thin to support it, found after it passed the work that wrote
   it, `argument@consumer-interface@arg-28`.
3. **Agents keep shims anyway, because the instruction is never loaded**: it lives in the
   development skill, and `issue@agent-config@a-rust-edit-inside-another-task-is-made-without-the-development-skills`
   records Rust edits made without that skill. Stresses
   `thread@consumer-interface@internal-change-no-shim`. Verdict: named as a cause for slice 1's
   harvest to judge as a tripwire.
4. **"Consumer" read in its old sense somewhere.** Stresses
   `thread@consumer-interface@interface-terms`. Verdict: a claim of slice 1's step on the terms, a
   search over the installed text read site by site.
5. **An internal change that alters a verdict gets no entry.** Stresses
   `thread@consumer-interface@changelog-scope-by-interface`. Verdict: converted into a clause of the
   design, an internal change a consumer meets is entered in the interface crate,
   `argument@consumer-interface@arg-38`.

## Acceptance criteria

None admitted. None of the five causes is both silent and checkable only on the built code,
`argument@consumer-interface@arg-48`.

## Implementation sequence

Each slice is one branch and one pull request, merged before the next begins.

1. [Slice 1: the rule in the installed text](harvested/installed-rule/README.md):
   the definition and entry test 1 in the head-entry-tests fragment, "dependent" where a passage
   means a depending
   Component, the code-claims reviewer's check, the route of an item no
   goal covers in the head-entry-tests fragment, the record in the decision-recording skill,
   pointing to that route, the marking and the instruction
   against shims in the development skill, goal-setting's step 1, the ask in the setup skill, and
   the two Migration entries; it carries `thread@consumer-interface@head-test-reads-the-interface`,
   `thread@consumer-interface@internal-change-no-shim`,
   `thread@consumer-interface@consumer-goals-asked-at-goal-setting` and
   `thread@consumer-interface@consumer-scope-in-goal-review`. Fails alone on: an installed text
   that still reads "consumer" or "others consume" in the old sense, or a host of the fragment that
   no longer reads whole.
2. [Slice 2: this repository's conformance](harvested/klarch-conformance/README.md): the root head listing
   the consumer interface, the versioning and changelog heads rewritten to it, the status line of
   every crate, the heads argued again, `thread@consumer-interface@xtask-reaches-internals`
   among them, and the four issues; it carries
   `thread@consumer-interface@changelog-scope-by-interface`,
   `thread@consumer-interface@command-output-scope` and
   `thread@consumer-interface@xtask-reaches-internals`. Fails alone on: a head of this repository
   still arguing from an outside consumer of an internal crate, or a changelog rule that still
   sends an entry to an internal crate for a change no consumer meets.

## Order rationale

- Slice 1 before slice 2: slice 2 applies the rule slice 1 installs, its root head is the ask slice 1
  states, and its re-arguments read the rewritten entry test 1; the size of those re-arguments
  warrants a branch of its own, `argument@consumer-interface@arg-46`.

## Defaults awaiting the owner

Every default the discussion put to the owner was ruled before the convergence, in R2 to R5. The
assembly, its reviews, and the audits, the work and the reviews of the slices found more, D1 to D13:

- **D1**, ruled. Bears on `thread@consumer-interface@head-test-reads-the-interface`.
  The narrowed entry test 1 changes a rule every recorded head and every `rejected` entry that cites
  test 1 must meet, and slice 1's Migration entry asks every project for a pass of the design-record
  axis at its pin move, on the owner's R5 point 3. This repository pins the checker as `"self"`, so
  it meets no pin move, and its record holds entries that earned their place by test 1 on an
  interface between crates now internal. **The list**, the one home of it, which slice 1's harvest
  adds to the issue below: of the `rejected` entries whose body says "It would change an interface
  others consume" or its like, found by the command below, run at the repository's root, those
  whose interface is one between crates now internal:

  ```sh
  perl -0ne 'while(/^### .*?\x60##([a-z0-9-]+)\x60\n(.*?)(?=^### |\z)/gms){my ($s,$b)=($1,$2);
    $b=~s/\s+/ /g; print "$ARGV $s\n" if $b=~/interface\s+others\s+consume/i}' \
    docs/rejected.md crates/*/docs/rejected.md
  ```

  - `rejected@knowledge-architect@model-inside-the-checker`, between `model` and `check`;
  - `rejected@knowledge-architect@single-crate`, the binary's crate and the crates of the commands
    it depends on, all internal but `cli`;
  - `rejected@model@cause-words-in-the-lints`, `rejected@model@ignore-batch-in-the-checks` and
    `rejected@model@path-spelling-in-git`, between `model`, `check` and `git`;
  - `rejected@cli@each-crate-parses-its-commands`, the domain crates' parsing types.

  The search's other hits stay off the list, since their interface is consumer interface under the
  rule: `rejected@gates@cross-clippy-in-one-list-alone` and
  `rejected@gates@cross-clippy-in-the-recommended-list`, the gates library and its list;
  `rejected@agent-skills@checker-model-printed-by-binary`, a command line;
  `rejected@model@contribution-as-a-trait`, the trait an extension implements; and
  `rejected@model@plans-on-the-directory-shape`, a shape a project declares in its manifest. The
  same search over the design homes, the phrase widened to "entry test 1" and "by test 1":

  ```sh
  perl -0ne 'while(/^### .*?\x60##([a-z0-9-]+)\x60\n(.*?)(?=^### |\z)/gms){my ($s,$b)=($1,$2);
    $b=~s/\s+/ /g; print "$ARGV $s\n" if $b=~/interface\s+others\s+consume|entry\s+test\s+1\b|by\s+test\s+1\b/i}' \
    docs/design/*.md crates/*/docs/design.md crates/*/docs/design/*.md
  ```

  returns four heads: `design@agent-skills@goal-outcome-survives-empty-skeleton`, which slice 1
  touches, `design@agent-skills@code-claims-scope` and
  `design@agent-skills@a-head-is-owed-by-an-entry-test`, which slice 1 rewrites, and
  `design@agent-skills@losing-alternatives-filter`, which slice 1 reads and does not change. Each
  is a head of the installed rule itself, which names test 1 because it states or applies the
  rule, not because test 1 admitted it, so none goes on the list. No other head of this repository
  states which entry test admitted it, and the pass of the design-record axis reads every head. The discussion did not rule whether this repository runs that pass. **Default**: once
  slice 2 has merged, a branch of its own runs the design-record axis over this repository, as
  `skill@knowledge-architect-setup@moving-the-pin` runs a Migration entry's section in a project;
  it is outside this milestone's slices, so nothing in them waits on it. The rivals: no pass, the
  entries judged when a later change touches them, which
  `rejected@agent-skills@head-repaired-only-when-touched` refuses; or the pass inside slice 2, which
  widens a slice whose re-arguments already warrant a branch of their own,
  `argument@consumer-interface@arg-46`. **Ruling**: the owner ruled, after the assembly, that the
  pass joins the one already due, `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`:
  slice 1's harvest adds to that issue the entries this pass must judge under the narrowed test 1,
  and no branch is opened by this milestone for it.
- **D2**, ruled. Bears on `thread@consumer-interface@internal-change-no-shim`. Whether the real-use
  evidence for the instruction against shims, per `design@agent-skills@behaviour-additions-need-real-use`
  and `goal@the-workflow-improves-through-real-use`, includes sessions in target projects, since the
  Python projects `argument@consumer-interface@arg-1` cites are no target projects. **Default**:
  yes, as the owner's report in R1 that the klarch workflow already reduces most of this behaviour
  but does not remove all of it, recorded in `argument@consumer-interface@arg-1` and in the planned
  `%%` line. **Ruling**: the owner reported, after the assembly, that in sessions in target projects
  of knowledge-architect they regularly had to stop agents from building shims and backward
  compatibility for interfaces used only internally, `argument@consumer-interface@arg-53`; slice 1's
  step on the instruction against shims names that report as its evidence.

The design audit of slice 2 found five more, each a conforming edit of a head step 1 of
`spec@consumer-interface@klarch-conformance` carries, so each bears on no thread. The owner ruled
the five after that audit: D3, D4 and D5 to their defaults, and, for D6 and D7, that the owner took
the tasks in.

- **D3**, ruled to its default. Statements 2 and 4 of `design@cli@command-parsing-home`, after step
  1's split the heads `design@knowledge-architect@a-refused-argument-combination-is-a-domain-type` and
  `design@knowledge-architect@a-value-alone-is-checked-while-parsing`, bind how the code of `cli` and of each domain crate
  whose command it parses is written, so point 3 of
  `skill@knowledge-architect-decision-recording@owning-component` may place them in the root's
  design home, where point 4 would keep them in `cli`. **Default**: they move to the root design
  subdocument components.md.
- **D4**, ruled to its default. `design@knowledge-architect@cause-text-by-fragment-unless-absence` binds tests in
  `check`, `query` and `testing`, so point 3 may place it in the root. **Default**: it moves, with its
  slug, to the root design subdocument build-and-tests.md.
- **D5**, ruled to its default. The paragraph of `design@query@occasion-shaped-output` on removing
  the previous run's files and writing all-or-nothing answers another question than the head's and
  passes no entry test, one site holding it, whose doc comments in the query crate's
  src/worklist/judge.rs state it. **Default**: the paragraph is removed, those comments staying its
  home, and `two-query-heads-may-each-bundle-a-second-decision` closes with it.
- **D6**, ruled: the owner took the task in. `design@query@worklist-writes-and-verifies-the-reports`
  cites `goal@tasks-a-tool-does-better-are-the-tool-s`, which provides a tool only once the owner
  has taken the task in, and records no take-in of the record search's tasks the command does.
  **Default**: the take-in recorded "on the owner's word". **Ruling**: the owner took the record
  search's tasks in; step 1 records the take-in "on the owner's word".
- **D7**, ruled: the owner took the task in. The same for the transcript commands' tasks, in
  `design@transcript@transcript-query-verbs`. **Default**: as D6. **Ruling**: the owner took the
  transcript commands' tasks in; step 1 records the take-in "on the owner's word" there, and in
  `design@transcript@transcript-command-reads-any-project`, whose ground the same take-in repairs, as
  `the-transcript-head-grounds-the-tool-on-the-workflow-s-ask` asks.

The steps of slice 2 sent four more points to `skill@knowledge-architect-design`, which the owner
ruled on the session's defaults, on the bounded path, each recorded in the message of the commit
that writes it:

- **D8**, ruled to its default. `design@knowledge-architect@documentation-lints-on-every-crate`,
  whose argument against the documentation lints on the crates the setup's ask covers alone rested on
  the root holding no head that lists the crates of the consumer interface, is argued again once
  `design@knowledge-architect@this-repository-s-consumer-interface` lists them. **Default**: the lints
  stay on every crate. **Ruling**: the default, on the owner's argument that documentation serves
  internal items too, recorded on its merits.
- **D9**, ruled to its default. The clause of `principle@an-operation-in-git-s-terms-is-the-library-s`
  that a function stays public whether or not a crate of the workspace calls it, which step 5 of
  `spec@consumer-interface@klarch-conformance` sends to the design skill. **Default**: the clause is
  removed, the principle's rule deciding where an operation lives and not its visibility, and
  `rejected@knowledge-architect@narrowing-instead-of-documenting`, its scope restated by item, stays
  cited by the head that decides narrowing for the items of the consumer interface. **Ruling**: the
  default, on the owner's argument that, `git` being internal, a change of a function's visibility
  on a need meets no consumer.
- **D10**, ruled to its default. The wording of `principle@integrated-test-through-public-api` that
  an integrated test uses what a consumer could use, which under the coined sense would bar an
  integrated test of an internal crate. **Default**: the dependent sense, the public API of the
  crate the test drives, as a dependent would, in the principle and in its installed copies, with an
  `agent-skills` changelog entry; "benefits its consumers" stays. **Ruling**: the default.
- **D11**, ruled to its default. `design@knowledge-architect@internals-included-not-exported` and
  `helper-exported-from-a-published-library`, whose ground, an export
  joining the library API of a published crate, falls for the internal `agent-skills` and
  `transcript`. **Default**: the includes stay, the head and the entry rewritten on the ground that
  remains, nothing public for a dependent outside its facade's purpose, and on the code-split
  scout's fact that an export from the agent-skills library would move again at the split
  `issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills` expects; no
  code changes. **Ruling**: the default.
- **D12**, ruled to its default. Bears on `thread@consumer-interface@xtask-reaches-internals`.
  `helper-exported-from-a-published-library`, rewritten under D11, meets no recording test of
  `skill@knowledge-architect-decision-recording@losing-alternatives` once both libraries are
  internal: no interface others consume, no external specification, a reason any reader rebuilds,
  and no doubt stated. An entry leaves the `rejected` home on the owner's ruling that it fails every
  test. **Default**: the entry leaves, and
  `design@knowledge-architect@internals-included-not-exported` keeps its argument against the
  export; built by the review's repairs of slice 2. **Ruling**: the default.
- **D13**, ruled to its default. Bears on `thread@consumer-interface@command-output-scope`.
  `json-output`, history's JSON output, meets no recording test once
  `design@knowledge-architect@printed-output-internal-unless-named` names none of history's output:
  that fact is derived inside the project. **Default**: the entry leaves, and
  `design@history@history-prints-text-alone` keeps the reason, a second form of the same lines no
  reader asks for; built by the review's repairs of slice 2. **Ruling**: the default.

## Harvest

- **This document's own row**, at the commit that deletes it after slice 2's harvest: each later
  consequence below is in the issue entry of the later work it names; premortem causes 1 to 3 are
  judged by then at the harvests their verdicts name, cause 4 is slice 1's claim C2 and cause 5 a
  clause of slice 2's decided design, neither owing a harvest; the two additions of "How the work
  is done" leave with it; D1's outcome, the entries added to
  `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`, is in that issue.
- **The losing alternatives of this document**, each judged by the recording tests of
  `skill@knowledge-architect-decision-recording` for a `rejected` entry, landing in the `rejected`
  home of the Component of the head that cites it, or nowhere where it meets no test:
  - at slice 1's harvest: semver for every public item with documented exceptions, items listed in goals, the terms external/internal,
    stable/unstable, "supported" and "contract", a coined terms entry in the primer, waiting for a
    shipped release procedure, the item-by-item opt-in, a sentence on every internal item and
    `#[doc(hidden)]`;
  - at slice 2's harvest: `model` as a consumer interface crate; and the manifest key with a check,
    which stays in the issue that harvest opens while its question is open, per
    `design@agent-skills@losing-shape-test`.
- Each slice's row is in its spec.

## Later consequences

- **A release and changelog procedure shipped to target projects**,
  `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`, which slice 1's
  harvest updates: its changelog steps read the consumer interface each project records, and the
  versioning and publishing policy stays with each project, per
  `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`.
- **The agent bundler's goal**, which the owner will draft: part of the bundler then enters this
  repository's consumer interface, and slice 2's root head gains it,
  `issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`.
- **The machine-readable forms of command output**,
  `issue@knowledge-architect@command-output-is-not-declared-a-contract` as slice 2 narrows it.
- **A narrower view of a re-exported type**,
  `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to`.
- **A check refusing a changelog entry in an internal crate**: its question stays open, in
  `issue@check@a-manifest-key-could-declare-a-component-internal-and-refuse-its-changelog-entries`,
  which slice 2's harvest opens, whose trigger is the design discussion of
  `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`, which decides
  what a shipped changelog procedure checks.
- **An audit pass that reads only the entries a rule change affects**,
  `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects`.
