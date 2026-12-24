# Review of the migrated Methodology record

## Verdict

The migrated subjects on planning, verification, tool responses, investigation
and review are largely accurate. Nearly every historical claim I traced matched
its commit, report or measurement, and the new text restores reasons that
a46f8d371 had reduced to a phrase.

Five passages deserve repair before the record is relied on. One presents as
settled a page format that conflicts with an agreement reached two days after
the format was built. One can be read as relaxing an essential responsibility.
One keeps an older ranking of what a transcript reviewer protects and omits the
later one. One describes a retired rule as stricter than it was. One explains a
way of working that no shipped method teaches, without saying so. Six smaller
points follow.

## What was examined

The subject is revision 4eed9e6cb, which was HEAD when the review started, compared
with a46f8d371. HEAD moved to 41465d6f7 during the work. That range changes one
citation in independent-scrutiny.md and two issue introductions within
Methodology. None of the findings below is affected.

Paths under “design” below are relative to
crates/knowledge/methodology/docs/design. Older material is written as
`REVISION:path`. Line numbers for current files refer to 4eed9e6cb.

I read eight design files in full, namely the planning, verification, component,
tool response, scrutiny, investigation, audit and working-with-owners files, and
compared them with a46f8d371. For design-discussion-with-the-owner.md I read the
changes only. I also read the six introductions to the register and its areas,
seven of the eight published methods (all but Author) and the changes to
handbook sources. I followed the owner discussion by topic only.

## Findings that warrant a repair

### 1. The page format conflicts with a recorded agreement

**Fact.** `former design bounded-answer (methodology)` (tool-responses.md:24–29) says to
repeat the span, the sizes and what comes next at both ends of each page. The
renderer does this, with a digest, ranges and byte counts
(crates/knowledge/methodology/src/delivery.rs, in `Document::page`).

The owner later agreed to something different for bounded responses. The
agreement is recorded at `3cf8078f3^:docs/working-design.md:1220–1231`.

- Put a completion indicator at the end.
- When more remains, replace it with an instruction for continuing.
- Keep precise positions and content identities out of the ordinary prose.
- Avoid asking a reader to verify byte counts or digests.

| Date | Event |
| --- | --- |
| 17 December 2026 | c3fe2e0fe and 0f271660a build the pages with markers at both ends. |
| 19 December 2026 | 39ca36a2c records the agreement. |
| 19 December 2026 | bf30a16a4 makes files the main way to read methods and applies the agreement to “dynamic results”. |
| 20 December 2026 | 3cf8078f3 closes the plan holding it. |

The MCP pages for operations and the journal are the dynamic results that
remain. I found neither the agreement nor a decision to reverse it in the
design record or an open issue.

**How it was missed.** The saved report on this area raised the question for the
owner and called its scope unclear
(docs/plans/engineering-knowledge/material/migration/method3.md, first question
for the owner). The sentence about dynamic results answers much of that doubt.
The discussion report (docs/plans/engineering-knowledge/migration-report.md:214–218)
summarises that study without carrying the question forward.

**Consequence.** A maintainer reads the visible digest and byte counts as a
considered choice. The section “When would less be enough?”
(tool-responses.md:74–80) makes simplification wait for harnesses to report
truncation. The agreement already asked for less.

**What could justify the present format.** In the trials one harness kept only
the first lines of a large result, so an indication at the end alone would never
have reached that reader. That is a sound reason to reopen the agreement. It
does not show that anyone did.

**Repair.** Take the choice to the owner with that evidence. Until then, state
the agreement in the subject and mark the difference with
`tag:implementation-gap`, or say that the agreement is being reconsidered. The
protection against joining two answers is compatible with either outcome,
since the cursor can carry the identity.

The omission predates the migration, because a46f8d371 did not mention the
agreement either. The migration strengthened the argument for the other side.

### 2. Telling the owner can look like enough to skip a responsibility

