# History behind “Finding an explanation”

## Main result

I compared history with `design-navigation` and `project-map` in `reading-explanations.md` at 9734d16bf. “KoA” is `kinds-of-account.md` beside it.

| Question | Answer | What it changes |
| --- | --- | --- |
| Is there an earlier “Finding an explanation” to recover? | No. It first appears in 2c19d2c31 (21 December) as a row in `recording.md`. | Treat it as a new area. Its sources are the search designs and first-contact work below. |
| Does the discovery row replace `search-whole-for`? | Partly. It tells a newcomer that a collection exists. It doesn't say which work should consult it, or which needn't. | Add the lost condition to the design and show adopters where to write it. |
| Does KoA's Thaum example support discovery? | **No.** The reading had never been recorded, so no route could have found it. | Move the example and use the cases below. |
| Are partial reads solved? | No. Four required methods now exceed the size at which Claude's shell returns a preview. | Update the grounding. Keep the advice on direct file reads. |

## 1. Uncited custom collections

### What the owner asked for

The fullest source is the owner's first message in the scoped-search transcript:

`git show df9ea6de2:docs/plans/specs/scoped-record-search/transcripts/1.txt` (lines 37–44)

- **When to read:** Thaum's interpretations should be “searched whole” when work touches “externally visible engine behavior”.
- **When not to:** they “don't really need to be read” for testing fixtures or corpus machinery.
- **Game design:** he expected to need it whole at “nearly every ‘technical’ design change”. This was a plan, not experience.
- **Mechanism:** he proposed that projects describe these conditions in the manifest.

KoA and `project-map` have lost the “when not to” half.

### What happened to it

1. **7861d98fa (4 December)** added `search-whole-for`, a list of components whose changes select the whole register.
2. **418acc14e (19 December)** planned its retirement. The reason and conditions were to move into project guidance, and migration was to “account for existing declarations”.
3. **5f883f650 (19 December)** removed it. An earlier report, `early-homes.md`, found no recorded reason. The reason is in the plan text: it went with the old selection policy.
4. **003ba462f (21 December)** added the discovery row, agreed at Q1019–1020 (native L80710).

The Q1019–1020 proposal aimed at recognising that a kind of knowledge exists. It didn't present the row as a replacement for the condition. At L95550 the main session deferred that question to this area.

I found no evidence that Thaum ever declared the key. This repository's manifest never did.

### Testing three explanations against Thaum's figures

| Explanation | For | Against |
| --- | --- | --- |
| Citations are enough | Both direction changes that came from interpretations were one citation from an interpretation used as a seed (line 756). | Only two cases. In S4, the owner's ruling moved the work away from the files that cite the missed interpretation (line 1071). |
| Read the whole register for named components | 159 of the 162 design entries citing interpretations were in the engine (line 311). | It cost 17% of the record. A wrong condition “misses interpretations silently” (premortem P5, line 1786). |
| Help the reader recognise the occasion | 19 of 82 interpretations had no citing design entry (82 less 63, line 311). | No trial has shown that a newcomer acts on such a cue. |

**My reading:** use the third explanation for the default route, and let a project add a condition when missing an entry is costly. Citations help once a reader is inside the collection. The 19 may still be cited from code or other records.

### Why the life-total example doesn't fit

Commit b9f9d8e46 calls the reading “probably the right one, and unrecorded”. That is a failure to notice that an interpretation was being made. KoA uses it under “When must a contributor know to look?” (line 289).

It supports a different point: a discovery question should also prompt someone to *write* an entry. “How have we read an unclear rule?” serves both purposes better than “Where are the interpretations?”.

### What works today

- The existing test `discovery_rows_follow_the_declared_homes_even_before_the_first_subject` passes. One row is generated per register kind, and its links work before any entry exists.
- The row's template, `project.md`, feeds AGENTS.md and every worker role.
- The table has a “When to revisit it” column, but nowhere to say which work should consult the collection first.
- KoA tells projects to put that occasion in their investigation guidance. `references/handbook.md` shows the row and, separately, a generic method addition. It never connects them.
- `RegisterDecl` still rejects unknown keys, and no code mentions `search-whole-for`. An earlier trial (`search.md`, summary item 7) got a bare parse error. Only the changelog explains the move.

## 2. Discovery in general

**Most misses were about subject, not citation.** Of 16 direction changes missed by one-hop citation search:

