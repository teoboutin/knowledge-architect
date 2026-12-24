# The migration discussion against its plan and the account the owner received

Commit 9daad69c3. Session c751a0e2, from L5155 to L5944. `[Lnnn]` is a line of the session.

## Verdict

The plan keeps most of what the owner asked for. Its handling of Q1480, Q1484 and Q1488 to Q1490 is
faithful. Three things need attention before the long branch begins: what turning `legacy-records` off
does to our own tools (1), a lost warning about old registers (2) and a squash that a recorded design
argues against (3). One promise to the owner about PR 179 was not kept (4).

## Findings, by consequence

### 1. With the mode off, much more than `check` stops, and neither the plan nor the owner was told

Demonstrated in the slot, by removing `legacy-records = true` at this commit and restoring it after.

| Command | Result with the mode off |
| --- | --- |
| `check` | 294 findings, all missing headings, in phase 3. "phase 4 was not judged" |
| `check` after adding a citation of a subject that does not exist | The broken citation is not reported |
| `show design@git@git-floor-for-commit-trees`, `show design@knowledge-architect@harnesses-component` | Refused: "Repair design under … before reading subjects" |
| `show principles`, `generate`, `id git` | Refused |
| `migration` | Refused, the mode is off |
| `show` in `knowledge` and the `version-control` grounding, `issues`, `anchors` | Work |

The plan says (The branch) that `check` "fails until the end and lists what remains". It does list all 294.
But until the last heading of the last component exists:

- no citation is checked, while the work consists of merging, dropping and renaming subjects and
  removing every `relies-on`;
- no design subject of an unmigrated component opens with `show`. The root is one of them, and the plan
  says others cite its reasoning;
- AGENTS.md, the handbook and the principles page cannot be regenerated.

What the owner heard: `check` stops at the first failing phase, so the list "only appears gradually"
[L5158], and `check` "will fail on the branch until the end" [L5591, L5749]. The owner's "yes that looks
right" [L5751] answered that account. The trial at [L5475] used placeholder headings and then passed, so it
could not show this. The issue does flag the first-phase stop as a thing to learn. The plan does not.

This does not show the choice is wrong, since the plan wants to feel what adopters will feel. It is a cost
the owner could weigh, and a contributor needs to know it. Not tried: whether a component becomes readable
as soon as its own headings exist. The refusal names one component's design, which suggests so.
A possible way round, for the main session to judge, is turning the mode on for a moment to check citations.

### 2. The main session said a silent loss "must be fixed first", and nobody can find that now

[L5479] told the owner: on an old `rejected.md` or `tripwires.md`, plain `check` says to move the entry to
the goals or delete it, and once the entry ids are gone the file passes unnoticed. "That would lose exactly
the knowledge you want recovered." The trial at [L5476] supports it. It was tied to Q1480, "the clearer message
above goes in at the same time".

The owner turned to another point and the matter dropped. I found it in neither the plan, the notes, the
issue on removing the mode, nor the issues of `check` and `model`. Our own record no longer has those files, so
this migration will not meet it again. Adopters coming from 0.12 will. It belongs in the issue as a condition of
removing the mode, and in the notes, since it is the owner's own subject.

### 3. "Squash the branch at the end" is written as settled, and a recorded design says the opposite

The owner's words [L5751] cover consumer projects: "For consumer projects I'd recommend …". The main session
answered "I agree, and would do the same here" [L5793]. The owner's next reply answers Q1488 to Q1490 only
[L5795]. So squashing *our* branch is an unanswered proposal. The plan gives it as an instruction and
attributes only the consumer half.

`design@knowledge-architect@rebase-merge-alone` keeps commits separate because each judged commit and its
message reach main, and says "A squash folds them into one". GitHub has squash merging disabled on
this repository (checked), so it means a local squash. The main session had itself recommended the opposite
for that reason, "so the recovered history isn't squashed away" [L5479, Q1482]. The plan names the loss of files
added and deleted inside the branch. It does not mention losing the commit messages and the separate steps
of 294 subjects, nor that design. A question for the owner, not an evident mistake.

