# Slice 1: the rule in the installed text

The spec of the first slice of `milestone@plans@consumer-interface`. Read the milestone's
`README.md` first: its names, its additions to "How the work is done" and its decided design bind
this slice. The threads and their arguments are in the milestone's `deliberation.md`, since the
milestone document cites each of them, per `skill@knowledge-architect-planning@spec-contents`.

Every edit below is to the installed text's source, under `path@agent-skills@content/`,
`path@agent-skills@fragments/` or `path@agent-skills@snippets/`, written under
`skill@knowledge-architect-agent-configuration` read whole, then installed with
`cargo klarch install-agent-skills`, the installed copies committed with the change, per
`path@agent-skills@CLAUDE.md`. Each step states its argument from the side of a target project
other than knowledge-architect, which holds none of this repository's record. Each proposed wording
is an illustration of a shape.

## Builds

In this order, each step a commit or more of its own:

1. **The definition and entry test 1, in the head-entry-tests fragment**,
   `thread@consumer-interface@interface-terms` and
   `thread@consumer-interface@head-test-reads-the-interface`. Test 1 reads the project's consumer
   interface in place of "an interface others consume": the examples stay, a type or a signature
   that crosses a separately built unit, a file format, a document grammar, a command line, each a
   member where an intended consumer uses it. The fragment defines the consumer interface, what the
   project's goals name an intended consumer for, and "internal", the rest; it states that an
   interface between two internal Components earns no head by test 1, since reversing it is a
   mechanical migration made in the same change, while test 2 may still admit it; and that an item
   no goal covers is internal, the owner's wish to offer it going to
   `skill@knowledge-architect-goal-setting`, never to a head on intent alone, beside the paragraph
   "The owner's intent earns no head of its own". Its `%%` lines cite the new head of the harvest
   once it exists, and until then name the rule's reason in the comment. An illustration of the
   shape of test 1:

   ```markdown
   1. reversing it would change **the project's consumer interface**, what its goals name an
      intended consumer for: a type or a signature that crosses the boundary of a separately built
      unit, a file format, a document grammar or a command line that an intended consumer uses.
      Everything else the project exposes is internal, and an interface between two internal
      Components earns no head by this test, since its reversal is a mechanical migration made in
      the same change;
   ```

   **From a target project's side**: the fragment reaches a session through the primer, the
   decision-recording and design skills, `agent@knowledge-architect-decision-record-reviewer` and
   `agent@knowledge-architect-design-record-auditor`, the five hosts `FRAGMENT_HOSTS` lists in
   `path@agent-skills@src/lib.rs`; a project with several crates, none of whose goals name a
   consumer of an internal crate, then writes no head for a signature between two of its own
   crates, which today passes test 1 by its letter. The term is defined where every session meets
   it, per `design@agent-skills@term-defined-at-first-load`, and the primer's coined terms gain no
   entry.
2. **"Consumer" in one sense across the installed text**, `thread@consumer-interface@interface-terms`.
   The fragment of the owning Component, line 10, "the second gains a consumer of its interface",
   says "a dependent" instead. The goal standard, line 51, "an interface others consume earns a
   design head", names the consumer interface as test 1 now does. Then every other site of the
   installed text's source that a search for `consum` or `public interface` or `public API` returns
   is read in its sentence and judged: kept where it means an intended consumer or keeps Rust's
   visibility, reworded where it means a depending Component or an undefined "others". The search
   at the tree this spec was written against returns, besides the sites the steps here rewrite:
   `path@agent-skills@fragments/tripwire-standard.md` line 66; `path@agent-skills@fragments/default-code-shape.md`
   lines 17 to 22 and 38; `path@agent-skills@fragments/head-shape.md` line 55; the setup skill's
   source line 301; the decision-recording skill's description; the component-creation skill's
   source lines 111 and 127; the design skill's source lines 99, 185, 237 and 944; the development
   skill's source line 182. The fragment of losing alternatives, line 24, is not edited, since it
   reads "as entry test 1 … defines it", `argument@consumer-interface@arg-41`. **From a target
   project's side**: a session of a project that reads "consumer" in two senses in one loaded text
   cannot tell which items the rule protects.
