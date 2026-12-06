# The consumer interface: what a project's intended consumers use is argued from its goals and recorded in heads, and everything else is internal

## Status and audience

This milestone document is the plan of the work that defines a project's **consumer interface**:
the part of what a project exposes that its goals name an intended consumer for. Everything else is
**internal**: it earns no changelog entry, no version bump, no design head by entry test 1, and no
compatibility shim. The first slice puts the rule into the installed text, for every target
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
  waits. No default awaits the owner: D1 of "Defaults awaiting the owner" is ruled.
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
included, since this document cites each thread from its implementation sequence or its premortem,
per `skill@knowledge-architect-planning@spec-contents`; no slice has a `deliberation.md`. The
generated lines of the discussion's record search are [the discussion's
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
| a crate-level doc | the `//!` lines at the top of a crate's src/lib.rs, which docs.rs renders |
| a crates.io page | a crate's CRATES-IO.md, per `design@knowledge-architect@crates-io-page-file`; every one is citation-free at the level `all` of `[walk.citation-free]` in knowledge-architect.toml |
| the adopting projects | rootpoint, ventus and thaum, checkouts beside this repository on the owner's machine |
| the three issues | `issue@knowledge-architect@no-head-states-which-public-items-a-consumer-may-rely-on`, `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` and `issue@knowledge-architect@command-output-is-not-declared-a-contract` |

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
  review skill's table of axes, the code-claims row, "each public item a changed public interface
  adds or changes". the fragment of the owning Component, line 10, calls a depending Component "a consumer
  of its interface". `skill@knowledge-architect-component-creation`, line 44 of its source, counts
  "the consumers outside it that the project's record names". The installed text says nothing of
  semver, deprecation or backward compatibility: a search of the installed text's source for
  "semver", "deprecat" and "backward" returns nothing. (Measured with
  `grep -rniE "semver|deprecat|backward" crates/agent-skills/content crates/agent-skills/fragments crates/agent-skills/snippets`.)
- **The behaviour, reported by the owner from real sessions**, here and in Python projects,
  `argument@consumer-interface@arg-1`: agents keep compatibility shims, deprecated aliases and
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
  `argument@consumer-interface@arg-50`.

**Outside the work:**

- **A release and changelog procedure shipped to target projects**: later, on the owner's word in
  R2, under `goal@generic-tools-and-procedures-are-shipped`;
  `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project` holds it
  (`thread@consumer-interface@installed-or-local-scope`).
- **Which command data gets a machine-readable form or a library function**: stays with
  `issue@knowledge-architect@command-output-is-not-declared-a-contract`, which slice 2 narrows to
  that question (`thread@consumer-interface@command-output-scope`).
- **The agent bundler's goal**: a later goal of the owner; the bundler's items enter the consumer
  interface when it does, `argument@consumer-interface@arg-21`.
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
  not built; see "Losing alternatives".

## What is already decided

**The design rests on**, and does not argue again:

- the goals: `goal@serves-one-kind-of-project`, whose "That is admitted and never owed" makes use
  outside the intended scope no obligation; `goal@every-target-project-can-adopt-it`, which a
  version and its changelog serve; `goal@agents-work-without-drift`;
  `goal@generic-tools-and-procedures-are-shipped`; `goal@projects-add-their-own-checks`;
- the principles: `principle@integrated-test-through-public-api`, whose "public API" keeps its
  Rust meaning; `principle@ask-by-reliance`;
  `principle@installed-text-works-with-what-an-installing-project-holds`;
- the heads of the installed text's record: `design@agent-skills@behaviour-additions-need-real-use`,
  which the owner's report meets, `argument@consumer-interface@arg-29`;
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

**The decisions the work reverses or rewrites**, each with the texts its change repairs and the
slice that judges or updates each, are listed in each slice's spec: the installed text's in
`spec@consumer-interface@installed-rule`, this repository's in
`spec@consumer-interface@klarch-conformance`. In short:

