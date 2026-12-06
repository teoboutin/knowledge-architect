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
is an illustration of a shape. Each `%%` comment the slice writes is at most one sentence, which both
readings of `issue@agent-skills@a-maintainer-only-comment-of-the-source-gets-two-verdicts` pass.

## Builds

In this order, each step a commit or more of its own. First, **the conforming step**, per "The
conforming step" of `skill@knowledge-architect-planning@cutting-steps-and-slices`, read whole: the
design-record auditor's drafts on the heads this slice rewrites or touches, verified against each
head's text when this spec was repaired, found four non-conformant, each brought to the rules on
design heads before the step or the harvest that writes into it, with each head's citing sites read;
the design audit, at the commit "[agent-skills] The repairs of the transcript review: the owner's
report of other findings is kept in the rejected entry of the thread's slug", found the bundles the
first two bullets cut, the list of citing texts and the clause the third keeps, and the tense the
fourth brings:

- `design@agent-skills@a-head-is-owed-by-an-entry-test`: its account of a change, "and the head was
  restored", and "an audit counted", restated in the present tense, each case pointed to by the
  commit that records it, "The findings the retrospective analyses ruled to handle now are
  handled" for the restored head and "The analyses of four retrospectives' findings land, with the
  owner's ruling on each" for the audit; and its reading of each entry test, each of which loses to a nearest rival of its
  own, per `design@agent-skills@one-decision-per-head`, cut out into one head per test, each
  citing the gate head: test 1 covers every kind of interface, not only a type or a signature,
  against a strict test 1, `design@agent-skills@entry-test-1-covers-every-kind-of-interface`; test 2 counts the sites
  of one reason, a name or a path repeated being none and a text not yet written none, against
  the earlier wordings of test 2, `design@agent-skills@entry-test-2-counts-the-sites-of-one-reason`;
  test 2 counts each text that states an agent-facing instruction as one site, a restating head
  included, against the reading of installed text as a policy with no code, a count of the skill
  alone and test 2 pointed to the decision-recording skill's wording,
  `design@agent-skills@entry-test-2-counts-each-instruction-text-as-a-site`; test 3 counts a tool's behaviour measured
  as well as documented, against a documented-only test 3, `design@agent-skills@entry-test-3-counts-measured-behaviour`.
  The owner's intent earning no head, against a fourth test, the owner's intent confirmed when
  asked, is cut out into `design@agent-skills@owner-intent-earns-no-head`, which takes the gate's
  citation of `rejected@agent-skills@owner-intent-entry-test` and the head-entry-tests fragment's
  `%%` line on the owner's intent. The gate head keeps the three tests, the trade-off with its
  nearest rival and the owner's report on it, and the case of
  `design@agent-skills@instruction-record-is-minimal`. Each slug was free by `cargo klarch id`
  at the design audit, and the step checks it again. Each citing site that `cargo klarch show`
  lists is re-pointed to the head whose part it cites, among them the head-entry-tests fragment's
  `%%` line 27 and `issue@agent-skills@whether-a-fragment-s-hosts-are-separate-sites-for-entry-test-2`
  at its lines 8 and 37. Each created head is judged alone by the design-record auditor briefed to
  check, before the step's commit;
- `design@agent-skills@code-claims-scope`: cut into two heads, since its two statements lose to
  different nearest rivals, per `design@agent-skills@one-decision-per-head`. The kept slug,
  retitled to the limit its body states, the changelog's entries excluded, holds the reading of
  every statement about code a diff writes, its nearest rival the axis kept on plan documents,
  and its thaum case given its source, the issue file
  `path@elsewhere@crates/agent-skills/docs/open-issues/the-code-claims-axis-reads-plan-documents-only.md`,
  deleted by the commit "[review] Repairs of the review before the merge: slice 0's harvest
  completed, the issues the milestone schedules closed, a fired tripwire", read at that commit's
  parent. A new head, `design@agent-skills@code-claims-reads-documentation-completeness`, free by `cargo klarch id`
  at the design audit, holds the question on the documentation of each public item a changed
  public interface adds or changes, its nearest rival a reviewer of its own, which the same method
  makes a dispatch for nothing. The citing sites are re-pointed to the head whose part each cites:
  development.md:157 and :170 to the new head, reviews.md:28 kept, and the reviewer's `%%` lines
  7 and 8, which step 3 rewrites, to both. Both heads are judged alone by the design-record
  auditor briefed to check, before the step's commit;