3. **The code-claims reviewer and the review skill read the consumer interface**,
   `thread@consumer-interface@head-test-reads-the-interface`. In
   `agent@knowledge-architect-code-claims-reviewer`, its description and its scope bullet, line 20
   of its source, "where the diff changes a public interface others consume, such as a published
   crate's library API", read "where the diff changes the project's consumer interface, as its
   heads record it"; the review skill's table of axes, its code-claims row, says the same. **From a
   target project's side**: the reviewer then asks for a caller's contract on the items an intended
   consumer uses, and not on every `pub` item of an internal crate, which the project changes with
   its callers in the same change; the documentation lints the asks list keeps still require that
   such items be documented.
4. **Component-creation counts the intended consumers**, `thread@consumer-interface@consumer-interface-rule`.
   Line 44 of its source, "the consumers outside it that the project's record names", reads the
   intended consumers of the project's consumer interface, as its heads name them, and its `%%`
   lines 34 to 37 follow. **From a target project's side**: a use outside the intended scope,
   admitted and never owed, gives no ground to cut a Component.
5. **The record, in the decision-recording skill**,
   `thread@consumer-interface@consumer-interface-record`. A paragraph or a section of its own, at the
   step's judgement, states where the consumer interface is recorded: one head in the root's design
   home listing the Components, and the crates of a Rust project, in it, each argued from the goals;
   one head in a Component where only part of it is; a ruling by scope admitted; a goal drafted under
   `skill@knowledge-architect-goal-setting` where the owner wants in a Component no goal supports;
   and a re-exported item in the consumer interface at the path the consumer uses, with every public
   method of its type. A new section's slug becomes part of the consumer interface of the installed
   text, so its title and slug are chosen as such. **From a target project's side**: the rule of
   step 1 points at a head the project can write from its own goals alone.
6. **The marking and the instruction against shims, in the development skill**,
   `thread@consumer-interface@internal-item-marking` and
   `thread@consumer-interface@internal-change-no-shim`. One section, placed at the step's judgement
   beside the module guidelines and the fragment of a split's reach, states:
   - the status line: once in the crate-level doc of each internal crate, citing the head; once in
     the doc of each internal module of a crate in the consumer interface; on an item only as an
     exception inside an interface module; a crates.io page or other text the project declares free
     of citations states it in words; `#[doc(hidden)]` is not the marking;
   - a change to an internal item updates every caller in the same change, and keeps no
     compatibility shim, deprecated alias or near-duplicate function; a re-export a split keeps by the
     fragment of a split's reach is no shim, since it keeps the move in commits that hold the move
     alone, `argument@consumer-interface@arg-39`.

   Its `%%` line names the evidence, the owner's report of the behaviour, with the mechanism
   sentence of `argument@consumer-interface@arg-29`, per
   `design@agent-skills@behaviour-additions-need-real-use`. **From a target project's side**: an
   agent editing an internal crate of the project reads the status line where it edits, and the
   development skill it loads before any change to Rust code says what the line permits.
7. **Goal-setting's step 1**, `thread@consumer-interface@consumer-goals-asked-at-goal-setting`. The
   step's questions become: whom does the project serve; what service does it provide them; under
   which conditions is it expected to keep that promise, and what is it explicitly not for; which
   comes first where two of these compete. An explanation follows, with no binding "must": the
   answers to the first three are what the project's consumer interface is argued from, what its
   intended consumers meet and the project keeps compatible; a goal names the consumers and the use,
   never the items; where the goals leave them out, agents judge the interface too large and keep
   shims, changelog entries and heads for code no intended consumer uses. The `%%` lines above the
   step, which say "Its three questions follow the three kinds of rule 1", are brought to the new
   questions. An illustration, from the reply to R4's default:

   ```markdown
   1. **Ask the owner to state their intent** for the project, and any goals they already have, in
      their own words. These questions help: whom does the project serve; what service does it
      provide them; under which conditions is it expected to keep that promise, and what is it
      explicitly not for; which comes first where two of these compete. The answers to the first
      three are what the project's consumer interface is argued from: what its intended consumers
      meet, which the project versions, records and keeps compatible. A goal names the consumers and
      the use, never the items. Where the goals leave them out, agents judge the interface too
      large: they keep compatibility shims, and write changelog entries and design heads, for code
      no intended consumer uses.
   ```

   **From a target project's side**: a new project, and each later goal such as one that brings a
   new consumer, meets the questions at the moment its goals are drafted; the goal reviewer applies
   no new rule, since the goal standard is unchanged.
