# Capabilities removed on record-migration because nobody used them

## Question

Which capabilities did origin/main..record-migration (da1777de8..b1b947587, then edb3fa2f1) remove or narrow mainly because
nobody used them, and for which is that not enough? The owner said non-use is an argument for removal, "but far from sufficient".

## Answer

One removal should go back to the owner: **slot kinds**. One small one is worth telling them with its purpose: **`init --command`**.
The others have a ground besides non-use, or were never reachable by a user.

| Candidate | Basis given to the owner | Judgement |
| --- | --- | --- |
| Slot kinds, `take --agent name=kind` | "only 28 of 837 agents here used a kind" (Q1502) | **Ask again.** The count hides who it was for and that its instruction was removed |
| `init --command` | "about five uses, all in trials" (Q1514) | Stands, but tell them what it was for |
| `query::audit_inventory` | None. Its record called keeping it open, and the study said to mention it | Stands. Tell them in one line |
| Pool of 0.12 beside the new one | "Nobody has met a collision" (Q1500) | Stands on harm and cost |
| `locate_typed`, `history`, `history_without_manifest` | Replaced, "no project calls them" (Q1511) | Stands, replaced |
| Build job count | Agreed on 19 December (Q1501) | Stands, owner's own reason |
| Plan of `reword` foreseeing a malformed author line | Not asked | Stands |
| `GIT_INDEX_FILE` refused at the entry of `history` | Not asked | Stands |

## 1. Slot kinds. Ask the owner

- **Purpose.** The owner raised it on 5 December: "adversarial reviewers will build the whole project, while others might need only
  the checker. Maybe a separation into whole builds vs partial builds would do" (5cd482cf L204). An agent offered a preference in place of
  two classes, and the owner "agreed on --kind" (L537). A slot last used for the same kind of work was tried first.
- **Since.** 5 December (64bfa00b3). It is in v0.12.0.
- **Who was told.** The review skill explained it from 5 December (cd84aa2b1). On 17 December the handbook replaced the skills
  (25ec38900, 15:02) and never mentioned kinds. What remained was a line of usage in the README and the option's help.
- **Use, counted again** from the 392 take records in /home/teo/dev/knowledge-architect/.git/klarch/takes, split at 17 December 00:00 UTC:

  | | Agents | With a kind |
  | --- | --- | --- |
  | 5 to 16 December, instruction present | 597 | 23 |
  | of which named `adv...`, the agents that build everything | 42 | 19 |
  | 17 to 24 December, instruction gone | 282 | 5 |

  So nearly half of the agents it was made for used it while an instruction existed. All five later uses gave the word `review` to
  reviewers, which separates nothing. The skill said to use it for a slot that "last built the whole project", so most agents
  were right to give none. 837 is the wrong denominator. (Total 879 here, since takes have been added since.)
- **The need is still there.** Of 28 current slots, 9 have a `target/` of about 220 MB and others up to 16 GB (`du`, 24 December). A take now
  picks the lowest free number, whatever it holds. The history report said so: "The need was real. The answer is not used."
  The design says to reconsider "if someone waits for a whole build".
- **Instead today.** Nothing. `take` cannot name a slot.
- **Cost of keeping.** The parse of `=`, two ordering functions, a field in the state and in the output, about five tests. One repair on
  the day it was built (5e08c6ca4). Agents have to choose a word, and the word means something only within a project.
- **Other grounds.** None given in the commit b76eddda2. A weak one exists: one full build leaves a slot warm for both kinds.
- **What to ask.** Say what it was for, that 19 of 42 full builders used it while told, and that we stopped telling them. Options: bring it back with a sentence
  in the review method, or let `take` choose by the size of `target/`, which needs no word. `list` measures that size already.
  I favour the second, but nobody has measured the time either would save.

## 2. `init --command`. Stands, and worth a line

- **Purpose.** Declare at creation the command the handbook prints, for a project with a program of its own. A default agreed in a batch (D5). Its first case, a program
  with extensions, fell the same day, because such a project "would not need to run `klarch init` anyway" (creating-history.md, lines 81 and 82).
- **Since** 6 November (941a3007a). In v0.12.0.
- **Told.** README, help, and the setup reference on main: "Choose the actual command with `--command`". So people were told.
- **Instead.** Set `command` under `[project]` and run `generate`. The setup reference and changelog say so.
- **Cost.** Small. **Other ground:** it duplicates a line of the manifest that has to be editable anyway.
- The question to the owner gave the count and the batch, not the purpose. Bringing it back is cheap if they object.

## 3. `query::audit_inventory`. Stands

- **Purpose.** The complete list of entries for an audit, refusing if one may be missing. Added 17 December (b89e1be91) for an audit workflow,
  whose code left. No command ever reached it. `query` is an internal crate, so no user could.