- `design@agent-skills@dependency-decision-home`: its first sentence narrowed to a decision about
  how Components depend on each other, as its title and the sibling head
  `design@agent-skills@shared-code-decisions-go-to-the-lowest-enclosing-component` have it,
  keeping "Which Components exist", which the sibling cites it for at components.md:231, and its
  clause that a dependency decision stays a head rather than a principle; its sentence "Points 1
  and 4 of the decision-recording skill's rule on the owning Component state it, and the
  component-creation skill restates it in one sentence" removed, since a head never lists what
  cites it, per `skill@knowledge-architect-decision-recording@head-shape`; the owner's ranking at
  its fork is untouched;
- `design@agent-skills@goal-outcome-survives-empty-skeleton`: "The owner argued that", "the owner's
  other wording" and "a kind of interface the owner intended to provide" removed, each recorded on
  the argument the paragraph already states, the purpose test, and "ruled out" brought to the
  present tense, the rival then ruling out "a kind of interface that passes the purpose test";
  and its reading of a kind of interface as an outcome where it passes the purpose test, which
  loses to a nearest rival of its own, an absolute list of what a goal never names, while the
  skeleton test loses to a wording with every word replaced by the same function, cut out into
  `design@agent-skills@interface-kind-is-a-goal-outcome-by-the-purpose-test`; the exact form of a
  kind of interface being a decision stays with the skeleton head, which applies its test to it,
  against a goal that states the exact form, and cites
  `design@agent-skills@entry-test-1-covers-every-kind-of-interface` beside "where it is part of the
  project's consumer interface"; the goal standard's `%%` line and the list of
  `design@agent-skills@goal-standard-rules` cite both heads.

The splits of the gate's owner-intent statement, of test 2's count of agent-facing text and of
the goal head's reading of a kind of interface were found by the review of the slice's work, after
the step's commit, and land as its repair; each new slug was free by `cargo klarch id`, and each new
or retitled head is judged alone by the design-record auditor briefed to check, before the repair's
commit.

Each edit writes no new argument and changes no word of the owner, so it is the step's work; an
edit found to need more goes to `skill@knowledge-architect-design` and the step waits for it.