8. **The ask, in the setup skill**, `thread@consumer-interface@consumer-interface-record`. The asks
   list gains one bullet: the project's root design home holds a head stating its consumer
   interface, argued from goals that name its intended consumers; and the paragraph "Before the setup
   finishes, verify by reading each ask the check does not judge" names it. Setup's hand-off to
   goal-setting is unchanged. **From a target project's side**: the rule of step 1 makes a project
   without that head one whose consumer interface is empty, so the property is relied on with no
   other mode shipped, per `principle@ask-by-reliance`, and the project reads it at adoption and at
   each pin move.
9. **The changelog entries**, `thread@consumer-interface@consumer-scope-in-goal-review` and
   `thread@consumer-interface@head-test-reads-the-interface`, in the `Next release` section of
   `path@agent-skills@CHANGELOG.md`, under `design@knowledge-architect@changelog-entries` read
   whole:
   - a Migration entry asking each project to write its consumer interface head, or heads, from its
     goals, and to mark its internal crates and modules by scope, going to goal-setting where its
     goals name no consumer;
   - a Migration entry for the change of entry test 1, a rule every recorded head must meet, naming
     the design-record axis by its section's title verbatim, "The design-record axis", per
     `design@agent-skills@audit-triggers`, on the owner's word in R5 point 3;
   - a Workflow entry for each change a person watching sessions would observe: the reviewer's
     narrowed check, the marking and the absence of shims, and goal-setting's questions.

   Their class is the one `design@knowledge-architect@versioning-policy` gives a skill change.
   Then `cargo klarch index` writes the root changelog.

## Claims

- **C1. Every host of the head-entry-tests fragment carries the new test 1 and the definition.**
  Test: `cargo test -p knowledge-architect-agent-skills`, whose tests on `FRAGMENT_HOSTS` fail while
  a fragment ships in texts other than its row names, and `cargo klarch check`, which fails while an
  installed copy differs from its source. Shown to fail: edit the fragment without
  `cargo klarch install-agent-skills`, and the check reports the five installed copies.
- **C2. No installed text uses "consumer" for a depending Component, or "others consume" undefined.**
  Test: the search of step 2, run again on the installed copies under .claude, matching across a
  line break, each hit read in its sentence, with its verdict listed in the commit; a phrase search
  is a lead, per `skill@knowledge-architect-planning@working-a-slice`. This is the claim the
  premortem's cause 4 became. Shown to fail: the search before step 2 returns
  the owning Component fragment's line 10 and the goal standard's line 51.
- **C3. Each host of the fragment still reads whole.** Test: a whole Read of each of the five
  installed copies after the install succeeds, the installed design skill above all, 76320 bytes on
  the tree this spec was written against while a file of 77373 bytes was refused a whole read.
  Shown to fail: a copy past the cap is refused, which is then a size signal routed by
  `skill@knowledge-architect-planning@cutting-steps-and-slices`, before the commit.
- **C4. The installed text cites no entry of this repository.** Test: `cargo klarch check`, whose
  level `entries` of `[walk.citation-free]` reads the installed copies. Shown to fail: a reference to
  a design head of this repository in content/ outside a `%%` line is a finding.
- **C5. The Migration entry of the axis names the section by its title verbatim.** Test: the entry's
  words hold "The design-record axis", the title of the section of
  `skill@knowledge-architect-project-audit` at `skill@knowledge-architect-project-audit@design-record-axis`,
  read against the section's heading. Shown to fail: an entry worded otherwise is one the pin move's
  match by words misses, per `design@agent-skills@audit-triggers`.
- **C6. The changelog's shape passes.** Test: `cargo klarch check`, which judges each crate's file
  and the assembled root file. Shown to fail: an entry with no category tag is a finding.

## Audit subjects