- **Instead.** `klarch partition design`, which refuses a register with a missing identifier. It is in the handbook. Half of the function read two retired registers.
- Its design page called keeping it open, and legacy-removal.md says "mention this to the owner". I found no message that did.

## 4. Removals the owner approved partly on non-use, which stand

- **Pool of 0.12 beside the new one (Q1500).** For users who upgrade with slots in the old place. Other grounds: one failure on Windows,
  much code, and old slots of 163 GB that would never go. The changelog has steps, which a reader tried with 0.12.
  One effect was that `transcript list --branch` no longer looks in the old directory of feature worktrees. I compared main's
  program with the branch's on `foundations-and-audit` and `implementation-gaps`: no session was lost, since the sessions name their branch.
  **Defect met:** the help of `--branch` still promises "current or historical feature worktrees" (crates/cli/src/cli/transcript.rs, lines 32 and 138).
- **Three functions for a project's own program (Q1511).** In 0.12, following our example. `Embedding::dispatch` replaces them with less code, and the
  changelog gives the steps. `Manifest::find_typed` and `FindError` still tell a missing manifest from an unreadable one.
- **Build job count (Q1501).** Like kinds, its instruction went on 17 December. But the owner had agreed on 19 December to drop it for a reason: building slots one after
  another "would avoid the need for distribution" (codex L41208, Q318). It counted neither memory nor other takes. The review method teaches the replacement.
- **Argument structs and the second refusal of contradicting options (Q1507).** The owner's reason: "too harsh of a requirement".
- **Support for the old record, `klarch tripwires`, the bare `klarch migration` (Q1480).** No release had the setting. `check` now gives the work list. The registers were retired
  before this branch. The cost, no passing `check` with half a record, was told to the owner afterwards.
- **One Git floor, 2.43 (Q1503).** "Earlier is not vital" is the owner's. They were told it shuts out Debian 12.
- **Backups held elsewhere (Q1494).** Removed because it made 156 backups impossible to drop. `backups` no longer marks one that holds the last copy of a commit.
  `git for-each-ref --contains <id>` answers that.

## 5. Removed without asking, partly on rarity, which stand

| What | For | Why it stands |
| --- | --- | --- |
| Patch comparison in `move-commits` | Keep each commit's change (it caught a merge driver that drops one) | It refused correct rebases. The owner was told |
| Reword plan foreseeing a malformed author line (af94c17ec, 6 December) | A plan that never says yes wrongly | Rare event. That day `--apply` stops and nothing moves. The owner had called such cases "fairly implausible". The design names it |
| Check of a reword's copied headers | Our own bugs | It compared what had just been copied |
| `GIT_INDEX_FILE` refused at the entry of `history` | A shell that exports it | Commands that read the index still refuse |
| Functions of `git` without a caller | Dispatched reviews, whose code left | Internal crate, unreachable by a user. The plan of the two future history commands lists some in its old material only |
| Crate `create` | Creation from a library | Merged into `cli` with the owner's agreement (Q1506). `cli::init` remains |

## 6. Left out: the owner's own reason

`--ci` (they bring it back), the refusal of a pipe, the setup route without Rust, reports of every new kind of transcript line, unknown keys in `redact.toml`, docs/plans to docs/work.

## 7. The same trap ahead

- **The handbook names `klarch history` only for `backups`.** `reword`, `move-commits`, `squash-scattered` and `list-large-paths` are in the README and help alone.
  rewriting-today.md already found no use of `move-commits --after`, `list-large-paths` and `--keep-anchor-message`, and rightly
  did not propose removal. Tell agents about them before anyone counts again.
- **A closed wish.** The issue "a mutation that creates a file cannot be applied" was deleted. A reviewer had met it on 2 December.
  The README of mutate states the limit, without the case. Nothing was removed.
- **process-notes.md** still gives slot kinds as an example of a justified removal ("28 uses in 837"). Correct it with section 1.
- `principle@non-use-is-not-uselessness` arrived on the branch (a521be7a1) while I worked and agrees with this.

## What I examined

All commit messages of the range, every changed changelog, a comparison of public names, options, finding variants and test names between the two trees,
the reports under material/ by search and in part, the plan and process notes, and the owner's messages on each question.
The branches rm-*: all merged by content at b1b947587 except rm-docs-work (renames plans to working documents, as the owner agreed) and rm-testing (unfinished,
tests only, whose deleted tests I did not judge one by one).

## Gaps

- Counts come from this machine. `knowledge-architect` is public and others may use what we removed.
- Nobody measured what a kind saves. Sizes of `target/` show that slots differ, not that somebody waited.
- Agents named `adv...` are taken as the full builders. Others may build everything too.
- I compared `--branch` on two branches only, and mechanical comparison misses a changed behaviour that kept its name. For those I relied on commits and changelogs.
