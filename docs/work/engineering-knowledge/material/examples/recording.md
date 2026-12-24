# Examples in Recording: what to protect, adapt and move

Read at `838845287`. Line numbers refer to the published files under `.knowledge-architect/handbook/`. The examples live in `record.md`, and in `grounding.md`, `design-examples.md` and `organisation.md` under `references/knowledge/`.

## Conclusion

Most of Recording's examples earn their place. I recommend no wholesale removal. The changes worth making fall into three groups:

1. **A missing step.** The main worked example can't be used as written, because no published page names the citation its design map needs.
2. **Private context.** A few illustrations only make sense to someone who knows knowledge-architect's own history.
3. **Order.** Two references ask the reader to reason about a case before introducing it.

## Protect

**Load comparison (`record.md` 233–261).**
- It is the only complete design subject in the method.
- It starts from an opportunity, rejects a tempting alternative (aligning first readings) and gives two choices different reasons.
- Without it, a reader has the concept table but must invent the Markdown, the internal heading and what a finished argument looks like.
- An earlier review found its heading misleading, and that is now fixed. The [second trial](../../recording-tools.md), Q1035–1043, deliberately kept it in the method.

**The exporter that "always" or "can" include a timestamp (453–461).**
- This is the best short example in the chapter. One word changes what an importer may assume, while the citation still resolves.
- It needs no earlier context, so it works for someone arriving from Design, Implementation or a review repair.

**Whitespace in an empty field (515–520).**
- It leaves open whether the rule covers whitespace. That stops a reader treating an issue as a decided defect.

**Numerical methods and game design (118–121).**
- These show collections whose readers may never touch the code. The [handbook reference](../../../../../.knowledge-architect/handbook/references/handbook.md) continues the game case, so the context transfers.
- One tension needs a clause. Line 105 keeps intended behaviour in the plan, while line 121 lets a game design run ahead of the code. A reader could take either as a breach of the other. Possible wording: "The collection can state the experience the team intends. Say what players can do today."

**Measurement uncertainty (350–352).**
- It looks removable, but `author.md` (from about line 230) tells readers to follow this case from Design into Recording. Check that exercise before changing it.

**The test citation (389–391).**
- It adds little technique, but it guards against a past mistake. At v0.12.0 a link that carried no dependency was dismissed as decoration. See `design@knowledge@citation-purpose`.
- The second half, about "learning a technique", is weaker and could go.

**Live export and archive (162–165).**
- It matches Investigation's use of the same distinction and leads into the full trial in `grounding.md`. The premise is restated, so little needs remembering.

## Adapt

### 1. Show where the load example goes (highest value)

**Observed.** I pasted the published blocks into a new project with one component.

| Attempt | Result |
| --- | --- |
| Paste into the component's design README | Fails. The message says to move it "inside that register's home", though the README is already in that directory. |
| Put it in an area file and guess `design@importer@comparing` for the map | Two findings. One supplies the correct `design-area@…` bullet. |
| Area file with a `design-area@importer@comparing` bullet | Passes. `show` returns the whole subject. |
| Remove the internal heading | One finding, as the method says. |

A search of the methods, references and `AGENTS.md` found no `design-area@`. Line 302 says only "with its citation". `grounding.md` 41 does show the grounding equivalent.

**Suggestion.** Before the fence, say:

> Save it in docs/design/comparing.md under a level-one title. Add this bullet to the README beside it.
>
> `` - `design-area@<component>@comparing` covers comparisons between runs. ``

**Contrary evidence.** The checker gets a persistent reader there in two attempts. The [planned recursive layout](../../recording.md) will also change this syntax, so update the example and bullet together at that switch.

### 2. Replace the "both walks" issue (487–495)

- It passes the checker, but its meaning is private. It comes from the checker's own file walk, described in `design@model@git-supplies-the-walk`. "Walk" is never explained in Recording.
- The reader needs to see an observation whose cause is open. This version passed the structural check:

> **Different reading counts from the same file**
>
> Two machines imported the same file and both reported success, with different counts. We have yet to establish whether one of them skipped rows or received an incomplete copy.

- **Contrary evidence.** The original is a real case, and `klarch check` does print "walk: N file(s)". Its lesson, that two green runs can examine different inputs, is already kept in the design record.

### 3. Say what the old report form taught (269–272)

- The passage says an observation should survive but never gives one. A reader could conclude that a list of the form's mistakes is worth keeping.
- The evidence is specific. In one search, 72 of 113 refused lines filled in a relation for a grade that admitted none. See `grounding@methodology@record-search-coverage`.

> Suppose a report form asked for a reason even after someone answered “no effect”, and people kept filling it in. With the form gone, its instructions can go too. The observation can still help someone designing another form with dependent answers.

Keep the counts and competing explanations in grounding.