**Fact.** `design@methodology@check-the-account-the-owner-received`
(independent-scrutiny.md:491–496) says that a session leaving out an essential
responsibility should tell the owner. It then calls the need for a separate
reader after a short agreement an open question.

The shipped rule asks for more. A contributor follows the responsibility unless
the owner has deliberately decided to depart from it in this case
(AGENTS.md:120–122). Review makes transcript review essential when a design
discussion concludes (.knowledge-architect/handbook/methods/review.md:13–14 and
203–207).

**Consequence.** A maintainer or reviewer could accept an omission because it
was disclosed. The question could also be taken to suspend the requirement for
short exchanges. The same subject says a few lines earlier that the obligation
does not depend on the number of messages.

**Authority.** I found no agreement that disclosure can replace the owner's
decision. The owner confirmed the responsibility after a genuine design
discussion and exempted ordinary clarification. The gap between those two cases
is a fair question for the owner.

**Repair.** Say that the responsibility applies today, that departing from it
takes the owner's decision, and that disclosure helps when an omission is found
too late. Present the question about scale as a possible change to the rule.

### 3. The main reason for transcript review is missing

**Fact.** The owner gave first priority to checking that the work agrees with the
account they received. Recovering other valuable knowledge came second. See
`3cf8078f3^:docs/plans/project-foundations/review-audit/README.md:96–100`. Lines
136–141 give the primary reason. An owner directs later work from what they
learnt in the conversation. The record and the implementation can agree with one
another and still differ from that understanding.

The shipped method follows this order (review.md:219–220). The migrated subject
explains neither the order nor the reason. It opens with three concerns, the
first being whether the agent forgot something (independent-scrutiny.md:434–439).
It then reports that the owner wanted more attention on what was forgotten than
on small additions (lines 468–469).

That last ranking is genuine and comes from
`v0.12.0:crates/agent-skills/docs/design/reviews.md:510–513`. It compares
omissions with harmless additions. It says nothing about omissions against a
misleading account.

**Consequence.** Someone revising the transcript role from this subject could
put lost knowledge first and believe the owner asked for it. A reviewer might
also stop once the record and the code agree, which is the case the primary
reason warns about.

**Repair.** Add the later priority with its reason and keep the older comparison
within its scope. The same source explains why a closing examination comes after
other findings are handled. An earlier reading cannot show what became of them.
The method offers that timing at review.md:234–235 and the subject gives no
reason for it.

### 4. The retired verification rule was less strict than described

**Fact.** `design@methodology@weighing-investigation-results`
(participation/working-with-owners-and-agents.md:169) says we used to require a
separate session to verify every returned conclusion. The investigation subject
calls it a “second verification” (investigation-and-review.md:331).

The v0.12.0 rule let the dispatching session do the check itself. It also said
that one verification was enough and stood for that session's own. See
`v0.12.0:crates/agent-skills/content/PRIMER.md:327–331` and
`v0.12.0:crates/agent-skills/docs/design/dispatching.md`, under
“at-least-one-independent-verification”. The a46f8d371 wording of the
investigation subject said “independent verification”, which was closer.

**Consequence.** The migrated text introduces checking by the main session as
though it were a relaxation (line 198). The real change was dropping the
obligation to check every conclusion the work acted on. Someone weighing a
return to the old rule would overestimate its cost, and would not learn that it
already had a limit.

**Repair.** Say that every returned conclusion had to be checked by someone
other than its author, that the main session could do it and that once was
enough. The owner's description of the requirement as excessively costly and
procedural is accurately quoted and still explains the change.

### 5. No shipped method teaches the main session to carry its own work

**Fact.** `design@methodology@session-carries-its-own-work`
(planning-and-implementation.md:393–433) explains at length why the main session
keeps implementation. At v0.12.0 the primer taught this directly
(`v0.12.0:crates/agent-skills/content/PRIMER.md:300–306`). I searched AGENTS.md,
the published methods and references and the repository guide for equivalent
advice. The nearest passage is about searches and investigations
(.knowledge-architect/handbook/methods/investigate.md:491–502). No handbook
source cites the subject.