1. **The definition and entry test 1, in the head-entry-tests fragment**,
   `thread@consumer-interface@interface-terms` and
   `thread@consumer-interface@head-test-reads-the-interface`. Test 1 keeps its words "an interface
   others consume" and defines them there as the project's consumer interface, since the fragment of
   losing alternatives defers to those words "as entry test 1 … defines it",
   `argument@consumer-interface@arg-41`: the examples stay, a type or a signature that crosses the
   boundary of a separately built unit, with its parenthetical "(a crate, a package, a library, a
   module others import)", a file format, a document grammar, a command line, each a member where an
   intended consumer uses it; the parenthetical's "others" is read by the new definition, as test
   1's own is, so it needs no word of its own. The fragment defines the consumer interface, what the
   project's goals name an intended consumer for, and "internal", the rest; it states that an
   interface between two internal Components earns no head by test 1, since reversing it is a
   mechanical migration made in the same change, while test 2 may still admit it; and that an item
   no goal covers is internal, the owner's wish to offer it going to
   `skill@knowledge-architect-goal-setting`, never to a head on intent alone, beside the paragraph
   "The owner's intent earns no head of its own": this is the route's one home in the installed
   text, and every other text that needs it points here. Its `%%` lines state the rule's reason in
   words, the narrowed test argued from the goals, until the heads exist: the harvest's commit
   replaces those words by citations of the new heads and installs the text again. An illustration of the shape of test 1:

   ```markdown
   1. reversing it would change **an interface others consume**, the project's consumer interface,
      what its goals name an intended consumer for: a type or a signature that crosses the boundary
      of a separately built unit (a crate, a package, a library, a module others import), a file format, a document grammar or a command line that an intended consumer uses.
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
   installed text's source that a search for `consum`, `public interface`, `public API`, or the word
   `internal` or `internals` returns is read in its sentence and judged: kept where it means an
   intended consumer or keeps Rust's visibility, reworded where it means a depending Component or an
   undefined "others"; for `internal`, kept where it means outside the consumer interface and
   reworded elsewhere. The search
   at the tree this spec was written against returns, besides the sites the steps here rewrite:
   `path@agent-skills@fragments/tripwire-standard.md` line 66; `path@agent-skills@fragments/default-code-shape.md`
   lines 17 to 22 and 38; `path@agent-skills@fragments/head-shape.md` line 59; the setup skill's
   source line 301; the decision-recording skill's description; the component-creation skill's
   source lines 111 and 127; the code-claims reviewer's source line 8, the second line of the `%%`
   comment at lines 7 and 8, which step 3 updates; the design skill's source lines 99, 185, 237 and 943; the code-shape
   reviewer's source line 3, "public API" in Rust's sense, kept; the planning skill's source line
   415, "The last step consumes", a verb, kept; and, for `internal`,
   `path@agent-skills@fragments/default-code-shape.md` line 38, "reach for an internal", a private
   item, and the retrospective skill's source line 218, "the project's internals", each reworded. `path@agent-skills@fragments/default-code-shape.md`
   lines 17 to 22, the installed copy of `principle@integrated-test-through-public-api`, and the
   component-creation skill's source line 127, "project through its public API as a consumer
   would", the principle's own wording, which the principle names as a copy of its words, are left as
   they are here: slice 2, step 5, argues the principle's "a consumer of the project" again under
   `skill@knowledge-architect-design` and changes both copies with the principle in the same
   change, so no copy disagrees with the principle at a merge. The fragment of losing
   alternatives, line 24, is not edited, since it reads "as entry test 1 … defines it" and test 1
   keeps the words it defers to, `argument@consumer-interface@arg-41`. **From a target
   project's side**: a session of a project that reads "consumer" in two senses in one loaded text
   cannot tell which items the rule protects.
3. **The code-claims reviewer and the review skill read the consumer interface**,
   `thread@consumer-interface@head-test-reads-the-interface`. In
   `agent@knowledge-architect-code-claims-reviewer`, its description and its scope bullet, line 20
   of its source, "where the diff changes a public interface others consume, such as a published
   crate's library API", read "where the diff changes the project's consumer interface, as its
   heads record it", and its `%%` comment at lines 7 and 8, "the completeness of a public interface's
   documentation", says the same of the consumer interface. In the review skill's table of axes, the
   code-claims row changes in two of its three cells: in the second, after the agent's name, its
   question "does the documentation of each public item a changed public interface adds or changes
   state what a caller must respect" reads the consumer interface in place of "a changed public
   interface"; and the third, the moment, "where the diff writes a statement about code or changes a
   public interface others consume", reads "changes the project's consumer interface"; the first,
   the axis's name, is unchanged. **From a
   target project's side**: the reviewer then asks for a caller's contract on the items an intended
   consumer uses, and not on every `pub` item of an internal crate, which the project changes with
   its callers in the same change; the documentation lints the asks list keeps still require that
   such items be documented.
4. **The record, in the decision-recording skill**,
   `thread@consumer-interface@consumer-interface-record`. A paragraph or a section of its own, at the
   step's judgement, states where the consumer interface is recorded: one head in the root's design
   home listing the Components, and the crates of a Rust project, in it, each argued from the goals;
   one head in a Component where only part of it is; a ruling by scope admitted; a pointer to the
   route of a Component or an item no goal covers, which the head-entry-tests fragment states, step
   1; the status line of each crate, step 5; and a re-exported item in the consumer interface at the path the consumer uses, with every public
   method of its type. A new section's slug becomes part of the consumer interface of the installed
   text, so its title and slug are chosen as such. **From a target project's side**: the rule of
   step 1 points at a head the project can write from its own goals alone.
5. **The marking and the instruction against shims, in the development skill**,
   `thread@consumer-interface@internal-item-marking` and
   `thread@consumer-interface@internal-change-no-shim`. One section, placed at the step's judgement
   beside the module guidelines and the fragment of a split's reach, states:
   - the status line: once in the crate-level doc of each crate, citing the head, a crate in the
     consumer interface saying it is part of it and an internal crate carrying the internal wording;
     a crate with no library target carries it at the top of its src/main.rs; the snippet of the
     maintenance crate carries none, since the line cites a head the project writes after the
     snippet, and the project's marking adds it;
     once in the doc of each internal module of a crate in the consumer interface; on an item only
     as an exception inside an interface module; a crates.io page or other text the project declares
     free of citations says in words what an internal crate is, and restates no contract;
     `#[doc(hidden)]` is not the marking;
   - a change to an internal item updates every caller in the same change, and keeps no
     compatibility shim, deprecated alias or near-duplicate function; a re-export a split keeps by the
     fragment of a split's reach is no shim, since it keeps the move in commits that hold the move
     alone, `argument@consumer-interface@arg-39`.

   Its `%%` line names the evidence, the owner's report that in sessions in target projects they
   regularly had to stop agents from building shims and backward compatibility for interfaces used
   only internally, `argument@consumer-interface@arg-53`, with the report of R1,
   `argument@consumer-interface@arg-1`, and the mechanism sentence of
   `argument@consumer-interface@arg-29`, per `design@agent-skills@behaviour-additions-need-real-use`,
   in words, since a plan item's reference is legal only inside its plan document's directory and
   no head records that evidence before the harvest; where the harvest writes
   `internal-change-keeps-no-shim`, its commit replaces those words by a citation of that head and
   installs the text again, as it does for step 1's `%%` lines. **From a target project's side**: an
   agent editing an internal crate of the project reads the status line where it edits, and the
   development skill it loads before any change to Rust code says what the line permits.