| decision | change | slice |
| --- | --- | --- |
| `design@agent-skills@a-head-is-owed-by-an-entry-test` | test 1 restated over the consumer interface | 1 |
| `design@agent-skills@code-claims-scope` | the reviewer's check reads the consumer interface | 1 |
| `design@agent-skills@dependency-decision-home` | "a consumer of its interface" becomes "a dependent" | 1 |
| `design@knowledge-architect@versioning-policy` | the table classes what the consumer interface does | 2 |
| `design@knowledge-architect@changelog-entries` | entries only for changes of the consumer interface | 2 |
| `design@knowledge-architect@entry-owning-component` | its rule kept, its examples moved to the interface crates | 2 |
| `design@knowledge-architect@changelog-per-published-crate` | argued again: its reader of one crate's package | 2 |
| `design@knowledge-architect@facade-role-modules-per-kind-of-use` | argued again: `check` internal, `testing` left out | 2 |
| `design@check@the-facade-publishes-what-a-consumer-needs` | argued again: no goal names a frontend that is no command line, `create` internal | 2 |
| `design@model@model-facade` | its wording on what makes an item public | 2 |
| `design@query@a-function-takes-a-configured-manifest` | its ground re-pointed from an undrafted intent to the root head | 2 |
| `principle@an-operation-in-git-s-terms-is-the-library-s` | its clause "a function stays public whether or not a crate of the workspace calls it" | 2 |
| `rejected@knowledge-architect@narrowing-instead-of-documenting` | its scope restated: `git` falls outside it | 2 |
| `design@knowledge-architect@internals-included-not-exported` | argued again, reversed if its ground falls | 2 |
| `rejected@knowledge-architect@helper-exported-from-a-published-library` | argued again with the head above | 2 |