**Consequence.** A maintainer would assume that adopters receive this advice.
The neighbouring subject on optimisation has the same condition and handles it
well, under “This advice does not reach adopters today”
(verification-and-builds.md:366–372).

**Uncertain.** I found no recorded decision to drop the instruction or to keep
it. Delegation of investigations was discussed and restored. Implementation was
left for later in `issue@methodology@cost-of-implementation-delegation`.

**Repair.** State that the handbook is silent on delegating implementation. Ask
the owner whether that is intended. I would not mark an implementation gap
without an agreement to deliver the advice.

## Smaller corrections

### 6. An exception for goals was lost with the rule on wording

The subject says that a refinement in the agreed direction is ordinary work
(independent-scrutiny.md:463–469). Its source made one exception. A goal worded
more strictly than the owner intended is a finding, because a goal binds
outright and can rule out work the owner never meant to exclude. See
`v0.12.0:crates/agent-skills/docs/design/reviews.md:555–558`.

The goals subject explains the danger of narrowing a goal
(project-knowledge/setting-and-reviewing-goals.md:17–21). A reader of the
transcript subject has no pointer to it. One sentence with a citation to
`design@methodology@goal-one-meaning-any-breadth` would be enough.

### 7. One reviewer examined the squash change

The account of the omitted transcript review says that “the reviewers” it
commissioned worked from a summary and that “one of them” disproved the
workaround (independent-scrutiny.md:486–489). Two reviewers served two different
changes. Only the second received the summary of the squash agreement. See
docs/plans/engineering-knowledge/smoke-test.md, “What did independent review
actually cover?”. The present wording suggests that several readers met the false
claim and most let it pass. Use the singular.

### 8. Two owner statements became broader or firmer

| Current text | What the source supports |
| --- | --- |
| Reviews for adverse conditions combined with compulsory mutations to produce overly robust code (verification-and-builds.md:100–101). | The owner limited this to logic that is not pure and described a tendency. They also said that losing data under adverse conditions can sometimes be acceptable. |
| The owner found the experiments worthwhile (verification-and-builds.md:261–262). | Asked whether the volume of mutation testing suited this case, the owner leaned towards yes. |

The first matters more. A reader deciding how far to harden a pure function
could cite the owner for a view they did not express. The subject correctly
labels its own restriction to unsupported use as an interpretation. A more
useful account exists at
`3cf8078f3^:docs/plans/project-foundations/implementation-practice/README.md`,
under the heading on experience informing verification and review. It asks what
Git promises under the same conditions and what further reliance the wrapper
invites. It allows loss where the conditions are excluded and no stronger
promise is made, and asks for an explanation where the exposure could surprise
an ordinary caller.

### 9. Known ways to break the separate builds were dropped

`design@methodology@release-maintenance-build` tells a reader where to look if a
gate rebuilds the maintenance program in release with different inputs
(verification-and-builds.md:330–332). The older account named the cases. The
check and commits gates already run that program in release, so Cargo compares
its inputs each time. A profile setting passed only through `--config` to the
outer Cargo makes them differ. So would an exported `RUSTC_BOOTSTRAP`, which the
gates now remove from child processes. See
`v0.12.0:crates/agent-skills/docs/design/project-configuration.md:1031–1056`.
Both gates are still in the recommended Rust list in crates/gates/src/gates.rs.

Someone diagnosing the Windows failure would have to rediscover these. Two
sentences would preserve them. The scrub has its own subject in
crates/gates/docs/design/general.md, which explains it by false passes on
nightly features and does not mention this second benefit.

**Discoverability.** Nothing outside saved plans cites this subject. The
generated aliases in crates/create/src/scaffold/cargo-config.toml carry
`--release` with no explanation, while this repository's own .cargo/config.toml
explains it. A maintainer of the scaffold could remove the flag to speed up
edits and pass on Linux. The gap existed at a46f8d371.

