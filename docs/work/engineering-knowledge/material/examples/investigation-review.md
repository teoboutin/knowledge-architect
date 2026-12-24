# Examples in Investigation and Review

Revision 838845287. `I:n` is a line in the published `methods/investigate.md`, `R:n` in `methods/review.md`. Edits belong in the sources under `crates/knowledge/methodology/src/handbook/bundle/`.

## Conclusion

Keep most of the examples. The strongest ones contrast two cases that look alike but need different treatment, or show a check that passes falsely.

| Action | Passages |
| --- | --- |
| Fix first | The assignment list at R:70-89 can suggest less review than the method requires. The import table at I:217-226 changes a premise without saying so. |
| Clarify | R:201-203 (move), R:257-261, R:177-180, I:356 |
| Remove | I:83-85 |
| Replace with the lesson it only implies | I:58-61 |

I identified no example that belongs only in the design record or plan. Two reasons behind existing examples are missing from the design record (see the end).

## Who reads what

- **An assigned investigator** is told to read all of Investigation (`roles/searcher.md:3-5`). Its role already supplies the opening story about empty fields.
- **The main session** is told to read methods in full. However, Design and Planning link to Investigation as a whole file, for three different sections. Someone following those links may read only one section, so each section needs its own premise.
- **A reviewer** is not told to read Review. The roles point to the methods governing the work being judged and carry their own examples. Examples in Review should therefore teach choosing readers, briefing them and handling findings. They mostly do.

## Protect

**A finding settles one question and leaves a similar one open**

- **Partial dataset, I:369-384.** Without it, I would accept "I reproduced it" as explaining the user's files. The example separates what the importer can do from which run wrote these files. An earlier review caught a draft that blurred this (`material/recording/discovery-record.md`, finding 6). Design continues the same case at `design.md:235`, deliberately.
- **Ignored samples, I:235-247.** The tool finding stays true while its use fails. The new-release case then varies the other condition. The abstract advice to "compare the conditions" would probably lead me to check only the version.
- **Four questions about citations, I:184-189.** One tool, four different burdens of proof. This answers the owner's observation of repeated source inspections. Whether it reduces them is unknown.

**The obvious check passes falsely**

- **Report after cleanup, I:191-197.** A file can remain readable after release until the slot is reused. An earlier draft of this example was itself unsafe and could pass falsely (`material/investigation/verification.md`).
- **Export column, I:406-427.** A script that reads column seven by position never names it. The general advice to "use a different starting point" does not suggest that route.

**The topic stays the same but the constraints change**

- **Parsed-file cache, I:313-345.** Searching for "cache" misses a promise about outside edits. Keep both halves together. Design's one-line version (`design.md:187`) prompts the question, and this passage teaches how to pursue it.

**Techniques a reader would otherwise have to invent**

- The build-system comparison (I:268-277) and the declared subset of files (I:289-292).

**In Review**

- **Representation before several importers, R:37-42.** It shows early review without implying a separately mergeable piece.
- **Broken link versus link generator, R:281-286.** It gives permission for a direct check and shows when that permission ends.
- **Overstated review claim, R:196-199.** It restores a criterion that an earlier edit had dropped (`material/review/working-history.md`, finding 1).
- **Sample file, R:201-203.** The same topic either does or does not settle a design question.

## Fix first

### R:70-89 can suggest too little review

The list is introduced as illustrations, but its bullets are imperatives. Two counterexamples:

- **A small fix, or an issue alone, that settles a design question with the owner.** The bullets suggest one reader. R:13-14 requires transcript review, "including when only the record changes".
- **A substantial plan that contradicts a recorded assumption.** The bullet names cold and transcript readers. In an earlier trial, a plan could satisfy both and still conflict with the record (`material/across/handoff.md`, F2).

*Contrary evidence:* the requirement is stated earlier, and R:189-193 repeats it. A full reader can reconcile them. Someone who goes straight to the list may not.

Suggested lead-in:

> These examples illustrate ways to combine or separate responsibilities. If you settled a design question with the owner, arrange transcript review as well, however small the change.

For the plan bullet, add:

> Ask one reader to compare the plan's next step with the goals, assumptions and designs it touches.

The specification bullet (R:79-85) is guidance rather than an illustration. Give it its own paragraph so trimming examples does not remove it.

### I:217-226 changes the premise silently

