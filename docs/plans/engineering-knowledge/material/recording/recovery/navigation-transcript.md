# Finding an explanation: what the owner conversation adds

The current design holds most of the agreed reasoning. Four things need attention:

1. **A stale delivery contract.** `design-navigation` still describes what a subject lookup delivered before Q973 changed it.
2. **Custom registers that stay invisible.** A register can pass every check and appear nowhere in what a newcomer receives.
3. **An untaught replacement.** We retired `search-whole-for` in favour of project guidance, but the handbook never tells adopters to write that guidance.
4. **Missing reasons.** Knowledge doesn't explain why mandatory searches were dropped, or what they still did well.

`L` numbers are native transcript lines, and the record was read at `9734d16bf`. "Agreed" means the owner accepted an agent's proposal. "Owner" means it was their own argument.

## What the conversation established

### Project map

| Point | Source |
| --- | --- |
| Stable layout knowledge should not be "excavated" in every session. The cost recurs across sessions. | Owner, L62716, L62755 |
| Even a cheap command must first occur to the reader. An agent "might forget or miss one". | Owner, L62765 |
| v0.12.0 had already rejected "print it from a command" for this reason. The agent had just proposed it again. | Agent, L62780 |
| Failed retrieval is usually visible. Failed discovery is often silent. | Agent, L62780 |
| Components need descriptions, and nested ones a graph. | Owner, L74189, L74322 |
| Descriptions are required. Nesting is a lead toward shared knowledge. | Q896–898, L74340; agreed L74349 |
| Locations also get descriptions, listed outside the tree. | Q900, L74408; agreed L74417 |

### Entering partway through

The answer changed three times, so stopping early gives the wrong contract.

| Step | Ruling |
| --- | --- |
| Q682, L63703; agreed L63712 | Lookups stay locally complete. Collections carry introductions once. |
| Q758–761, L67719; agreed L67728 | Assignments receive the register, area and group introductions. Authors may put shared premises there. |
| Q762–763, L67877–67916 | Lookups also receive area and group introductions. The owner thought the whole README "excessive". |
| **Q973, L77698; "Yes I think so now", L77707** | **Lookups also include the register introduction.** The agent argued that a register-wide convention can matter as much as an area-wide one. |

At L67916 the owner also warned against judging delivery cost from the unmigrated record.

### Recognising relevance before knowing names

- An experienced person knows which problem calls for which page of the handbook. A new agent has no such experience (owner, L62964).
- A trigger should describe a situation the reader can recognise beforehand (L62691; Q629 agreed, L62700).
- Principles lead into subjects the reader would not have searched for. The owner added that delivery may come at the wrong time, so consultation "has to go both ways" (L69204).
- A principle cannot expose every commitment or interaction (agent, L69235).

### Custom registers

- The owner proposed a manifest-supplied row in "Where knowledge goes" (L80540).
- **Q1019:** the row is optional but *recommended* when a newcomer would have little reason to suspect the register exists.
- **Q1020:** there is one row per kind (L80701; both agreed L80710).
- The question of finding applicable knowledge before any citation exists was explicitly left for this area (L95541).

### Older mandatory searches

- **Owner's expectation:** clearer entries and homes would make "brute force" reading "much less relevant". Reading the whole record "can still be quite useful" (L32152). This was a prediction, not a result.
- **What was retired:** the general requirement for one form of search (Q379, L41886; agreed L41895), and mandatory seed review and per-entry verdicts (Q380–384, L41930; agreed L41939).
- **Two different claims:** "every entry was examined" is not "all relevant knowledge was discovered" (agent, L41886).
- **Owner on partitions:** partitioning "must not equal exhaustiveness", and readers may look outside their portion (L41983).
- **Later qualification:** better selection cannot fix a misread entry or a proposal that changed afterwards (L77428; Q945–947 agreed, L77437).
- **What came back:** independent challenge returned as a technique, without a dedicated role (Q1062–1064, L83419; agreed L83428). One reader scanning 1,736 titles found 27 of the 38 extra entries a full search had flagged. The agent cautioned against extrapolating.

## How the current record compares

**Sound, leave alone:**
- the map's purpose, containment and delivery
- reading order
- the reason for directories
- `discovering-foundations`
- independent challenge in `investigate.md`

### 1. The lookup contract is stale