6. **Goal-setting's step 1**, `thread@consumer-interface@consumer-goals-asked-at-goal-setting`. The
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
      meet, which the project records and keeps compatible. A goal names the consumers and
      the use, never the items. Where the goals leave them out, agents judge the interface too
      large: they keep compatibility shims, and write changelog entries and design heads, for code
      no intended consumer uses.
   ```

   **From a target project's side**: a new project, and each later goal such as one that brings a
   new consumer, meets the questions at the moment its goals are drafted; the goal reviewer applies
   no new rule, since the goal standard is unchanged.
7. **The ask, in the setup skill**, `thread@consumer-interface@consumer-interface-record`. The asks
   list gains one bullet: the project's root design home holds a head stating its consumer
   interface, argued from goals that name its intended consumers; and the paragraph "Before the setup
   finishes, verify by reading each ask the check does not judge" names it. Setup treats it as it
   treats every ask that rests on a statement only the owner gives: the head is argued from the
   goals, and a run without the owner writes no goal, so such a run writes no head either; the ask
   then stays unmet, and the verification at setup's end reports it as an ask the project does not
   follow yet, as that paragraph says of every ask. With the owner, the head is written once the
   goals name the intended consumers, shown to the owner first. Setup's hand-off to goal-setting is
   unchanged. **From a target project's side**: the rule of step 1 makes a project
   without that head one whose consumer interface is empty, so the property is relied on with no
   other mode shipped, per `principle@ask-by-reliance`, and the project reads it at adoption and at
   each pin move.
8. **The changelog entries**, `thread@consumer-interface@consumer-scope-in-goal-review` and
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
  Test: `cargo klarch check`, whose comparison of each installed copy with its source, the function
  `check` of `path@check@src/check/agents.rs`, fails while a host's copy lacks the new text; this comparison is what refutes the claim. The tests on
  `FRAGMENT_HOSTS` in `path@agent-skills@src/lib.rs`, `each_fragment_has_its_hosts` among them, run
  by `cargo test -p knowledge-architect-agent-skills`, match only a fragment's first line that is no
  `%%` line, which step 1 does not change, so they cannot refute it: they show only that the
  fragment still ships in the hosts its row names. Shown to fail: edit the fragment without
  `cargo klarch install-agent-skills`, and the check reports the five installed copies.
- **C2. No installed text uses "consumer" for a depending Component, "internal" in a sense other
  than outside the consumer interface, or "others consume" undefined.**
  Test: the search of step 2, run again on the installed copies under .claude, matching across a
  line break, each hit read in its sentence, with its verdict listed in the commit; a phrase search
  is a lead, per `skill@knowledge-architect-planning@working-a-slice`. "Others consume" passes
  where test 1 defines it or a text defers to that definition by its words, as the fragment of
  losing alternatives does. This is the claim the premortem's cause 4 became. Shown to fail: the
  search before step 2 returns the owning Component fragment's line 10 and the goal standard's line
  51.
- **C3. Each host of the fragment still reads whole.** Test: a whole Read, with the `claude`
  harness's Read tool, of each of the five installed copies after the install succeeds, the
  installed design skill above all. The cap is the Read tool's, 25000 tokens, which a byte count
  only approximates: on the tree this spec was written against the installed design skill, 76320
  bytes by `wc -c`, read whole, while `path@agent-skills@content/skills/planning/SKILL.md`, 77373
  bytes, was refused with "File content (25539 tokens) exceeds maximum allowed tokens (25000)", as
  `issue@agent-skills@the-planning-skill-source-is-past-one-read` records. Shown to fail: a copy
  past the cap is refused, which is then a size signal routed by
  `skill@knowledge-architect-planning@cutting-steps-and-slices`, before the commit.
- **C4. The installed text cites no entry of this repository.** Test: `cargo klarch check`, whose
  level `entries` of `[walk.citation-free]` reads the installed copies, in the function `installed`
  of `path@check@src/check/citation_free.rs`. Shown to fail: a reference to
  a design head of this repository in content/ outside a `%%` line is a finding.
- **C5. The Migration entry of the axis names the section by its title verbatim.** Test: the entry's
  words hold "The design-record axis", the title of the section of
  `skill@knowledge-architect-project-audit` at `skill@knowledge-architect-project-audit@design-record-axis`,
  read against the section's heading. Shown to fail: an entry worded otherwise is one the pin move's
  match by words misses, per `design@agent-skills@audit-triggers`.
- **C6. The changelog's shape passes.** Test: `cargo klarch check`, which judges each crate's file
  and the assembled root file. Shown to fail: an entry with no category tag is a finding.

## Audit subjects

The files of the project this slice's Builds name, the `planned` input of its design audit's
search: `path@agent-skills@fragments/head-entry-tests.md`, `path@agent-skills@fragments/owning-component.md`,
`path@agent-skills@fragments/goal-standard.md`, `path@agent-skills@fragments/default-code-shape.md`,
`path@agent-skills@content/agents/code-claims-reviewer.md`, and the sources under
`path@agent-skills@content/skills/` of the review, component-creation, decision-recording,
development, goal-setting and setup skills, each `SKILL.md` in the directory of that name, with
`path@agent-skills@CHANGELOG.md`.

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
- `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear`, whose
  re-entry point, a design discussion on the review's axes, the milestone's discussion met only
  for which items the code-claims row reads: it stays open, since step 3 takes up neither of its
  two questions.
- `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`, whose
  re-entry point the conforming step's splits meet: the step builds them under
  `design@agent-skills@existing-heads-on-touch` as it stands, and its commit adds this slice to
  the issue's instances.

## Fails alone on

- An installed copy that differs from its source, or a host of the head-entry-tests fragment that a
  whole read refuses.
- A site of the installed text that still uses "consumer" for a depending Component.

## Premises that expire

- Slice 2 writes this repository's consumer interface head, which slice 1's ask requires of every
  project, this one included: until slice 2 merges, this repository does not follow its own new ask.
  Slice 2's order after slice 1 guards it.
- Until slice 2 merges, "consumer" keeps its old sense in two installed texts, the copy of
  `principle@integrated-test-through-public-api` in `path@agent-skills@fragments/default-code-shape.md`
  lines 17 to 22 and the component-creation skill's source line 127, while the rest of the installed
  text gives it the one sense of an intended consumer. Guard: slice 2's step 5 changes both with the
  principle, and slice 2 follows this slice.

## What is already decided

**The decisions this slice reverses or rewrites, with every text that cites them**, found by
`cargo klarch show` and by a grep of their wording, and what judges or updates each:

- The reading of entry test 1 that the conforming step cuts out of
  `design@agent-skills@a-head-is-owed-by-an-entry-test`, `design@agent-skills@entry-test-1-covers-every-kind-of-interface`,
  restated over the consumer interface, at the harvest. Cited, at the design audit, as the head it
  is cut out of: the agent-skills design subdocuments components.md:319,
  design-skill-and-heads.md:348 and :354, owner-and-intent.md:117 and :128, shipped-set.md:182 and
  what-earns-a-record.md:157 and :232, each read by the harvest and kept where it cites the head
  without restating test 1; the issues `issue@agent-skills@a-light-verdict-s-demand-can-be-left-unanswered`,
  `issue@agent-skills@audit-axes-beyond-the-design-record`,
  `issue@agent-skills@the-material-finding-duty-has-no-head` and
  `issue@agent-skills@whether-a-fragment-s-hosts-are-separate-sites-for-entry-test-2`, read by the
  harvest; the fragment, rewritten by step 1. Its wording, "an interface others consume", is also
  in `rejected` entries that earned their place by test 1: each is judged by the design-record axis
  the Migration entry names, not by this slice; for this repository, the harvest adds to
  `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis` the entries of the list
  that D1 of the milestone document holds, those whose interface is one between crates now
  internal, and no other.
- `design@agent-skills@code-claims-reads-documentation-completeness`, which the conforming step cuts out of
  `design@agent-skills@code-claims-scope`, rewritten by the harvest to the reviewer's narrowed check.
  Cited, once the conforming step re-points them, at: the reviewer's source lines 7 and 8, a `%%`
  comment, updated by step 3; the agent-skills design subdocument development.md:157 and :170, read
  by the harvest. `design@agent-skills@code-claims-scope`, kept for the reading of every statement
  about code a diff writes, is cited at reviews.md:28 and by the reviewer's `%%` comment, and is
  not rewritten.
- `design@agent-skills@dependency-decision-home`, "gives the second a consumer of its interface"
  rewritten to "a dependent" by the harvest. Cited at: the component-creation skill's source line 74,
  a `%%` line, the agent-skills design subdocuments components.md:231 and goals.md:331, and the
  fragment of the owning Component line 5, a `%%` line, each read by step 2.

**The heads this slice's work or harvest touches without reversing or rewriting them**, drawn from
`cargo klarch show` on each decision above and a grep of "interface others consume", "consumer of
its interface" and "public interface" in every design home:

- `design@agent-skills@goal-outcome-survives-empty-skeleton`: its sentence "an interface others
  consume makes a head", reworded as step 2
  rewords the goal standard's line 51.
- `principle@ask-by-reliance`: its list "What the rule admits today" gains the agent-skills head
  that states the ask, at the harvest.

The same grep, matched across a line break, also returns
`design@agent-skills@shared-code-decisions-go-to-the-lowest-enclosing-component`, components.md:261,
`design@cli@arguments-parse-through-clap`, the cli design home line 71, and
`design@transcript@transcript-command-reads-any-project`, the transcript design home line 15: each
says "public interface" in Rust's sense of visibility, which `thread@consumer-interface@interface-terms`
keeps, so each is read and not changed.

**Read and not changed**: `design@agent-skills@losing-alternatives-filter`, whose words defer to
entry test 1 as the fragment's do; `design@agent-skills@split-reach-rule`, whose sentence "and break
every consumer outside the crate of a public path" stays true in the coined sense, and which the
head of the instruction against shims cites without changing it; `design@agent-skills@goal-standard-rules`, which step 6 respects
by asking no binding rule; `design@agent-skills@asks-stated-in-installed-text`, which step 7
applies; `design@agent-skills@bounded-path-in-design`. **Component-creation's count is read and not
changed**: line 44 of its source keeps its words, "the consumers outside it that the project's
record names", read under the term the fragment defines, and its `%%` lines 34 to 37 keep the
ranking they record, "a named consumer's use at the weight of a default criterion over an unnamed
one's minor weight, which no goal ranks: the session's ranking, which scoped the owner's ranking
over the publication table to consumers the record does not name, on the owner's word"; the count
reads the consumers the project's record names, which the record of step 4 now states.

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
  `argument@consumer-interface@arg-33`; the owner said in R5 they did not think the narrower pass
  would apply very well in this case, to prune failing entries, `argument@consumer-interface@arg-51`.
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
  reverses the owner's choice of A in `thread@consumer-interface@consumer-scope-in-goal-review`, the
  Migration entry over a check of the goal review, `argument@consumer-interface@arg-34`.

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
decide what earns an entry. Each new slug below names its decision and was free by
`cargo klarch id` when this spec was repaired; the harvest checks it again. The mapping lines
`#<thread> → <entry slug>` below map each thread to the entries it gives, with no rule tying a
thread's slug to an entry's, the design not kept `rejected@agent-skills@thread-slug-is-entry-id`.
The commit that writes these
heads re-points the head-entry-tests fragment's `%%` lines to them and installs the text again.