The introduction says an empty field means no reading. Here it "could mean" an incomplete transfer. That doubt is useful, but a reader could take it as a contradiction. "Gap" is also ambiguous. In the earlier trial an archive left out the row entirely, and a campaign with half its readings missing appeared complete.

| Now | Suggested |
| --- | --- |
| Why did the import fail? | Why did the import fail? You have only the file the importer received. |
| A live export and an archive might use different conventions. | A live export might leave the field empty while an archive omits the whole row. |
| If the original row already contains a gap | If the field was already empty in the instrument's original row |

Keep all three rows. They cover diagnosis, design fit and an external fact.

I:540-541 returns to live and archive exports more than 300 lines later. It still works alone because the general test comes first. No change needed.

## Remove or replace

- **Remove I:83-85** (fixture and scientist's guide). The table above it already asks which cases would become indistinguishable and whether a test protects an intended outcome. The introduction and `implement.md:204-212` carry the full case. The loss is small: it shows a test and a user guide answering different questions.
- **Replace I:58-61** (two importers). The introduction already warns that a second instrument may differ. The historical study found that the older lesson "one confirming case is no convention" survives only as this illustration (`material/investigation/history.md`, 6.1). Suggested text:

> One matching implementation shows that an approach is possible. Before treating it as a convention, look for a use with different constraints or a deliberate exception.

*Contrary evidence:* the example also separates a shared duty to report gaps from each importer's ability to recognise them. If you value that, keep one sentence of it after the general statement.

## Clarify or move

- **R:201-203.** Move it directly after R:193. It explains when a discussion settles a design question. Commit 0849eb501 inserted the paragraph about work *outside* design discussions between the two.
- **R:257-261.** It comes from a real reversal and deserves its place, but it is too compressed to follow without the history. Suggested text:

> Suppose a command belongs in another tool. Moving it there might require a library to export a function for that one caller. Widening the interface is a new choice, and the original investigation may have set it aside. If the move needs no new interface, the earlier conclusions may still suffice.

  Investigation, Design and Review all teach this idea, each at a different moment. I would keep all three.
- **R:177-180.** "Why the action was missed" refers to an action nobody has mentioned. Start with one, such as "a worker released its checkout without saving the report".
- **I:356.** The Surprise example does not say what was surprising. An earlier reader reported this and it is still there. Try "Git reported failure but had already registered the worktree."
- **I:131.** Optional. `issues missing` reads like a subcommand for listing missing issues. A term such as `timeout` avoids that.

## Difficult judgements

- **Discovery table, I:354-365.** At about 285 words it is the largest block of examples. Most of its questions work alone, which argues for cutting the example column. Against that, the owner saw sessions preserve helper names while missing consequential discoveries, and the examples show what matters. I would keep it and fix the Surprise row. The text already says no inventory is required.
- **Instrument export, I:477-485.** It overlaps the searcher role, so an investigator meets it twice. The main session may never open that role and needs it to write the brief. Keep it.
- **Independent derivation, R:123-128.** The last row, about reporting instructions, serves this project more than most adopters. It is the first candidate if space matters.

## For the design record

- **Origin versus capability.** Record why the partial-dataset example ends with an open question. A later editor could cut that sentence as hedging.
- **Leftover files.** `design@methodology@testing-an-answer` explains following a property to its use. It omits the false pass from a file that survives release. A source comment beside I:191-197 would suffice.

The review counts, archive trial figures and draft history should stay in the design record and plan. They support the choices but do not help a reader apply the methods.

## Coverage and limits

- **Read in full:** both published methods, and the plan's investigation, review and cross-method chapters.
- **Read in part:** Authoring's guidance on examples, the governing design subjects, other methods and roles, earlier reports and selected commits.
- **Observed:**
  - The search and review launch examples both produced previews. No worker was launched.
  - Lookup by file path and by issue title worked. `design@parser@invalid-input` resolves to nothing here, as expected for an invented parser project.
  - Git's file listing omitted an ignored sample in a scratch repository.
- **Predicted:** every claim about what a reader would infer. My with-and-without comparisons were reasoning by one reader who already had the introduction. I ran no fresh-reader trial, and nothing here shows how often a misreading occurs.
- **Journal:** I ran one search, although no journal helper was supplied. It listed assignment titles from parallel investigations. I opened none of their reports and used nothing from them.
- **State:** I made no project edits, and nothing is still running.
