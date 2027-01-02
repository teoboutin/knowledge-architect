# Share 5: 25 entries read before their rename

Read at ca6ecd21a, in the worktree rename-misleading-entries, which I did not change.

25 entries read whole, 85 citing places read, 2 proposed names changed, 2 titles proposed, 11 edits in 10 files (`result.json`).
I found no place that has to keep an old identifier. The search found only citations and the lines that define the entries.
I checked that each `old_text` occurs once in its file. I ran no `check` with the edits applied.
None of the 25 new names is in use in the tree outside `docs/work/`.

## Names I changed

| Entry | Name in the list | My proposal | Why |
| --- | --- | --- | --- |
| `grounding@harnesses@claude-workflows` | `a-claude-workflow-keeps-its-agents-replies` | `a-claude-workflow-hides-its-agents-replies` | "Keeps" without "to itself" reads as "saves them for you". The entry says that the session never sees them. |
| `grounding@methodology@shared-wording` | `copied-instructions-drifted-and-lost-conditions` | `repeated-instructions-drifted-and-lost-conditions` | The nine inconsistencies and the lost condition were in restatements, written anew each time. Where a passage was shared, all copies could agree and still be wrong. "Copied" blames the wrong thing. The title says "repeated advice". |

## Titles

- `design@methodology@configured-workflow`: "How much authority does an instruction have?" The old title covers only the first section.
- `grounding@methodology@nested-activities`: "Edits made without reading the skill that governed them". The old title says that instructions reached contributors, and the entry tells of cases where they did not.

I searched for both old titles and found neither quoted outside `docs/work/`. I left "Where should work divide?" alone. It is vague and not false.

## Edits

Seven name the section of the entry that supports the passage, or the owner reports in it. The entry holds more than one subject there, and beside the new name the citation would look like a mistake.

- `technical-understanding`, in implement.md and plan.md. Both are about what binds in an example.
- `fork-choice-in-weak-form`, in design.md and discuss.md. Both are about the weight of an earlier decision.
- `intake-reliability`, in planning-and-implementation.md and investigation-and-review.md. Both are about the cost of dividing work.
- `shared-wording`, in delivering-instructions.md. It is about tracking work mechanically.

Four, for three passages, correct something that was already wrong under the old name.

- **author.md, two edits.** The comment that cites `evidence-scope` stands above a paragraph on reminders, which the entry does not treat. It moves to the passage on delivery, instruction following and quality, which it supports. It has stood at the old place since 5315fa8e5. That it was misplaced is my inference.
- **a-session-whose-agents-work-in-slots-lists-every-skill-again.md.** It says that an agent gets the skills of a slot when it reads a file there. The entry says that most listings came without such a read.
- **the-transcripts.md.** It cites `claude-workflows` for a file of replies, which that entry does not mention. `grounding@harnesses@session-files` does.

## What I could not settle

- **crates/harnesses/docs/grounding/stored-sessions.md:121** says that lines written in a linked worktree carried "the main checkout's" branch in some places, and cites `claude-worktree-transcript`. That entry saw the feature branch or `HEAD`, never the branch of the main checkout. The sentence came with 1dfb55a61, and I found no source. I propose no edit, since I cannot tell which is right.
- **assessment.md:101** cites `convergence-count-scope` above "Let a discovery change the next question". The support is thin, from "When is another pass worth it?" only. I left it.

## Entries that may hold two subjects

Nobody asked to split these. The names fit their main subject, and the edits above carry the rest.

- `technical-understanding`: the order of a discussion, and what binds in an example.
- `intake-reliability`: findings of the first intake, and the owner's accounts of the earlier workflow. Three of its five citing places use the second.
- `fork-choice-in-weak-form`: who takes part in a choice, and the weight of an earlier decision.

## Names I kept with a doubt

- `rejected-alternatives-stand-beside-the-choice` does not say that only an alternative likely to return belongs there. Someone could take it as a request to list all. I kept it, since Record asks to leave exceptions to the text.
- `trial-of-telling-agents-to-challenge-the-owner` does not give the result, which is that the trial could not tell the two texts apart.
- `role-definitions-arrived-whole-in-trials` nearly repeats the sentence under it in delivering-instructions.md:147. That sentence names the two harnesses, so I left it.

## What I did not read

- The generated files and `docs/work/`, apart from its README and the rows on my entries in the material. The output with those rows was cut in the middle, so I did not see the remarks on every entry.
- The whole of the files that hold the citing passages. I read each passage with some 5 to 30 lines around it.
- The share counts 12 citations for `fork-choice-in-weak-form`. I found 10 outside the excluded files. I did not look for the cause of the difference.