- `thread@consumer-interface@consumer-interface-rule`: a new head in the agent-skills design
  subdocument what-earns-a-record.md states its closure, that a project's consumer interface is
  argued from its goals, what they name an intended consumer for, and everything else is internal;
  nearest rival, semver for every public item with documented exceptions, Rust's shape,
  `argument@consumer-interface@arg-54`, defeated as the milestone document's decided design says,
  `argument@consumer-interface@arg-1` and `argument@consumer-interface@arg-55` and
  `argument@consumer-interface@arg-56`, each recorded in the head on its merits, naming no one as
  its source, per `primer@design-heads`. The reading of
  entry test 1 is not this head's: it is the head of test 1's reading's alone, in the next row. "Goals never list items" is cited from
  `design@agent-skills@goal-outcome-survives-empty-skeleton`, not restated; the route of an item no
  goal covers is no new decision, `argument@consumer-interface@arg-25`, and its text is the
  fragment's alone. Where the head cites the RFCs of `argument@consumer-interface@arg-54`, their
  quotations go to a file under `path@agent-skills@docs/grounding/`, per the root `CLAUDE.md`'s row on a
  finding read outside this project.
  `#consumer-interface-rule → consumer-interface-argued-from-goals`.
- `thread@consumer-interface@head-test-reads-the-interface`: writes the narrowed reading of test 1,
  that an interface between two internal Components earns no head by test 1 while test 2 may admit
  it, citing the new head above, nearest rival test 1 read literally: in
  `design@agent-skills@entry-test-1-covers-every-kind-of-interface` where it loses to that head's rival, or, as its
  rival differs, in a head of its own, `design@agent-skills@entry-test-1-reads-the-consumer-interface`, free by
  `cargo klarch id` at the design audit, by `design@agent-skills@one-decision-per-head`; the
  cut-out head's "others consume" is reworded to the consumer interface. Rewrites
  `design@agent-skills@code-claims-reads-documentation-completeness` to the reviewer's narrowed check,
  and gives that head the evidence that the question on documentation completeness needs asking,
  or argues there the rival of not asking it, since its standing argument names only where the
  question is asked. Rewrites the sentence of `design@agent-skills@documentation-presence-is-linted`
  that gives what an item's documentation says to the code-claims axis: narrowed to the consumer
  interface, or kept with an argument there why a public item of a published internal crate, which
  the lints require documented, needs no reader of what its documentation says; a decision the
  harvest makes, with its argument, against the rival of a documentation axis of its own. Brings
  the member "a consumed interface" of `design@agent-skills@bounded-path-records-in-the-commit-message`
  to "the consumer interface", as the design skill's premortem trigger reads since the review's
  repair, arguing it: the reversal of an interface between two internal Components is a mechanical
  migration made in the same change, so no consumer adapts,
  `argument@consumer-interface@arg-17`, as the contract clause of the test of bounded work keeps
  such work bounded; the rival, the premortem for any interface some other code consumes, runs it
  where nothing outside the change can fail. The Migration entry is the changelog's. The incumbent, test 1 read literally, is judged by the recording tests for a
  `rejected` entry, as the reversal check moves an incumbent that meets one.
  `#head-test-reads-the-interface → entry-test-1-reads-the-consumer-interface, consumer-interface-documentation-completeness-is-reviewed, code-claims-reads-documentation-completeness`,
  with `design@agent-skills@entry-test-1-covers-every-kind-of-interface` in place of the first slug where the reading
  lands there. Per D1 of
  the milestone document, the harvest adds to
  `issue@agent-skills@this-repository-s-heads-await-the-design-record-axis`, under its What and its
  What would close it, the `rejected` entries of the list D1 holds, those of this repository that
  earned their place by test 1 on an interface between crates now internal, which its pass judges
  under the narrowed test; D1 lists no head.