- The five hosts of the head-entry-tests fragment, and the three of the fragment of losing
  alternatives, as `FRAGMENT_HOSTS` lists them.
- `design@agent-skills@primer-limit`: the fragment's growth lands in the primer.
- `design@agent-skills@term-defined-at-first-load`, `design@agent-skills@shared-text-fragment`,
  `design@agent-skills@behaviour-additions-need-real-use`, `design@agent-skills@audit-triggers`,
  `design@agent-skills@asks-stated-in-installed-text`, `principle@ask-by-reliance`.
- `issue@agent-config@a-rust-edit-inside-another-task-is-made-without-the-development-skills`, which
  the premortem's cause 3 reads.
- `issue@agent-skills@whether-a-fragment-s-hosts-are-separate-sites-for-entry-test-2`, for whether
  the instruction against shims, stated in one skill, earns a head.
- The agent-skills design subdocument project-configuration.md, too large for a whole read, which
  the record side of the audit's `cargo klarch worklist` weighs if the harvest writes into it, per
  `design@agent-skills@record-split-found-by-a-command`.

## Fails alone on

- An installed copy that differs from its source, or a host of the head-entry-tests fragment that a
  whole read refuses.
- A site of the installed text that still uses "consumer" for a depending Component.

## Premises that expire

- Slice 2 writes this repository's consumer interface head, which slice 1's ask requires of every
  project, this one included: until slice 2 merges, this repository does not follow its own new ask.
  Slice 2's order after slice 1 guards it.

## What is already decided

**The decisions this slice reverses or rewrites, with every text that cites them**, found by
`cargo klarch show` and by a grep of their wording, and what judges or updates each:

- `design@agent-skills@a-head-is-owed-by-an-entry-test`, its test 1 restated over the consumer
  interface, at the harvest. Cited at: the agent-skills design subdocuments components.md:319,
  design-skill-and-heads.md:328 and :334, owner-and-intent.md:117 and :128, shipped-set.md:182 and
  what-earns-a-record.md:157 and :270, each read by the harvest and kept where it cites the head
  without restating test 1; the issues `issue@agent-skills@a-light-verdict-s-demand-can-be-left-unanswered`,
  `issue@agent-skills@audit-axes-beyond-the-design-record`,
  `issue@agent-skills@the-material-finding-duty-has-no-head` and
  `issue@agent-skills@whether-a-fragment-s-hosts-are-separate-sites-for-entry-test-2`, read by the
  harvest; the fragment, rewritten by step 1. Its wording, "an interface others consume", is also
  in the rejected entries that earned their place by test 1, the agent-skills rejected home line
  453, docs/rejected.md lines 70 and 77, the rejected homes of gates (lines 58, 65), model (lines
  307 to 350) and cli (line 16): each is judged by the design-record axis the Migration entry names,
  not by this slice; for this repository, the harvest adds them to
  `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`, as D1 of the milestone
  document rules.
- `design@agent-skills@code-claims-scope`, rewritten by the harvest to the reviewer's narrowed check.
  Cited at: the reviewer's source line 7, a `%%` line, updated by step 3; the agent-skills design
  subdocuments development.md:157 and :170 and reviews.md:28, read by the harvest.
- `design@agent-skills@dependency-decision-home`, "gives the second a consumer of its interface"
  rewritten to "a dependent" by the harvest. Cited at: the component-creation skill's source line 74,
  a `%%` line, the agent-skills design subdocuments components.md:231 and goals.md:331, and the
  fragment of the owning Component line 5, a `%%` line, each read by step 2.

**The heads this slice's work or harvest touches without reversing or rewriting them**, drawn from
`cargo klarch show` on each decision above and a grep of "interface others consume", "consumer of
its interface" and "public interface" in every design home:

- `design@agent-skills@split-reach-rule`: its sentence "and break every consumer outside the crate
  of a public path" read in the coined sense, at the harvest that writes the head of the instruction
  against shims.
- `design@agent-skills@goal-outcome-survives-empty-skeleton`: its sentence "an interface others
  consume makes a head", at the agent-skills design subdocument goals.md:187, reworded as step 2
  rewords the goal standard's line 51.