### 4. The owner was promised word if PR 179 merged without macOS, and did not get it

- [L5206, L5213] macOS is rerun. "If GitHub cancels it again for lack of runners, I'll merge anyway …
  I'll tell you if that happens."
- It was cancelled again, and the merge followed. GitHub shows macOS `CANCELLED` at 17:26:32 UTC and the merge
  at 17:27:12.
- [L5255] "PR 179 is merged." No later message up to L5944 says macOS never ran. I also searched the raw
  assistant text of L5206 to L5480 for macOS, since `show` can leave out progress messages.

The merge followed the stated rule, and macOS then passed on PRs 180 and 181, which contain that work. So the
gap is in the account, with little technical risk left. One sentence to the owner closes it.

### 5. The figures for the old record are partly wrong

- **The root has 106 subjects, not 107.** `migration` lists 106 under docs/design. The plan's table adds up
  to 295 against its own 294. The count at [L5468, L5475] came from a script that turned a blank line into
  "(project root)". The owner was told 107 [L5591].
- **"The twelve components … declare 280 reliances" counts nine.** The command at [L5780] left out `xtask`,
  `cargo-reader` and `testing`. All twelve have 292 reliances and 213 mentions of "rival". The owner was told
  280 for "the records outside `knowledge`" [L5793].
- **The raw count of reliances says little by itself.** The five migrated components have 162 in 288
  subjects, against 292 in 294. "Rival" is a far better sign: 6 against 213. The plan offers both numbers
  as if they were equally telling.

### 6. What version 0.12 asked is told more harshly than its text

The rule covers one case, "a default approved in a batch", and asks for arguments "for and against it, its costs
and its rivals". If the rivals come out equal, it sends the choice to the owner as a tie. The owner was told that
0.12 "literally asked for manufactured arguments" [L5793]. The plan says it "asked for arguments that nobody
had made" and leaves out the case and the tie. The quotations are exact, and the conclusion can stand, since
the owner reported the habit from experience. But the changelog will draw on this, and an adopter can
check the old skill. The rule also gives a lead worth passing on: a choice recorded as the owner's ranking
between equals may be a real one.

### 7. The purpose and conditions of the smoke tests are thinner than what the owner said

- **Why the migration comes first.** "Smoke test seriously on real work inside this project before release,
  which only makes sense under the nominal case of an already migrated record" [L5481]. The commit message of
  d6433061a says it. The plan does not, and gives another reason in its opening.
- **When the first test runs.** The owner set two conditions: "once everything is mostly ready for release",
  and the other engineering-knowledge items handled [L5751]. The plan has this order as a numbered list with
  no sign that it is the owner's.
- **What the later tests look for.** Whether agents "behave overall as I would expect", on "a new feature in a
  conformant project". The plan keeps the four activities and drops the question.
- **Whether later tests come before the release.** The owner said only "later on". The plan puts them in step 3,
  before "Release 0.13". That reads as a release condition nobody set.
- Two suggestions from the main session had no answer and left no trace: write down expectations before each
  test, and let one task meet a wrong record [L5793]. So did giving no hints about method [L5591, L5749]. The
  last matters to whoever prepares the test.

### 8. "The owner chose the grouping and the name" says more than the exchange

From docs/design/components.md. The owner asked "to consider the possibility" of grouping [L5751], the main
session supported it and proposed `version-control`, and the owner said the name "is fine" [L5795].
Suggested by the owner and agreed, for the grouping. Proposed by the main session and accepted, for the name.
As written, a later contributor would think they need permission to rename it. The subject's own reasons are good
and need no such weight.

## Question 1 in short