- `thread@consumer-interface@interface-terms`: the choice of "consumer interface" and "internal"
  against external/internal, stable/unstable, "supported" and "contract" is judged by the entry
  tests; its nearest rival differs from the rule's, so by `design@agent-skills@one-decision-per-head`
  it is a head of its own where a test passes, test 2 being the likely one since the term is stated
  across installed texts, beside the rule head. Its sense of "consumer" rewrites
  `design@agent-skills@dependency-decision-home` to "a dependent", and touches
  `design@agent-skills@goal-outcome-survives-empty-skeleton`.
  The term defined in the head-entry-tests fragment with no coined terms entry is no new decision,
  a member of `design@agent-skills@term-defined-at-first-load`, recorded as a line of the harvest's
  commit message; "a dependent" for a depending Component is recorded in the rewritten
  `design@agent-skills@dependency-decision-home`.
  `#interface-terms → consumer-interface-and-internal-terms, dependency-decision-home`.
- `thread@consumer-interface@consumer-interface-record`, its installed part, cut by
  `design@agent-skills@one-decision-per-head` into the three decisions whose nearest rivals differ,
  as the milestone document's decided design lists them:
  - a new head in what-earns-a-record.md states that a project records its consumer interface in
    heads, the root head and a head per Component where only part of it is, scope rulings admitted,
    and that this is an ask, which `principle@ask-by-reliance` requires the head that creates the
    reliance to state; the principle's list "What the rule admits today" gains it as a member its
    argument covers. Nearest rival, a manifest key with a check, whose question slice 2's issue
    keeps; the item-by-item opt-in is judged with it;
  - the status line of each crate, citing the head; nearest rival, the heads alone, which an agent
    editing a crate does not read, `argument@consumer-interface@arg-13`: a head of its own where an
    entry test passes, otherwise a line of the harvest's commit message;
  - a re-exported item is consumer interface at the path the consumer uses, with every public method
    of its type; nearest rival, the crate that defines it as the interface crate,
    `argument@consumer-interface@arg-50`: a head of its own where an entry test passes, otherwise a
    line of the harvest's commit message.

  `#consumer-interface-record → consumer-interface-recorded-in-heads, crate-status-line-cites-the-interface-head, re-exported-item-is-interface-at-the-consumer-s-path`,
  each of the last two only where its head is written; slice 2's root head is another of its
  entries.
