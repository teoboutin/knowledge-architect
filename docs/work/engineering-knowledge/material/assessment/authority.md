# Transcript check of the attribution guidance, Q1442 to Q1447

This covers the exchange of 22 December 2026 and the changes after 12ce95627
up to 5977b26e4. Paths start at the repository root. Line numbers refer to
5977b26e4. L numbers locate messages in the archived exchange.

## Conclusion

The guidance carries out what the owner agreed at Q1445 to Q1447, and the
repair preserves the qualification found missing by the earlier judgement
review. I found nothing that must block integration. One rewritten passage
in Recording deserves a small repair because it narrows an earlier
instruction. One sentence in the working document slightly overstates the
owner's words.

## Findings

### 1. Recording now asks for conditions only when the owner made a ruling

**Kind.** Demonstrated narrowing of an instruction. Its effect on a
contributor is a risk I have not observed. Minor.

At 12ce95627, Recording said “When an owner settles a tradeoff, preserve the
reasoning and the conditions they accepted.” The replacement at
`.knowledge-architect/handbook/methods/record.md:493-505` mentions conditions
only in “For a ruling”. For an approved recommendation it says that ordinary
agreement can stay in the discussion history.

**Case.** An agent recommends caching results. The owner replies that this is
fine as long as a user can always force a fresh calculation. A contributor
classes this as approval of the agent's recommendation, records the reasons
for caching and leaves the reply in the history. A later contributor removes
the way to force a calculation without learning that agreement depended on it.

The new transcript brief treats this as a defect. It asks whether someone
could “miss a condition the owner attached to agreement”
(`.knowledge-architect/handbook/roles/transcript.md:29-32`). The design record
also asks authors to preserve “the reason, the scope and any express limits”
of an approval
(`crates/knowledge/methodology/docs/design/participation/design-discussion-with-the-owner.md:97`).
The reviewer is therefore told to look for a loss that the author is no
longer clearly told to prevent.

**What limits it.** A careful reader may decide that conditional agreement is
not “ordinary”. Recording also asks for the limits of a design. Q1447 proposed
leaving “ordinary approval” in the history and did not discuss conditions, so
the owner was not told of this narrowing.

**Possible repair, assessed separately.** Say that a condition the owner
attached to agreement belongs with the choice. This need not turn the approved
solution into a ruling.

### 2. “A central purpose” is stronger than what the owner said

**Kind.** Minor imprecision in attribution.

`docs/plans/engineering-knowledge/foundations.md:40-41` reports that the owner
recalled this protection as “a central purpose of transcript review”. The owner
said the reviewer “is in good part meant to avoid that” (L106504). The word
“central” comes from the agent's later summary, which speaks of “the central
protection of the old methodology” (L106556). The owner agreed to three
numbered proposals after that summary, which does not make the word theirs.
Using “in good part” would settle it.

## Opportunity

The owner gave one more piece of history. The instructions about rulings “had
to be quite extensive to avoid that” (L106479). The agent proposed recovering
the protection without the elaborate classification, and the owner agreed.
Neither the new account at
`crates/knowledge/methodology/docs/design/investigation-and-review/independent-scrutiny.md:475-496`
nor the working document says that the short guidance replaces instructions the
owner considered necessarily extensive. Someone who sees the problem return
would benefit from knowing that. It survives only in the archived exchange.
One sentence in the design subject would be enough. Nobody has yet observed
whether the shorter form suffices.

## What withstood examination

- **Q1445.** The question put to the owner appears almost word for word in the
  transcript brief, at `roles/transcript.md:23-27` under the handbook directory.
  It also explains how an exact quotation can mislead.
- **Q1446.** The reverse error is covered at lines 29 to 32 of the same file.
- **Q1447.** Recording asks for the reasons behind a choice and names outside
  knowledge, preferences and rulings as contributions worth attributing. The
  one gap is finding 1.
- **The earlier qualification.** The approval row now says to bring consequential
  departures back to the owner while they can still shape the choice. It appears
  in AGENTS.md:137, the shared source and all eleven worker briefs. The previous
  row's wording is gone from all of them. The word “consequential” remains, so
  routine details do not need approval. The Design example at `methods/design.md:150-155`
  covers a better alternative when the original would still work, which was the
  case the review raised.
- **The other earlier findings.** The owner's own reason at Q1441 is now
  recorded separately from the agent's argument. The continuation has retrieval
  instructions, and its commit search finds the intended archive. The committed
  review is identical to the original report.
- **The archive.** The selection at 128c42a9f is identical to the supplied
  exchange and includes the progress messages. Its removal from the next tree
  is stated in the plan.
- **Historical rationale.** The design record attributes the account of approvals
  becoming rulings to the owner. It presents the influence of training as a
  suspicion, matching the owner's “seemingly”. “Reasons to stop exercising
  engineering judgement” paraphrases the owner's stronger statement that
  agents could not contribute. The meaning is compatible.
- **The audit figure.** “About two in five” matches
  `crates/knowledge/methodology/docs/grounding/workflow-experience.md:287-288`
  and the entry `head-cites-every-owner-ruling` in the v0.12.0 record. That
  source covers design entries from one week. The new account correctly says it
  does not show how many approvals became constraints.
- **The old reviewer.** The v0.12.0 transcript reviewer did check attribution.
  It said a ruling is the owner's only where the owner's words gave it, and it
  also checked for relaxed rulings. Both directions survive. It listed “a
  condition” and “a cost accepted” among things to recover, which supports
  repairing finding 1.
- **The agent's account.** The agent told the owner at L106556 that the rationale
  was in the design register. Commit 66df5f6f6 precedes that message.

## Coverage and limits

I read the supplied exchange in full, the changes in the three commits, the
complete Recording and Review methods, the transcript role, the affected
design subjects and grounding, and the relevant parts of the v0.12.0 reviewer.
I compared the approval row across the generated files by text.

I ran no builds, tests or `klarch` commands and did not verify the reported
gate results. I relied on the supplied verification of the exchange against
its native source. The exchange ends with the owner's agreement at L106566, so
I could not check what the owner was told about the final edits afterwards. It
cannot show what the interface displayed. The earlier Foundations and
Assessment work was outside this check.