| Point | Kept? |
| --- | --- |
| Q1480, remove the mode before release | Yes. "Has not settled it" is right |
| Q1484, recover in depth and distrust records outside `knowledge` | Yes. The rules on evidence are the main session's, presented without attribution, which is fair |
| Q1485, order "mostly right", grouping, larger pilot | Yes |
| Q1486, mode off from the first commit | Yes, on an incomplete account (1). Squash: see 3 |
| Q1487, the owner runs the test, the two commands left alone | Yes, with 7 |
| Q1488, Git's documentation in grounding, not design | Yes, in the plan and in the files |
| Q1489, Q1490 | Yes. The stop after the first stage is explicit |

The compaction at L5527 is not a source of any owner statement I found in the plan.

## Question 3, what held

- PR 180: Linux, Windows and macOS passed, then merged, same tree as the branch. PR 181: macOS cancelled
  once, reported, rerun, passed, merged. Both accounts are exact.
- 294 against 562, with the correction told to the owner. 71,000 words, 86 subjects in the three crates, 68
  subjects of one paragraph.
- The review of the mock projects: 27 mutations, three gaps, one repaired and two tests added, and the four
  mutations rerun with each failing the matching test [L5701].
- "I couldn't find your earlier mention in the plan" [L5793]. My search of that plan and of saved owner
  messages found none either.
- The grounding merge kept the five findings. `git` and `history` barely meet the pool in citations, as told.
- At the end of the range the branch was pushed with all gates and three commits passing. No PR 182 exists,
  and none was claimed.

I did not rerun the 493 tests or the gates.

## Question 4, the process notes

What they say about the move is true against the tool results: the list built from parts and caught by a test, the
test that skipped the crates below `knowledge`, the test that returned early, the count of 294. One
qualification: "Citations use component names, so none changed" holds for the move. Merging the two pages in the
next commit did change citations.

What they leave out, most useful to an adopter first:

1. **The trap in finding 2.** Stripping ids from old rejected designs makes `check` pass with their knowledge
   unread.
2. **A passing check proves nothing here.** Placeholder headings on all 294 subjects gave "PASSED: no findings"
   [L5475]. The plan states the idea. The notes lack the experiment, which is the most convincing thing we have.
3. **We first recommended the shallow way.** Q1481 proposed headings and light merging [L5479]. It changed when
   the owner said what the record had to support [L5481]. Asking what the migrated record will be used for came
   before choosing the depth.
4. **The owner raised the distrust, then we found the sentence.** The notes begin with finding the old rule. The
   method proposed at [L5591] did not question the current arguments. Useful advice: ask people who lived with the
   old rules what they distorted, then look for the rule.
5. **The tool's advice led from one refused form to another.** For a file in another plan, `check` refused the
   relative link and suggested `path@…`, then refused that and asked for `plan@…` [L5860, L5880]. Possibly a
   defect to record as an issue. The plan now names files in prose.
6. **Converting the mock projects had already emptied a test,** found by a reader who broke the code on purpose
   [L5636, L5720]. The notes give this lesson for moves only. Turning off a compatibility setting does the same,
   which is what every adopter will do.
7. **What turning the mode off does to `show`, `generate` and citations** (finding 1).
8. **Cost.** The page promises what things cost and has no figure yet.

The known limit that moved checker crates disturb checks of older commits
(`issue@check@moved-checker-sources-in-history`) was told to the owner [L5793]. The plan and notes do not mention
it. It did not bite in these three commits.

## After the range

At [L5965] the owner adds that some tests may also have been manufactured under the old rules and should be judged
for relevance. The commit predates it. Check that it reaches the plan.

## Coverage and limits

I started without the conversation. My context held copies of three owner messages (L5751, L5795, L5881), which I
checked against the session. I read the conversation from L5155 to L5944 and the tool results behind the claims
above, not every tool result. I skimmed the reader's report on the mock projects as delivered. I did not review
the code of the move, which another reader has. The slot is restored and clean, and nothing I started still runs.