- `principle@ask-by-reliance`: its list "What the rule admits today" gains the consumer interface
  head, at the harvest.

**Read and not changed**: `design@agent-skills@losing-alternatives-filter`, whose words defer to
entry test 1 as the fragment's do; `design@agent-skills@goal-standard-rules`, which step 7 respects
by asking no binding rule; `design@agent-skills@asks-stated-in-installed-text`, which step 8
applies; `design@agent-skills@bounded-path-in-design`.

## Decided design

### Entry test 1 reads the consumer interface, and a Migration entry names the design-record axis

`thread@consumer-interface@head-test-reads-the-interface`, approved on the owner's word in R2, the
Migration entry on the owner's word in R5 point 3.

- **Test 1's "others" is the project's intended consumers**: reversing the decision would change the
  consumer interface. A type that crosses a crate boundary between two internal Components earns no
  head by test 1, since its reversal is a mechanical migration made in the same change; test 2 may
  still admit it, `argument@consumer-interface@arg-17`.
- **The code-claims reviewer's check of a changed public item's documentation reads the consumer
  interface.**
- **The design skill's contract test keeps "other Component"**: it bounds a piece of work, not what a
  project promises.
- **The fragment of losing alternatives is not edited**: it defers to entry test 1 by its words,
  `argument@consumer-interface@arg-41`.
- **The release names the design-record axis in a Migration entry**, since the narrowing changes a
  rule every head meets, per `design@agent-skills@audit-triggers`; the rival, repairing each head on
  touch, is `rejected@agent-skills@head-repaired-only-when-touched`, which nothing new argues for,
  `argument@consumer-interface@arg-33`; the narrower pass would not prune failing entries well, the
  owner said in R5, `argument@consumer-interface@arg-51`.
- **The decisions it carries:** test 1 over the consumer interface; nearest rival, test 1 as written,
  read literally to admit every `pub` item, `argument@consumer-interface@arg-7`; the full axis at the
  pin move; rival, a pass reading only the affected entries, left to its issue on the owner's word.

### A change to an internal item takes its callers with it, and keeps no shim

`thread@consumer-interface@internal-change-no-shim`, approved on the owner's word in R2.

- **A change to an internal item updates every caller in the same change.** No compatibility shim,
  deprecated alias or near-duplicate function is kept for an internal item.
- **A re-export a split keeps is no shim**: it keeps the move in commits that hold the move alone,
  per `design@agent-skills@split-reach-rule`, and the instruction says so in its own words,
  `argument@consumer-interface@arg-39`.
- **Its evidence is the owner's report**, `argument@consumer-interface@arg-1`, real use per
  `design@agent-skills@behaviour-additions-need-real-use`, with the mechanism of
  `argument@consumer-interface@arg-29`.
- **The decisions it carries:** no shim for an internal item; nearest rival, the behaviour reported,
  a shim or a near-duplicate kept for code no intended consumer uses; defeated because no intended
  consumer meets the change, and every caller is in the project.

### Goal-setting asks the questions the consumer interface is argued from, as guidance

`thread@consumer-interface@consumer-goals-asked-at-goal-setting`, approved on the owner's word in R3,
its wording in R5 point 4.

- **Step 1 asks**: whom the project serves; what service it provides them; under which conditions it
  is expected to keep that promise, and what it is explicitly not for; which comes first where two of
  these compete. It explains that the answers to the first three are what the consumer interface is
  argued from, that a goal names consumers and use, never items, and that without them agents judge
  the interface too large. **No binding "must"**: the questions are guidance on what the goals are
  expected to answer, `argument@consumer-interface@arg-52`.
- **Setup's hand-off to goal-setting is unchanged.** The clause the reply to R2 offered for it, on
  the owner's wish, was not asked for.
- **The decisions it carries:** step 1 over setup; nearest rival, paragraphs in the setup skill, the
  owner's R2 proposal; defeated because they would make a second home of overlapping questions,
  `argument@consumer-interface@arg-23`, and miss every later occasion of goal-setting,
  `argument@consumer-interface@arg-24`. Guidance over a rule; rival, a rule in goal-setting alone,
  which `design@agent-skills@goal-standard-rules` rejects, or a rule in the goal standard, which
  reverses shape A, `argument@consumer-interface@arg-34`.