### 10. A request points to an activity that may not happen

The audit area says the transcript reader asks for an unknown entry to be
reported as a finding on the checker (audits-and-retrospective-learning.md:78–82).
The message actually says to report it “in the retrospective”
(crates/transcript/src/inventory.rs:335). Retrospectives are now occasional, as
the next subject explains. A reader with none planned has nowhere obvious to
send the finding.

The discussion report mentions the general question. The design presents the
route as working and leaves out the destination. Name it there, and consider
changing the message to point to the owner or an issue.

### 11. A cursor limit became less precise

The migrated text says that a budget too small for one character is refused with
a size that would work (tool-responses.md:64–66). The earlier text said that this
size covers one character and that larger offsets can make the labels grow. The
code agrees with the earlier wording. A caller who adopts the suggested minimum
could make slow progress and be refused again later. This affects library
callers only, since the MCP server uses the defaults.

## Changes in authority

| Change since a46f8d371 | Assessment |
| --- | --- |
| Verification of returned conclusions is proportionate to the decision. | Agreed with the owner. The history needs the correction in finding 4. |
| Early scrutiny is offered and never required. | Faithful. The introduction and Review say the same. |
| Disclosure of an omitted responsibility. | Unsupported if read as permission. See finding 2. |
| Existing mutation recipes are cleaned up when a change touches the test. | Reasoning by the author. The saved report says so and the design does not attribute it to the owner. Acceptable. |
| Leaving permissions to the operator while reserving decisions to the owner. | Faithful to the previous text, with a clearer distinction. |
| Author, Implement and Record received small additions. | Consistent with the owner's agreement that retired rules can live on in examples. The new Record wording for a completed gap protects declarations that the previous wording could have removed. |

## Challenges the record withstood

- **Historical figures.** The audit classification of 38 findings, the 14 of 40
  intake findings, the duplicate classification of about 2.1 million tokens, the
  five items returned by a partition by file and the 198 passing tests all match
  their sources.
- **Commits used as evidence.** I read c590b21c7, 64d050636, fecf832ea,
  102e30b5b, b3b88e719, e60d9a851 and de71002d7 against the claims that cite
  them. The claims hold. In c590b21c7 the changed table is indeed inside the test
  module.
- **Token arithmetic.** Plain ASCII reaches 14,800 bytes at 4,934 estimated
  tokens. Text at three bytes per character reaches 5,000 tokens at about a third
  of the byte allowance. Both statements in the record are right.
- **The byte limit.** The new account correctly separates a cautious allowance
  from the transport trial. The earlier text had merged them.
- **Paging.** The server keeps one document for operations and one for the
  journal, and a page request runs nothing
  (crates/cli/src/cli/workflow/server.rs, in `paged`).
- **Documentation lints.** No published role relies on them. The measurement on
  cargo 1.99.1 is in `v0.12.0:crates/agent-skills/docs/design/development.md`.
- **Repairs reviewed again.** The added explanation that a second reading
  happened only because the first reviewer was lost is supported by the v0.12.0
  issue the subject names.
- **Citations.** Every design, grounding, issue, goal, principle and assumption
  cited from the files in scope has a definition. I checked this by searching
  for identifiers. I did not run the project checker.

## Gaps

- I ran no tests, gates or builds. Claims about behaviour rest on reading the
  source.
- The owner discussion was searched by topic. An agreement phrased in unexpected
  words could be missing, including a later one that bears on finding 1 or 5.
- Findings 2 and 8 rely partly on that saved discussion, which is kept locally.
  The committed sources above support the main point of finding 2.
- I did not repeat the measurements on optimisation levels, Windows or harness
  truncation.
- The delivery and authoring subjects were read only where these topics touch
  them. Another review covers earlier parts of Methodology.