- `reading-explanations.md`, "What a reader needs when entering partway through", promises a subject citation only the enclosing *area* introductions.
- The shipped `organisation.md` (bundle lines 100–104) says the same. It presents the register opening as something `partition` adds.
- The code follows Q973. `collect` in `query/src/subjects.rs` starts the inherited context with the register opening, and `show design@query@register-partitions` prints it.

An author following the text could duplicate register-wide conventions, or "fix" the code back to the older ruling.

### 2. A custom register can be invisible

I built a throwaway project with three custom subject registers. None had incoming citations, and `check` passed without a notice.

| Register | In AGENTS.md | In `anchors` |
| --- | --- | --- |
| At a location, with a discovery table | Question row and location list (searcher role too) | Yes |
| At a location, no discovery table | Location list only | Yes |
| Attached to a component, no discovery table | **Nowhere, nor in any handbook page** | Yes |

The component map omits registers, while the location list shows them. `project-map` doesn't mention this difference. The shipped `authoring.md` calls the table "optional" and drops Q1019's recommendation.

### 3. The conditional reading rule lost its teaching

- **What it did:** `search-whole-for` let a project say "work on these components needs this whole register". At v0.12.0, `registers-are-declared` gave Thaum's rule interpretations as the case.
- **How it was retired:** Q389 (L41974, agreed L41983) replaced it with project-written guidance, plus a named selection "if we identify a real need". The proposal did not mention the Thaum evidence.
- **What remains:** `custom-registers` tells projects to explain the occasion in their investigation guidance. I found that advice for adopters only in the changelog. `authoring.md` teaches the discovery row, whose `revisit` cell covers reconsideration, not required reading.
- **Its known limit:** v0.12.0 also said a rule naming the wrong components misses entries silently. The old mechanism was no guarantee either.

### 4. Opening a file directly skips its premises

`project.md` says "You can also open the source file directly", as if equivalent to `show`. A nested file contains only its own introduction. Nothing there warns that the parent and register openings are missing.

### 5. Reasons not found in Knowledge

- why complete reading cannot establish complete discovery
- why the general search requirement went
- failed discovery being silent, which `project-map` only implies

## Recommendations (mine, not agreed)

1. **Correct the contract now.** Add the register opening to the subject row in `design-navigation` and to `organisation.md`. Record why Q763 was reversed, and keep the caution that openings reach every reader.
2. **Qualify the direct-file advice.** For example: "`show` also supplies the introductions of enclosing areas. If you open a file directly, read the README files above it."
3. **Teach two separate occasions in `authoring.md`.**
   - *Suspecting the collection exists:* use the discovery row, with Q1019's recommendation restored.
   - *Needing to read it widely:* add an occasion to the investigation method. The Thaum case works well: "Before changing how the engine applies a rule, read the interpretations, even if nothing cites them."
4. **Show custom register names beside components in the map**, as locations already do. This closes the invisible case without requiring a question.
5. **Add one subject on finding what you could not name.** Compare the map, question rows, principles, titles, citations and full reading by what each can miss. Include the reasons in gap 5.
6. **Keep `project-map` and `design-navigation` separate.** One is about choosing where to start, the other about interpreting what you opened. "Why make room before the record grows?" and "Why use the complete area path?" serve authors and could move.

**Questions for the owner**
- Should `check` or `generate` mention a custom register that has no discovery question? Q1019 made the row optional, so a notice fits better than a failure.
- Has Thaum shown enough need to reopen Q389's named selection? I would try the written guidance there first.

## Coverage and limits

- **Conversation:** I searched all 559 owner messages by keyword and read the matches under 9,000 characters. I read the main agent proposals around them, some of them cut. A qualification in other words could be missing.
- **Trial:** it used subject registers and this checkout's build. I did not try file-shaped registers like Thaum's. I inspected generated files, not a live worker's behaviour.
- **Absence claims** rest on text searches plus the files I read.
- **Thaum:** I relied on this repository's accounts and did not open its record.
- **Earlier reports:** I read parts of the saved recovery reports and keyword matches in 2255 and 2261. A parallel worker has the Git history, so I did not trace it in depth.
- **Not established:** whether newcomers actually miss unadvertised registers, or whether question rows help. This repository has no custom register of its own to observe.

I made no project edits. The trial project is deleted and nothing is still running.