- `thread@consumer-interface@internal-change-no-shim` and
  `thread@consumer-interface@internal-item-marking`: each earns a head in the agent-skills design
  subdocument development.md only where an entry test passes, since an instruction stated in one
  skill has one site, by test 2; otherwise its reason is the `%%` line beside it. Cites
  `design@agent-skills@split-reach-rule` and changes no word of it. `#internal-change-no-shim → internal-change-keeps-no-shim`
  and `#internal-item-marking → internal-status-marked-by-scope`, where a head is written; no entry
  otherwise. The marking's losing alternatives, a sentence on every item and `#[doc(hidden)]`, are
  judged by the recording tests.
- `thread@consumer-interface@installed-or-local-scope`: its decision, the rule installed now and
  the procedure later, is judged by the entry tests;
  `#installed-or-local-scope → consumer-rule-installed-before-release-procedure` where a head is
  written, no entry otherwise. Its later part is
  `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`, which the
  harvest updates: such a procedure's changelog steps read the consumer interface each project
  records, and the versioning and publishing policy stays with each project, per
  `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`. Its losing
  alternative, waiting for a shipped procedure, is judged by the recording tests.
- `thread@consumer-interface@consumer-goals-asked-at-goal-setting`: two decisions, whose nearest
  rivals differ: the questions in goal-setting's step 1 over setup, rival paragraphs in the setup
  skill; and guidance over a rule, rival a binding "must". Each is stated in one skill, so its reason
  is the `%%` line above step 1, unless an entry test passes, and otherwise it is a line of the
  harvest's commit message;
  `#consumer-goals-asked-at-goal-setting → goal-setting-asks-the-consumer-questions, consumer-questions-are-guidance-not-rules`,
  each only where its head is written. Its losing alternatives, setup paragraphs and a binding
  "must", are judged by the recording tests.
- `thread@consumer-interface@consumer-scope-in-goal-review`: the Migration entry, no head unless an
  entry test passes, `#consumer-scope-in-goal-review → consumer-scope-met-at-pin-move` where one is
  written; the losing B is judged by the tests for a losing alternative.
- The losing alternatives of the milestone document that its harvest row gives this slice, each
  judged by the recording tests for a `rejected` entry.
- The premortem's causes 2 and 3, judged as tripwires by the standard of
  `skill@knowledge-architect-decision-recording@ruled-tripwires`.
- The mapping above, `#<thread> → <entry slug>`, in the harvest's commit message.
