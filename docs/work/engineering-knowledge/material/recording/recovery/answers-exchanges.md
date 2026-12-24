# Owner discussion behind choosing-structure and explicit-knowledge

Source: `./journal transcript --conversation` for family
CODEX_THREAD_ID=01a27ad6-b575-76d1-a4c6-9d7154ca0a42, read through native
line L97432 (dispatch of this search). Anchors are native line numbers
(Lnnnnn) and agent question numbers (Qnnn). Owner text is quoted verbatim,
including typos. Question numbering restarted early in the session (before Q100);
every Q cited here is from the later, unique sequence.

Subject commits checked: 52ca4229a (explicit-knowledge first drafted,
2026-12-20 17:17), f08f7f97d and cdd06bb35 (principle drafts after
Q691–699), 64a2423b9 (Q1247–1250 consolidation into choosing-structure
and conventions principle), f2b6d257c (move to
crates/knowledge/docs/design/project-knowledge/reading-explanations.md),
current input revision 6ef75346e.

## Agreements, with the owner's words where they add reasons

| Q / line | Agreement | Owner's words beyond "agreed" |
| --- | --- | --- |
| Q691, L63915 | Why rigid syntax over judgement | "the cost of having this judgement be exercised for every single potential citation by implementers and revieewrs is in the end fairly high … every single item added to this category accumulates and increase the chance that this freedom of judgement is misapplied on other subjects, and that a responsibility to make sure something is correct gets forgotten. Delegating as much of that responsibility to a mechanical tool is why the checker exists. Prefer a rigid shape that cannot be "wrong" over a freedom that leaves uncertainty in the meaning that an agent tried to express. The key point is that there is knowledge in nearly everything, including the way in which text refers to other texts (and not just in the fact that a text refer to other texts). Making as much of that knowledge "mechanically identifiable" is what can in the long term bring value to the model and checker." |
| Q692, L63915 | Required (not optional) identities | "If optional, no one bothers, and the day you want to refer to it, you also have to add the slug. agents will judge that our of scope of the task and find a workaround. Then we need a costly agent reviewer to check that the agent did not use workarounds." |
| Q697, L63957/L63966 | Refuse a weaker representation that loses knowledge; "eliminate ambiguity about the declared meaning while preserving judgement about which meaning applies" | "agreed on this principle" |
| L63966 | Recover lost value of model/checker | "a lot of that value was actually not recorded as knowledge, and instead got encoded and enforced by the rigidity of the rules and method themselves, hidden deep inside." |
| L64048 | Enforcement for readable shape | "mechanical enforcement is also important to enforce knozledge being recorded in a readable shape and with the meta knowledge of what it is about. For instance, I'd consider requiring that a design subject has subheadings." |
| Q685, L63819 | Authority over the documentation language | "we knowledge-architect are the authority on how the documentation gets written. We can put limits on the accepted shapes … in particular when it does not resticts a project from expressing ideas." |
| Q689, L63906/L63915 | Small documented set; detect common alternatives when loss risks knowledge; explain accepted form; accept incompleteness of recognition | "agreed". The agent's added "avoid implementing a complete Markdown parser" was later superseded by Q999 (L78011/L78020): the Markdown parse becomes the authority on structure. |
| Q690, L63915 | Provenance of a reference | Reading a reference should reveal the component it comes from without following it. Now reflected in the conventions principle ("identify the target and its provenance"). |
| Q698, L64039/L64048 | Design a recognised relationship from five questions (meaning, from source, from destination, change at either end, what a tool can establish) | "agreed". Example: Markdown links pass the checker but escape reverse lookup. |
| Q702, L65131 | Mandatory internal headings, free names | "better at achieving the "outline effect"" |
| Q705, L65190 | Warnings mechanically identifiable inside subjects; generalise to optional tags with free titles | |
| Q708, L65228 | Controlled vocabulary | "It also facilitate providing an explanation of the purpose of the tags we allow in the methodology. If free they would serve little purpose above the titles themselves" |
| Q710, L65228 | Tagged section has no own identity | "subject is the unit of what to read at once, reading one of its subheadings alone has little purpose IMO, and citing it too." |
| Q712–713, L65268 | Several tags per heading, duplicates/unknown rejected, no inheritance | |
| L65340/L65349 | Empty tag search ≠ absence | The agent's example: `candidate-rule-silence` tripwire (v0.12.0) now lives in prose in `design@model@at-span-candidate-rule`; a tag search misses both. |
| Q719, L65358 | Historical exploration | No explicit q719 reply. Owner: old revisions rarely fail to parse; build nothing for that; warn and ask for manual investigation if pinned versions differ. |
| Q774, L68709 | Mechanical enforcement as part of knowledge architecture | "agreed, at least for the parts that argue the necessity of mechanical enforcement. This is completely independent of any implemenattion I believe." |
| Q777, L68791 | Diagnose misplaced declarations when reserved syntax identifies intent | "yes". The agent's rationale (L68782): "A contributor should be able to rely on the checker to detect that an attempted declaration would otherwise have no effect." |
| L68870 | Checker scope during migration | "We just have to ensure that the checker reports a significant problem that undermines the integrety of mechanical tools and exploration, but otherwise we can leave them to be found over time." Preserved in `principle@migration-by-hand`. |
| Q744, L65640 | Inventory distinguishes missing from actual values; a successful listing establishes what was found; checker judges validity | |
| Q820, L69780 | Diagnose a malformed marker; do not guess whether an ordinary bullet meant reliance | |
| Q866, L72499 | When classification earns structure | "classification is useful when our model and mechanical tools have a reason to make use of it, such as accessing every record of a category … Unlike warnings or principles. I don't see any method that would allow to construct mechanically something of value from those categories." |
| Q982, L77795 | No evidence-strength metadata | "It would just be procedure that no mechanical tool can make use of." |
| Q999–1006, L78020/L78058 | Parse is the structural authority; observed structure versus established model; register as the unit of structural validity; three kinds of validity (structural, relational, semantic); model owns validation of its own invariants | Q1002: "I would still give limited availability to explore an imperfect record. In practice this has little reason to occur, and a mechanical repair is cheap before exploration." |
| Q1025, L81693 | Two effects of automation on attention | the owner's rename-tool argument; preserved via `principle@preserve-opportunities-for-judgement` |
| Q1074, L84122 | Against mechanical isolation | "This is bound to be too hard to guarantee properly, and an agent working under false belief is prone to make mistakes, draw wrong conlcusions, or take excessive actions." |
| Q905, L75121 | Mechanical correctness versus semantic judgement, taught early | "In the past we once had significant misconceptions about this that poisoined the workflow." The overstated help text was cited; it is now absent from the tree. |
| L41983 (Q389) | Partitioning | "the point of partioning must not equal exhaustiveness." |
| L96173 (Q1311–1313) | Whole-register investigation | "I would not give a specific capability … An investigating agent should be relatively free to judge the useful scope. Reviewers are expected to search outward" |
| Q1247–1250, L91451 | Consolidation into two principles; Q1248 accumulated small judgements; Q1249 recognising intended relationship vs introducing a new kind; Knowledge component placement | "agreed on all" |
| Q1251–1254, L91519 | `principle@incomplete-verification` broadened to limits of an answer; execution/coverage/validity; partial results | "agreed on all" |

## Text present in earlier drafts and absent today

- f08f7f97d `docs/principles.md` structure-for-judgement: "giving a group
  an identity when it is written lets someone cite it later without
  editing an unrelated document or inventing a workaround" (Q692). Also
  examples of a worker-reply marker and a plan identifier. Dropped at 64a2423b9.
- 64a2423b9^ purpose-of-structure-and-citations: "Check whether a tool
  can actually establish the property a reader might infer from its
  verdict." and "A spelling that resolves correctly can still lose a
  useful route if a reverse lookup overlooks it." Neither sentence is in
  choosing-structure or explicit-knowledge today. The first is partly
  covered by the pointer to `design@check@meaning-of-a-pass` and by
  `principle@incomplete-verification`.
- The agent's three-way table at L63957 (implicit meaning / explicit
  meaning / meaning established by construction) was said to be
  incorporated into structure-for-judgement. It does not appear in any
  committed version I checked (f08f7f97d onward).