| Cause | Count |
| --- | --- |
| Contradicted a general rule | 5 |
| Starting entries omitted | 5 |
| Uncited reliance | 3 |
| Shared mechanism, or a premise recorded nowhere | 3 |

Titles showed the subject in 8 cases, perhaps in 6 more (`deliberation.md`, arg-15, same revision). This supports maps and titles as a route. It is also the strongest evidence missing from `design-navigation`.

**Titles fail in a known way.** Eleven entries were missed across six work files. In two files the title named the subject but not the premise that mattered. In a third, the reviewer didn't name an entry the listing showed. The cause wasn't established for the other three.

`git show '3fbacb6f5^:crates/agent-skills/docs/open-issues/the-seed-review-leaves-out-entries-that-bear-on-the-work.md'`

**The current model already helps.** `show register@knowledge@design` lists internal headings under each subject. `partition` without `--bodies` lists only subject titles. `design-navigation` calls internal headings “a landmark within that explanation”, which understates their use to someone scanning from outside.

**Other routes were lost and restored:**
- 5f883f650 also removed the instruction to look for prior issues before diagnosing. b9a96c3f8 restored it.
- The old routing reviewer mainly checked that each statement had one home and that pointers resolved. It isn't evidence about how newcomers find things.

## 3. Partial reading

There are three separate failures, and `design-navigation` covers only the third.

| Failure | Evidence | Status |
| --- | --- | --- |
| The tool returns part of the text | Two of 25 searchers saw about 30% and 40% of their lists. Both reports passed verification. | Open issue in Orchestration |
| The reader stops at a matching section | 2cdf95fc5: “a section of one found by a search is not the skill” | Now advice on reading full methods |
| The passage arrives without its premises | Workers starting midway through a design | Addressed. I checked Transcript design in three portions, and each carried its introductions. |

**New observation.** `handbook-reads.md` records `investigate.md` at 20,176 bytes, read completely through Claude's shell. It is now 30,968 bytes. Running `cat` on it alone gave me a 2 KB preview.

The measured limit was about 30,000 characters. `record.md`, `design.md` and `author.md` are larger still, so expect the same. The introduction's advice to prefer a direct reader and check the range is therefore essential.

## 4. What remains lost

- **Retrieval measurements.** 5f883f650 said they were preserved in a plan, which 3cf8078f3 then deleted. I found the recall figures only in this plan's `material/`, so they are at risk again when it retires.
- **Counting misses.** The “left out by the search” label has gone. Nothing now shows whether a discovery route is failing.
- **Thaum's entries.** Imported history has the checker's side only. We can't see the 19 uncited interpretations or how readers used the register.

## Recommendations, in priority order

1. **Correct KoA.** Use the life-total case for recognising an unrecorded interpretation. Use the owner's engine/fixtures contrast and S4 for discovery.
2. **Extend `project-map`** with three separate questions: does this collection exist, does my work call for it, and which entry applies? State that the row answers mainly the first.
3. **Add a worked example** to `references/handbook.md` pairing a discovery row with an investigation addition. Include when *not* to read the collection and what a miss would cost.
4. **Add the subject-versus-citation evidence** to `design-navigation`, with the title failures as its limit. Keep the figures in grounding.
5. **Update `handbook-reads.md`** with the new size and result.
6. **Improve the upgrade message** for `search-whole-for` if any adopter used it. Check Thaum's manifest first.

I would not restore automatic whole-register selection. The evidence is two cases, and a wrong rule fails silently.

**A trial that would settle the main doubt:** give a fresh reader an engine task whose relevant interpretation is uncited, and a fixture task as a control. Compare the row alone with the row plus the investigation condition. See whether they open the register for the first task and skip it for the second.

## Coverage and limits

- I followed selected trails through 3,307 commits. Claims of absence rest on text searches.
- I read earlier worker reports 2132, 2134 and 2261, and the relevant model-recovery and first-contact reports. I scanned the assignment list but didn't open every report.
- In the owner conversation I read the Q1018–1020 and Q1304–1309 exchanges. I searched the rest of L95000–97000 by keyword and didn't search other ranges.
- Search figures are the project's own counts, partly classified by agents. I didn't retake them.
- I didn't build a project with a custom register, run the proposed trial or retest the upgrade error.

I made no project edits, and nothing is still running.
