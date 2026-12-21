Most of the owner's reasoning about mechanical enforcement, silence and checker success already survives in `design@knowledge@choosing-structure`, `design@knowledge@explicit-knowledge` and nearby subjects. Three owner arguments are missing from both, and two useful sentences were dropped when the principles were consolidated at 64a2423b9. Several cases remain genuinely open.

## What survives, matched to the agreements

- **Q702–714:** tags with a controlled vocabulary; select by heading, read and cite by subject; several tags per heading; no inheritance.
- **Q777:** report a declaration whose reserved syntax shows the author's intent but which has no effect where it was written.
- **Q820:** report a malformed marker, but don't guess whether ordinary prose was meant to declare reliance.
- **Q1248:** small judgement calls add up across a whole task.
- **Q866:** classify only when a tool can use the category. The text about not classifying passages by their benefits carries this.
- **Q774:** the owner agreed with a limit: "at least for the parts that argue the necessity of mechanical enforcement. This is completely independent of any implemenattion" (L68709). The Knowledge README sentence about keeping the reason for enforcement in the shared area reflects that limit.
- **Empty searches:** the line "an empty selection can establish at most…" comes from L65340–65349. A tag search misses the old `candidate-rule-silence` warning both as a v0.12.0 tripwire and in its current prose form in `design@model@at-span-candidate-rule`.
- **Q1253:** execution, coverage and validity now live in `principle@incomplete-verification`, and the checker's promise in `design@check@meaning-of-a-pass`.

## Agreed but absent from both subjects

1. **Why rigid structure beats judgement (Q691, L63915).** The owner said that every item left to judgement "accumulates and increase[s] the chance that this freedom of judgement is misapplied on other subjects, and that a responsibility … gets forgotten." He added "Prefer a rigid shape that cannot be 'wrong' over a freedom that leaves uncertainty in the meaning," and that knowledge lies "in the way in which text refers to other texts." choosing-structure keeps the cost of attention but loses the second harm: forgotten responsibilities and judgement misapplied elsewhere. It also loses the aim of making as much meaning as possible mechanically identifiable.
2. **Why optional structure fails (Q692).** "If optional, no one bothers … agents will judge that out of scope … and find a workaround. Then we need a costly agent reviewer." The f08f7f97d principle kept this as "inventing a workaround". The example was dropped at 64a2423b9. Groups later merged into areas (Q964), but the argument still applies to any optional identity or field.
3. **Refuse a weaker spelling when a stronger one keeps more meaning (Q697, agreed L63966).** The agreed wording was "eliminate ambiguity about the declared meaning while preserving judgement about which meaning applies". The current conventions principle only says "require a single spelling when alternatives express the same thing", which is a different test.
4. **The controlled vocabulary has a second purpose (Q708, L65228).** It lets the methodology explain what each tag is for, and "if free they would serve little purpose above the titles themselves." The current text gives only the misspelling reason.
5. **Recognising an intended relationship versus inventing a new one (Q1249, agreed L91451).** Recognising one that authors already intend can justify stricter syntax. A new kind needs an argument about what readers gain. Today this is only implied by "For a distinction the model already carries".

## Dropped at 64a2423b9 (from the old `purpose-of-structure-and-citations`)

- "Check whether a tool can actually establish the property a reader might infer from its verdict." This is partly covered by the meaning-of-a-pass pointer and `principle@incomplete-verification`.
- "A spelling that resolves correctly can still lose a useful route if a reverse lookup overlooks it." This comes from the L64039 finding that Markdown links passed the checker but didn't appear in reverse lookup. I found no current home for it in either subject.

One more thing to know: at L63957 the agent said it had added a three-way table to `structure-for-judgement`. The table separated implicit meaning, explicit meaning and meaning established by construction. No committed version from f08f7f97d onward contains it. This is the agent's framing, not an owner ruling.

## Related agreements to keep in view

- **Three kinds of validity (Q1005, L78058).** Structural, relational and semantic validity, plus "the model owns validation of its own invariants" (Q1004) and "the register is the unit of structural validity" (Q1003). I found no current record text naming the three kinds. Plans mention structural validity only in passing (`investigation.md:484`).
- **Q1002.** The owner wants only limited support for exploring an imperfect record, because a mechanical repair is cheap.
- **Q744.** A successful listing establishes what was found; the checker judges validity.
- **Success versus validity (L44426, during the Q601 exchange).** "Our methodology must not blur that distinction." This was said in a worker-observation context.
- **Q905 (L75121).** The owner said earlier misconceptions about mechanical correctness versus semantic judgement "poisoned the workflow". The overstated help text he cited no longer appears in the tree.
- **Q1074 (L84122), a counterweight.** No mechanical isolation, because a guarantee "too hard to guarantee properly" leaves an agent working "under false belief". Neither subject says when *not* to enforce.
- **Completeness (L41983 and L96173).** "The point of partitioning must not equal exhaustiveness." Investigators judge their own scope and reviewers search outward. This matters for "When readers need every item": the list of subjects must be complete, but nobody has to read all of it.

## Unresolved cases (leads, not agreements)

- **Plan items named with a hash (`recording-tools.md`, Q1247 trial).** The checked form made the reference visible. Whether a new diagnostic would help remains open.
- **Bare identifiers.** A match can't establish intent, and area names stay outside the lint (Q751).
- **Numbered instructions.** The plan defers giving individual steps their own identity.
- **Project-defined tags.** Q708 said they could eventually be declared in the manifest. Q1317 and `custom-subject-registers.md` keep project classifications (Thaum statuses) local pending investigation.
- **Protecting generated files from direct edits.** Deferred (Q1232).
- **The plan's open question in `recording.md` around line 60:** "What would justify calling a selection complete?" No owner answer goes beyond L41983 and L96173.

## How I checked, and the gaps

I read the owner conversation through dispatch (L97432) with the journal transcript helper. Its stated omissions are tool observations, context messages and one call with no recorded result at L97448. I searched all owner messages for the themes and indexed the numbered questions (numbering restarts before Q100; I cite only the later, unique sequence). I read Q684–720, Q766–786, Q819–820, Q999–1006 and Q1243–1258 in full, plus the replies listed above. I traced both subjects through commits 52ca4229a, f08f7f97d, 64a2423b9 and f2b6d257c to the input revision, and read the relevant parts of `recording.md`, `recording-tools.md` and `recording-foundations.md`.

Gaps:
- I didn't read earlier sessions' transcripts or the six model-recovery reports. They're cited at L65122 under `.knowledge-architect/state/knowledge-recovery-*`.
- I didn't reread every agent turn between the clusters, so a later qualification phrased without my search terms could have been missed.
- Q719, Q1152 and Q383 got only "agreed on all" style or indirect replies.

Verbatim owner quotes and the line anchors are in `supplements/what-tools-can-establish-owner-discussion.md` in scratch. I made no edits in the checkout; the temporary transcript dump is deleted and nothing is still running.