### 4. Replace the unusual-tradeoff illustration (401–404)

- "A general goal about owner participation" describes this project's own goal, `goal@owner-participation-in-design`. An adopter may have no such goal and would miss the point.

> If operators accepted slower imports to keep the last complete dataset available, cite that reasoning. A general goal about reliable software leaves the tradeoff unexplained.

### 5. Clear up three short phrases

| Location | Possible misreading | Alternative |
| --- | --- | --- |
| 213, "expose incomplete results to readers" | Elsewhere in the chapter "readers" means readers of the record. | "to people analysing the data" |
| 214, unused and released checkouts "look idle" | It depends on the worktree pool's meaning of "released". The reason appears only in a reference. | "A missed reading and a corrupt one can both leave a gap in a plot." |
| 418–419, "the two counts" | No counts have been introduced. The project introduction explains the distinction, but not to someone opening this page alone. | "One shows how often the instrument took no reading, the other how often data was damaged." |

## Adapt or move in the references

**`design-examples.md` 3–6.**
- The opening asks what would change in two examples the reader hasn't seen. The first question returns, better placed, at "Try replacing the cleanup policy". Move the second after its case and drop the opening exercise.
- In the checkout excerpt, index flags and the HEAD check obscure the lesson about who gave permission to discard work. "We look for changes that Git's usual checks can miss" would do. The exact checks are in `design@worktree-pool@take-resets-slot`.
- **Keep** the sentence accepting that a failed checkout may occupy space. An earlier review found the excerpt hid its cost.
- **Keep** the owner ruling in the pre-commit example. Two earlier reviews found that calling it a "request" weakened its authority.

**`organisation.md`, "Which questions need to stay together?"**
- It refers to "its backup" and to two backups justifying each other's deletion. The tool that makes backups appears only in the next section. Start with: "Imagine a tool that saves a backup reference before rewriting Git history and later cleans up old ones."
- Keep the two-change table. It teaches the difference between replacing a solution and correcting a shared premise.

**`grounding.md`.**
- "If the next version uses a different reader" means a file reader. Say "parser".
- The Instruments area claims to cover sampling and calibration, but its introduction describes one Model L bench test. When I added a station comparison there, `show` presented it under those conditions. Move the test conditions into the subject, or name the area after that trial. Shared survey conditions do belong in an introduction when every finding has them.
- The `relies-on` example works well. Looking up the comparison showed the "Only the live export was tested" warning.

## Entering from elsewhere

| Route | Does the context carry over? |
| --- | --- |
| Investigation, live and archive exports | Yes. |
| Design, measurement uncertainty | Yes. |
| Handbook reference, game design | Yes, apart from the plan tension above. |
| Implementation, missing readings | Yes. Its Rust comment is clearer than Recording's own sample. |
| Design's premortem, "preserving a warning" | Poorly. The passage at 363–366 speaks of "a deliberate absence" and never calls it a warning. |

For the last route, I would continue Design's case: "If the team accepts slow comparisons, say that a missed publication deadline should reopen the choice."

Instrument and importer cases recur in at least six places with different premises. Each is mostly self-contained, so I wouldn't merge them. Add new ones only when they restate their premise.

## Keep for the design record or plan

- The report form counts, the checker's file-walk case and the exact checkout checks already have maintained homes. The handbook needs only the lesson.
- `design@methodology@explaining-design` explains the load and Git examples. It doesn't mention that Authoring depends on the uncertainty example. A maintenance comment beside `record.md` 350 would protect it.
- Record in the plan that the load example, its map bullet and the grounding syntax must be rechecked at the layout switch.

## Coverage and limits

- **Read in full:** Recording, Investigation, Design, Authoring, and the grounding, design-examples, organisation and recovery references.
- **Read in part:** Implementation, Planning, Review and the handbook reference, around their links to Recording. I also read the relevant design subjects, plan pages, the commit that split the chapter and the earlier exposition reviews. Some of those reviews I only searched.
- **Observed:** the paste trials and `show` results, run with the checker built from this revision. A template with its `<component>` placeholders left in also passes without a finding. The plan explains why placeholders are used.
- **Predicted:** every claim about what a reader would misunderstand. I compared passages with and without their examples myself, after receiving the project introduction, so this was not a cold reading. No adopter was observed.
- **Untested:** apart from the replacement issue's structure, the suggested wordings haven't been tried on another reader.
- **Supporting files:** `supplements/record-paste-trial.sh` and `record-paste-trial.txt` hold the seven paste trials. The script needs the disposable base project and this checkout's binary, so adjust its paths before rerunning. The replacement issue was a separate manual check and isn't in them.

Links above assume this report is saved in `docs/plans/engineering-knowledge/material/across/`. I changed nothing in the checkout, and no processes are still running.