### An existing project meets the scope at its pin move, through the Migration entry asking for its head

`thread@consumer-interface@consumer-scope-in-goal-review`, approved on the owner's word in R4.

- **The release that ships the rule carries a Migration entry** asking each project to write its
  consumer interface head or heads, argued from its goals, marking its internal crates and modules by
  scope; where its goals name no consumer, that work goes to goal-setting, where step 1 applies,
  `argument@consumer-interface@arg-27`.
- **The review of the whole goal set is unchanged.**
- **The decisions it carries:** A, the Migration entry; nearest rival, B, a check of the whole-set
  review triggered at the pin move; defeated by the absence of real-use evidence and by the cost of a
  full review per project for one question, `argument@consumer-interface@arg-28`.

## Losing alternatives

- **Paragraphs in the setup skill asking the three questions**, the owner's R2 proposal: lost to
  `thread@consumer-interface@consumer-goals-asked-at-goal-setting`,
  `argument@consumer-interface@arg-23` and `argument@consumer-interface@arg-24`.
- **A binding "must" in step 1, or a rule in the goal standard**: lost to the same thread,
  `argument@consumer-interface@arg-34`, on the owner's R5 point 4.
- **B, a check of the whole-set goal review for consumer scope**: lost to
  `thread@consumer-interface@consumer-scope-in-goal-review`, `argument@consumer-interface@arg-28`;
  the premortem's cause 2 is what would bring it back.
- **Repairing each head on touch rather than naming the axis**:
  `rejected@agent-skills@head-repaired-only-when-touched`, unchanged.
- **A pass reading only the entries the narrowed test affects**: left to
  `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects`, on the owner's R5
  point 3.

## Harvest

At the end of the slice, under `skill@knowledge-architect-decision-recording`, whose entry tests
decide what earns an entry:

- `thread@consumer-interface@consumer-interface-rule` and `thread@consumer-interface@interface-terms`:
  the head-entry-tests fragment is their text; the decision that test 1 reads the consumer interface,
  with the definition and the route of an item no goal covers, rewrites
  `design@agent-skills@a-head-is-owed-by-an-entry-test` and gains, in the agent-skills design
  subdocument what-earns-a-record.md, a head named by the rule thread, #consumer-interface-rule → the slug it
  takes.
- `thread@consumer-interface@head-test-reads-the-interface`: rewrites
  `design@agent-skills@a-head-is-owed-by-an-entry-test` and `design@agent-skills@code-claims-scope`;
  the Migration entry is the changelog's. Per D1 of the milestone document, the harvest adds to
  `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`, under its What and its
  What would close it, the heads and the `rejected` entries of this repository that earned their
  place by test 1 on an interface between crates now internal, which its pass judges under the
  narrowed test.
- `thread@consumer-interface@internal-change-no-shim` and
  `thread@consumer-interface@internal-item-marking`: each earns a head in the agent-skills design
  subdocument development.md only where an entry test passes, since an instruction stated in one
  skill has one site, by test 2; otherwise its reason is the `%%` line beside it. Touches
  `design@agent-skills@split-reach-rule`.
- `thread@consumer-interface@consumer-interface-record`, its installed part: the decision-recording
  skill's paragraph, and the ask, which `principle@ask-by-reliance`'s list gains as a member its
  argument covers.
- `thread@consumer-interface@interface-terms`, its sense of "consumer": rewrites
  `design@agent-skills@dependency-decision-home`, and touches
  `design@agent-skills@goal-outcome-survives-empty-skeleton`.
- `thread@consumer-interface@consumer-goals-asked-at-goal-setting`: stated in one skill, so its
  reason is the `%%` line above step 1, unless an entry test passes.
- `thread@consumer-interface@consumer-scope-in-goal-review`: the Migration entry; the losing B is
  judged by the tests for a losing alternative.
- The premortem's causes 2 and 3, judged as tripwires by the standard of
  `skill@knowledge-architect-decision-recording@ruled-tripwires`.
- The mapping of each thread to the slugs it takes, `#<thread> → <slug>`, in the harvest's commit
  message.