**The verdicts of the discussion's record search whose outcome changed the design, a thread or the
work**, with that outcome; the other verdicts are [the discussion's search](search/discussion-1.txt):

| entry | verdict | outcome |
| --- | --- | --- |
| `design@knowledge-architect@versioning-policy` | conflicts, check-reversal | rewritten in slice 2 |
| `design@knowledge-architect@changelog-entries` | conflicts, check-reversal, with a question on which section a Migration entry names | rewritten in slice 2; the question is answered by the owner's R5 point 3: the entry names the design-record axis, so the head's rule on a Migration entry stands |
| `design@knowledge-architect@entry-owning-component` | conflicts, check-reversal | its rule kept, `argument@consumer-interface@arg-38`; its examples rewritten in slice 2 |
| `design@knowledge-architect@changelog-per-published-crate` | conflicts, check-reversal | argued again in slice 2 |
| `design@knowledge-architect@the-binary-crate-keeps-the-package-name` | conflicts | the session's example corrected, `argument@consumer-interface@arg-36`; `check` internal, `argument@consumer-interface@arg-35`; the head is kept unchanged |
| `design@knowledge-architect@internals-included-not-exported` | conflicts, check-reversal | new thread `thread@consumer-interface@xtask-reaches-internals` |
| `rejected@knowledge-architect@helper-exported-from-a-published-library` | brings-back, new-argument-needed | argued again with the head above, in slice 2 |
| `rejected@knowledge-architect@narrowing-instead-of-documenting` | brings-back, new-argument-needed | its scope restated in slice 2 |
| `principle@an-operation-in-git-s-terms-is-the-library-s` | conflicts, check-reversal | its clause reworded in slice 2 |
| `design@check@the-facade-publishes-what-a-consumer-needs` | conflicts, with a question on a frontend that is no command line | argued again in slice 2; the owner's Q1 answer in R2, `argument@consumer-interface@arg-21`, answers the question: no such consumer is planned |
| `design@model@model-facade` | conflicts, check-reversal | its wording rewritten in slice 2 |
| `design@query@a-function-takes-a-configured-manifest` | conflicts, check-reversal | its ground rewritten in slice 2 |
| `design@agent-skills@a-head-is-owed-by-an-entry-test` | conflicts, check-reversal | rewritten in slice 1 |
| `design@agent-skills@code-claims-scope` | conflicts, check-reversal | rewritten in slice 1 |
| `design@agent-skills@dependency-decision-home` | conflicts, check-reversal | "dependent", `argument@consumer-interface@arg-40`; slice 1 |
| `design@agent-skills@losing-alternatives-filter` | conflicts, check-reversal | the fragment of losing alternatives is not edited, `argument@consumer-interface@arg-41`; the head defers to entry test 1 by the same words, so its text is unchanged |
| `design@agent-skills@split-reach-rule` | conflicts, check-reversal | the instruction against shims states that a split's re-export is none, `argument@consumer-interface@arg-39`; slice 1 |
| `design@agent-skills@goal-standard-rules` | conflicts, check-reversal | step 1 keeps questions with an explanation and no binding "must", `argument@consumer-interface@arg-34`, on the owner's R5 point 4; the head stands unchanged |
| `rejected@agent-skills@head-repaired-only-when-touched` | brings-back | the Migration entry names the design-record axis, `argument@consumer-interface@arg-33`; the rejected design stays rejected |
| `issue@knowledge-architect@no-head-states-which-public-items-a-consumer-may-rely-on` | closes, with a question on the owner's earlier word | closes with slice 2's harvest, on the owner's R5 point 1, `argument@consumer-interface@arg-31` |
| `issue@knowledge-architect@command-output-is-not-declared-a-contract` | trigger-met | narrowed to the machine-readable forms in slice 2, `argument@consumer-interface@arg-43` |
| `issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head` (seed) | touches | stays open, narrowed in slice 2, `argument@consumer-interface@arg-43` |
| `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to` | depends-on, with a question on `model` | stays open; `model` internal as a crate, its re-exported types interface at `cli`'s path, `argument@consumer-interface@arg-50`; slice 2 updates the issue's text on the closed option |
| `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects` | trigger-met | stays open: the full axis is named, on the owner's R5 point 3 |
| `issue@agent-skills@the-first-test-for-a-losing-alternative-admits-every-rival-of-an-interface-head` | trigger-met | stays on its own re-entry point, since the fragment is not edited, `argument@consumer-interface@arg-41` |
| `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it` | trigger-met | the heads slice 2 rewrites are listed for the design-record auditor before the work, per `skill@knowledge-architect-planning@cutting-steps-and-slices`; a bundle it finds gets a conforming step there; the issue stays open |
| `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data` | touches, with a question on a frontend that is no command line | the owner's Q1 answer in R2 answers the question; the issue is unchanged |
| `design@model@absent-version-section` (pull-in) | constrains | an internal crate's changelog holds no section for a version with no entry, `argument@consumer-interface@arg-37` |
| `principle@ask-by-reliance` (pull-in) | constrains | the consumer interface head is an ask, `argument@consumer-interface@arg-42` |
| `rejected@agent-skills@head-rules-one-fragment` | constrains | the installed text's names and section slugs are consumer interface, `argument@consumer-interface@arg-35` |

**The heads the work or its harvest will touch without reversing or rewriting them** are listed in
each slice's spec.

## Criteria

### A version and a changelog tell an intended consumer everything moving to it may change for it `##consumer-told-by-version`

Binding, from `goal@every-target-project-can-adopt-it`. Satisfied by
`thread@consumer-interface@changelog-scope-by-interface` with
`thread@consumer-interface@consumer-interface-record`: every change of the consumer interface,
wherever its code lands, is entered in the interface crate the consumer meets it through.

### An agent tells whether an item is in the consumer interface by reading a recorded statement, not by guessing at use `##interface-read-not-guessed`

Binding, from `goal@agents-work-without-drift`. Satisfied by
`thread@consumer-interface@consumer-interface-record` and
`thread@consumer-interface@internal-item-marking`: the heads list it, and the crate-level doc an
agent editing the crate reads states the status.

### Use outside a target project's intended scope is admitted and never owed `##outside-use-never-owed`

Binding, from `goal@serves-one-kind-of-project`. Met by the goal's own wording; the rule applies
it, `thread@consumer-interface@consumer-interface-rule`.

### "Public API" keeps its Rust meaning, so an internal crate's integrated tests still drive its facade `##public-keeps-rust-meaning`

Binding, from `principle@integrated-test-through-public-api`. Satisfied by
`thread@consumer-interface@interface-terms`.

### Marking costs few lines and does not go stale as items are added `##marking-stays-current`

Weighed. Satisfied by `thread@consumer-interface@internal-item-marking`: one line per internal
crate or module, and an item added under it inherits its status.

## New names, in one place

```text
# Terms, defined in the head-entry-tests fragment (slice 1); no coined terms entry in the primer
consumer interface      what a project's goals name an intended consumer for
internal                everything a project exposes outside its consumer interface
dependent               a Component that depends on another (replaces "consumer" in that sense)

# New design heads: each takes the name of the thread it comes from as its slug, per the
# decision-recording skill's head shape, settled at its harvest and checked free with `cargo klarch id`
docs/design/naming-and-packaging.md (root)                slice 2, the head of the record thread
crates/agent-skills/docs/design/what-earns-a-record.md    slice 1, the head of the rule thread
crates/agent-skills/docs/design/development.md            slice 1, the heads of the shim and marking threads, if an entry test passes

# Existing names the work uses
FRAGMENT_HOSTS          crates/agent-skills/src/lib.rs
knowledge_architect::{Model, Manifest, Finding, Document}, ::extension, ::document, ::cli
                        crates/cli/src/lib.rs, re-exported from knowledge-architect-check
```

The record thread is `thread@consumer-interface@consumer-interface-record`, the rule thread
`thread@consumer-interface@consumer-interface-rule`, the shim thread
`thread@consumer-interface@internal-change-no-shim` and the marking thread
`thread@consumer-interface@internal-item-marking`. Each harvest row maps its threads to the slugs
its heads take.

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
  internal: a change to it owes no changelog entry and no version bump, it earns no design head by
  entry test 1, and a change to it keeps no compatibility shim. An item enters the consumer
  interface when a goal supporting it enters the project.
- **Goals name the consumers and the use, never the items.** A goal stands for a skeleton project,
  and does not change when an item is added or changed, `argument@consumer-interface@arg-20`; a head
  names the items, `thread@consumer-interface@consumer-interface-record`.
- **An item no goal covers is internal.** Where the owner wants it in the consumer interface, the
  route is drafting a goal under `skill@knowledge-architect-goal-setting`, never a head that
  declares it interface on intent alone, since the installed rule "The owner's intent earns no head
  of its own" already says so; the installed text states the route beside the rule,
  `argument@consumer-interface@arg-25`.
- **The decisions it carries:**
  - the consumer interface is argued from the goals; nearest rival, the Rust convention that
    everything a published crate exposes is under semver; defeated by
    `goal@serves-one-kind-of-project`, "admitted and never owed", and by a published crate that
    disclaims its API, `argument@consumer-interface@arg-11`;
  - goals never list items; rival, items named in goals; defeated by the owner's two reasons,
    `argument@consumer-interface@arg-20`;
  - an item no goal covers goes to goal-setting; rival, a head declaring it interface; defeated by
    the installed rule that the owner's intent earns no head of its own,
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
  crate-level doc is what an agent editing the crate reads, `argument@consumer-interface@arg-13`.
  How a line is placed and worded is `thread@consumer-interface@internal-item-marking`.
- **It is an ask of every target project**, per `principle@ask-by-reliance`, since the installed
  rule relies on goals that name the consumers and on a head that lists the interface, with no other
  mode shipped: it is listed where the setup skill lists the asks, and read at adoption and at each
  pin move, per `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`,
  `argument@consumer-interface@arg-42`. Slice 1 states it.
- **A re-exported item is consumer interface at the path the consumer uses, with every public
  method of its type**, whatever crate holds its code, `argument@consumer-interface@arg-50`. A
  narrower ruling on part of a re-exported type is a later decision, outside the work.
- **The installed text's skill names, agent names and section slugs**, which a project's own text
  cites, are part of this repository's consumer interface, `argument@consumer-interface@arg-35`.
- **This repository's list**, which slice 2's root head argues: the consumer interface crates are
  `knowledge-architect` (cli: every command and option, the manifest, the output a head names, and
  the library at `knowledge_architect::…`, its root and its modules `extension`, `document` and
  `cli`), `knowledge-architect-testing`, `knowledge-architect-gates` and
  `knowledge-architect-mutate`, with the installed text's names above. Internal: `check`, `model`,
  `git`, `cargo-reader`, `query`, `transcript`, `worktree-pool`, `create`, and `agent-skills` as a
  library, since its text is installed through the binary. The mapping is in
  `spec@consumer-interface@klarch-conformance`, "Mapping tables".
- **The decisions it carries:**
  - heads record the interface; nearest rival, a manifest key declaring a Component internal, with
    a check refusing a changelog entry in it; it is a checker feature for every project, kept for
    later should entries keep leaking, `argument@consumer-interface@arg-13`;
  - a status line in the crate-level doc; rival, the heads alone, which an agent editing a crate
    does not read, `argument@consumer-interface@arg-13`;
  - re-exported items are interface at the consumer's path; rival, `model` as a consumer interface
    crate; defeated by thaum's `Cargo.toml` files, which name no such crate,
    `argument@consumer-interface@arg-50`;
  - the consumer interface head is an ask; rival, a mode shipped for a project without it, of which
    none exists, `argument@consumer-interface@arg-42`.

### The marking: by scope, at crate or module level

`thread@consumer-interface@internal-item-marking`, approved on the owner's word in R2.

- **An internal crate carries the status line once, in its crate-level doc**; an internal module
  inside a crate that is consumer interface carries it once, in the module's doc. An item's doc
  comment carries it only as an exception inside an interface module. An item added under a marked
  scope inherits its status.
- **The wording follows the Rust prior art** of a published crate that disclaims its API: the crate
  serves the project's own crates, is not intended for use outside the project, and its API may
  change in any release with no changelog entry. An illustration of a shape, not authority:

  ```rust
  //! Internal: knowledge-architect's own crates use this library, and it is not intended for use
  //! outside knowledge-architect. Its API may change in any release, with no changelog entry, per
  //! `design@knowledge-architect@<the consumer interface head>`.
  ```

- **A crates.io page states the status in words and cites nothing**, since it is citation-free at
  the level `all`, `argument@consumer-interface@arg-35`.
- **`#[doc(hidden)]` is not used**, per `rejected@check@doc-hidden-test-items`.
- **The decisions it carries:** marking by scope; nearest rival, a sentence on every item, the
  owner's R1 proposal; defeated because an item added without the sentence reads as interface, the
  reverse of the default, `argument@consumer-interface@arg-14`.

### The terms

`thread@consumer-interface@interface-terms`, approved on the owner's word in R2.

- **"Consumer interface"** names what a project's goals name an intended consumer for: items,
  commands, options, manifest keys, file formats, document grammars, and the output a head names.
  **"Internal"** names the rest. **"Public"** keeps its Rust meaning of visibility, so
  `principle@integrated-test-through-public-api` is unchanged: an internal crate's integrated tests
  still drive its public API.
- **The term is defined in the head-entry-tests fragment**, which the primer delivers, so every
  session holds it; the primer's coined terms gain no entry, per
  `design@agent-skills@term-defined-at-first-load`, `argument@consumer-interface@arg-40`.
- **"Consumer" keeps one sense in the installed text**: an intended consumer. A passage that calls a
  depending Component "a consumer" says "dependent".
- **The decisions it carries:** "consumer interface" and "internal"; nearest rivals,
  external/internal, ambiguous with an external crate, stable/unstable, which implies the item will
  stabilize, the owner's own doubt in R1, `argument@consumer-interface@arg-5`; "supported", which
  suggests a support service; "contract", already the word for a function's caller obligations and
  a README's contract, `argument@consumer-interface@arg-15`.

### The scope: installed now for every target project; the release procedure later

`thread@consumer-interface@installed-or-local-scope`, approved on the owner's word in R2.

- **The core rule ships in the installed text now**: the definition, entry test 1, the record and
  the marking, the instruction against shims, the code-claims reviewer's check, goal-setting's
  questions, the ask, and the Migration entries. It acts through text already installed,
  `argument@consumer-interface@arg-10`.
- **The changelog and version-bump consequences stay this repository's** until a release and
  changelog procedure is shipped, which is later work, on the owner's word in R2.
- **The decision it carries:** the rule now, the procedure later; rival, waiting for a shipped
  release procedure, the owner's R1 hesitation; defeated because the core rule acts through text
  already installed and nothing in it waits on the procedure, `argument@consumer-interface@arg-10`.

## Mapping tables

The work's total functions are in `spec@consumer-interface@klarch-conformance`: each crate of this
repository to its status, and each kind of change to the changelog it is entered in. Slice 1 needs
none.

## Losing alternatives

- **Everything a published crate exposes is under semver**, the Rust convention: lost to
  `thread@consumer-interface@consumer-interface-rule` on `goal@serves-one-kind-of-project`'s
  "admitted and never owed" and on a published crate that disclaims its API,
  `argument@consumer-interface@arg-11`.
- **Items listed in goals**: lost to `thread@consumer-interface@consumer-interface-rule`; goals stand
  for a skeleton project and do not change when items change, `argument@consumer-interface@arg-20`.
- **The item-by-item opt-in, binding once documented as more stable**, the owner's earlier word in
  the issue on the same question: superseded by the owner's newer word, R5 point 1, under
  `thread@consumer-interface@consumer-interface-record`, `argument@consumer-interface@arg-31`.
- **A manifest key declaring a Component internal, with a check refusing a changelog entry in it**:
  lost to `thread@consumer-interface@consumer-interface-record`; a checker feature for every
  project, built only if entries keep leaking, `argument@consumer-interface@arg-13`.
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
  `thread@consumer-interface@consumer-interface-record`; no consumer's `Cargo.toml` names it,
  `argument@consumer-interface@arg-50`.
- **Waiting for a shipped release and changelog procedure before installing the rule**: lost to
  `thread@consumer-interface@installed-or-local-scope`, `argument@consumer-interface@arg-10`.
- The losing alternatives of the threads one slice builds are in that slice's spec.

## Readings

The work reads no external specification the project implements. The Rust prior art of
`argument@consumer-interface@arg-11` is a precedent of wording, not a specification: the README of
the crate `find-msvc-tools`, read in the local cargo registry.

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

1. [Slice 1: the rule in the installed text](installed-rule/README.md): the definition and entry
   test 1 in the head-entry-tests fragment, "dependent" where a passage means a depending
   Component, the code-claims reviewer's check, component-creation's count, the record and the
   route of an item no goal covers in the decision-recording skill, the marking and the instruction
   against shims in the development skill, goal-setting's step 1, the ask in the setup skill, and
   the two Migration entries; it carries `thread@consumer-interface@head-test-reads-the-interface`,
   `thread@consumer-interface@internal-change-no-shim`,
   `thread@consumer-interface@consumer-goals-asked-at-goal-setting` and
   `thread@consumer-interface@consumer-scope-in-goal-review`. Fails alone on: an installed text
   that still reads "consumer" or "others consume" in the old sense, or a host of the fragment that
   no longer reads whole.
2. [Slice 2: this repository's conformance](klarch-conformance/README.md): the root head listing
   the consumer interface, the versioning and changelog heads rewritten to it, the status lines of
   the internal crates, the heads argued again, `thread@consumer-interface@xtask-reaches-internals`
   among them, and the three issues; it carries
   `thread@consumer-interface@changelog-scope-by-interface`,
   `thread@consumer-interface@command-output-scope` and
   `thread@consumer-interface@xtask-reaches-internals`. Fails alone on: a head of this repository
   still arguing from an outside consumer of an internal crate, or a changelog rule that still
   sends an entry to an internal crate.

## Order rationale

- Slice 1 before slice 2: slice 2 applies the rule slice 1 installs, its root head is the ask slice 1
  states, and its re-arguments read the rewritten entry test 1; the size of those re-arguments
  warrants a branch of its own, `argument@consumer-interface@arg-46`.

## Defaults awaiting the owner

Every default the discussion put to the owner was ruled before the convergence, in R2 to R5. The
assembly found one more, D1, which the owner ruled after the assembly:

- **D1**, ruled. Bears on `thread@consumer-interface@head-test-reads-the-interface`.
  The narrowed entry test 1 changes a rule every recorded head and every `rejected` entry that cites
  test 1 must meet, and slice 1's Migration entry asks every project for a pass of the design-record
  axis at its pin move, on the owner's R5 point 3. This repository pins the checker as `"self"`, so
  it meets no pin move, and its record holds entries that earned their place by test 1 on an
  interface between crates now internal: "It would change an interface others consume" closes
  rejected entries in docs/rejected.md (lines 70, 77) and in the rejected homes of gates (lines 58,
  65), model (lines 307 to 350) and cli (line 16), and of agent-skills (line 453). The discussion
  did not rule whether this repository runs that pass. **Default**: once slice 2 has merged, a
  branch of its own runs the design-record axis over this repository, as
  `skill@knowledge-architect-setup@moving-the-pin` runs a Migration entry's section in a project;
  it is outside this milestone's slices, so nothing in them waits on it. The rivals: no pass, the
  entries judged when a later change touches them, which
  `rejected@agent-skills@head-repaired-only-when-touched` refuses; or the pass inside slice 2, which
  widens a slice whose re-arguments already warrant a branch of their own,
  `argument@consumer-interface@arg-46`. **Ruling**: the owner ruled, after the assembly, that the
  pass joins the one already due, `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`:
  slice 1's harvest adds to that issue the entries this pass must judge under the narrowed test 1,
  and no branch is opened by this milestone for it.

## Harvest

- **This document's own row**, at the commit that deletes it after slice 2's harvest: each later
  consequence below is in the issue entry or the plan document of the later work it names; the five
  premortem causes are judged by then at the harvests their verdicts name; the two additions of "How
  the work is done" leave with it; D1's outcome, the entries added to
  `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`, is in that issue.
- Each slice's row is in its spec.

## Later consequences

- **A release and changelog procedure shipped to target projects**,
  `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`: it carries the
  changelog and bump consequences of the consumer interface to target projects.
- **The agent bundler's goal**, which the owner will draft: part of the bundler then enters this
  repository's consumer interface, and slice 2's root head gains it,
  `issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`.
- **The machine-readable forms of command output**,
  `issue@knowledge-architect@command-output-is-not-declared-a-contract` as slice 2 narrows it.
- **A narrower view of a re-exported type**,
  `issue@check@an-extension-cannot-see-which-register-a-document-belongs-to`.
- **A check refusing a changelog entry in an internal crate**, should entries keep leaking: no issue
  is opened now, since no leak has been observed; it is weighed again if one is.
- **An audit pass that reads only the entries a rule change affects**,
  `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects`.
