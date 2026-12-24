# Fourth record review: transcripts, redaction, goal titles, cargo-reader, testing

Revision 586ffa0fd, pool slot 22, 24 December 2026. Commits be74b0071, 4915f816d, edb3fa2f1, 03eccf84f, 3981b1d00 and
586ffa0fd, each against its parent. The owner's messages to the main session were copied into my context.
They touch on the goal list and on unused features. I took no conclusion of the author's from them.

Questions: is the new text true, was knowledge lost, is the owner credited exactly, do citing passages still hold,
were issues closed too early, can a newcomer use the pages.

Overall: the pages are much easier to use than the old ones, and most claims I tried held. Nine passages need a correction.
None of them needs a change of code, except possibly number 5.

## Findings, most serious first

### 1. The owner's acceptance of the transcript reader's cost lost its condition (defect)

crates/transcript/docs/design/general/the-transcripts.md, "Following the formats has a cost": "They accept it, and expect it to shrink".
The owner wrote on 16 December (codex:01a27ad6 L3196): "I can accept that cost **given all the other capabilities we are gaining**."
They were agreeing to an architecture in which our own MCP tools and workers carry the work. The worker manager and the journal have been
removed since (c751a0e2 L335). So the ground for the acceptance is at least partly gone, and nobody has asked again.
reading-history.md section 2 quotes the condition. A later contributor who asks whether this parser is worth its upkeep would read a
settled answer. On 22 December the owner did call discovering, extracting and rendering transcripts "the only truly valuable tool we have"
(same line 335). That is a better ground for keeping the reader, and the page does not quote it.

### 2. The refused calls are miscounted, and the issue draws a false conclusion from them (defect)

- crates/harnesses/docs/grounding/stored-sessions.md, "A refusal need not come from a person": 46 `user-rejected` calls stopped by a rule, and
  "Five other results open with 'The user doesn't want to proceed'".
- crates/transcript/docs/open-issues/owner-words-in-a-refused-tool-call.md: "our transcripts held five calls refused by a person".

I counted 56 `user-rejected` calls, in sessions and agents' files. 46 are stopped by a rule, which agrees. **Ten** open with that sentence, five in
sessions and five in agents' files. The old issue said ten. The 46 includes agents' files (all 56 minus ten), so the two numbers have different scopes.

All five in sessions go on: "Correction to the text above: this call was stopped while running, not refused before it ran. [...] No permission
prompt was involved." So does one in an agent's file. These are interrupts. The issue's five "refused by a person" are therefore not
refusals, and we have no confirmed refusal by a person. Someone following the first lead of the issue would start from the wrong examples.
The finding should also record that correction text, which is the field evidence that tells the cases apart. My script is `deny.py`.

### 3. "The time one waits for it hardly changed" is false (defect)

crates/testing/docs/design/general.md, "It is the most expensive test we have". I ran the scaffold test with both settings, twice, in both
orders, at a load of about 30:

| Optimisation | Wall | Processor (user) |
| --- | --- | --- |
| 3, as before | 18.2 s and 14.6 s | 173 s and 166 s |
| 0, as now | 6.8 s and 6.0 s | 34 s and 29 s |

testing-today.md had already measured 28 to 34 s against 15 to 17 s. The sentence hides the main gain, and the wall time is what the owner's
60 second limit is about. docs/open-issues/the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes.md also still describes and times
the optimised build.

### 4. The reason why the binary's tests moved to `testing` is reversed, and the owner's part is missing (defect)

Same file, end of `nested-cargo-builds-the-binary`: "The tests moved here partly because we believed that they could run nowhere but in `cli`".
That belief was the reason to leave them in `cli`. The plan said so (integrated-tests.md at 00533a5ca^, line 92, and testing-history.md
section 2). They moved because the owner proposed it, "Q1 maybe thaum testing should also centralise the tests of cli that need mock projects", and because a trial
then showed that a test can build the program itself. testing-history.md says of the old text that this true reason was missing. It still is.
No source I found supports the new sentence.

### 5. A second kind of difference from Cargo's patterns exists (defect in the claim, and a small one in the matcher)

crates/cargo-reader/docs/design/general.md: "there is one kind left". crates/cargo-reader/docs/grounding/cargo-manifest.md: "The one difference we know".
I compared 700 random lists with `cargo package --list`. 23 of 24 differences are the known one. The other is an empty group:
`include = ["CHANGELOG.md{}"]`, and also `{}CHANGELOG.md` and `CHANGELOG{}.md`. Cargo packages the file and we say it does not. This one would give a false finding
of `check`, unlike the known one. Nobody is likely to write it. Correcting the text is enough unless the matcher is touched anyway.
`{,x}CHANGELOG.md` agrees with Cargo.

### 6. "A space matches a non-breaking space" is not true of `search` (defect)

the-transcripts.md, "An empty answer says what was not searched". With "Hello non<nbsp>breaking" in an owner line, `list --containing 'non breaking'`
finds it. `search 'non breaking'` finds nothing, exits 1, and its hints do not mention it. The passage tells the story that "the search found nothing",
so a reader concludes that `search` was repaired. crates/cli/README.md is right: it limits the rule to `--containing`, `--from` and `--to`.

### 7. "`list` does not open the files of agents" holds for Claude Code only (defect)

the-transcripts.md, "What `list` does not read", also the last sentence, that something new in such a file is not named by `list`. Codex agents are read in full, since
the parent is inside the file. Today's `list` here names seven Codex notes, first at rollout-2026-12-17T08-44-03-01a282f5..., which is an agent's file.
Someone who works on the time or memory of `list` with Codex would start from a false premise.

### 8. The root page contradicts the new testing page (defect)

docs/design/components.md, `design@knowledge-architect@a-typed-command-returns-its-outcome`: "Nearly every test of a command has to start the real
program". The new page sends such tests to the library, and check_outcome has 124 tests that do that, against 89 in binary.rs. The root page
also stops at "not for this session" and does not say that the owner agreed on 24 December to do it after the release (Q1522). This citation is a declared
reliance of the testing subject, so readers meet both.

### 9. Smaller inaccuracies

- **"with its original size"** (the-transcripts.md, "What the harness cut is marked", and "with the size of the original" in the cli README). True for saved results. For the other
  mark the note gives the number of characters left out. The old README distinguished the two.
- **"we deleted each of the 184 files [...] for 28 no test failed"** (testing). The trial ran 17 of the 27 test files. testing-today.md says that a file
  marked unnoticed could matter to one of the others. The limit is gone.
- **"some two thousand times"** (transcripts). One investigator counted 2,261 calls and the other 1,336. Both say that the count includes quoted commands or only gives an order of magnitude. Say
  "one to two thousand, roughly".
- **Second-hand quotation.** The owner's block quotation in `test-files-outside-the-walk` survives only in a plan written by an agent. The page says that
  for the November quotation a few sections earlier and not here. The words match the plan.
- **`promptSource`** in stored-sessions.md leaves out `system`, which 3,517 lines carry.

## Knowledge at risk

- **The owner's view on too many tests.** "the requirement of testing claims tend to produce excessive tests [...] agents are encouraged to write a test that pins a
  manufactured claim" (codex L42361), and "the test suite should not be expected to have exactly one test per possible mutation" (L88645). testing-history.md points at both.
  I found them in no maintained page. `issue@methodology@teach-that-rules-serve-quality` only mentions manufactured tests in passing. The plan paraphrases the suspicion and will be retired. The question "Where does a new test go?" is where an author would need it.
- **The owner's doubt about building small projects in code**, "I think there is little purpose of this builder over a mock project in the tree" (L44566). testing-history.md
  reports it as missing from every subject. It still is. The idea of the builder is in
  `issue@methodology@designing-pure-operations-around-typed-values`, which would be the place for the doubt.

## Issues

| Issue | Judgement |
| --- | --- |
| a live session reports its end | Solved. A half-written line is named without asking for a report (tried). |
| values new in 2.1.354 | Solved, both have a class |
| `show` counts files | Solved: "files of the session" (tried) |
| the header's gap line | Solved: it stands under the gaps and only then (tried) |
| `session_cron_carry` with tasks | Closed without a stated reason. All 10 lines on this machine have empty tasks, so I agree. The code comment still says that the rest is unmeasured. |
| two on `--branch` | Merged without loss that matters. The three rejected rules survive in the leads. |
| unreadable store | Rewritten correctly. Exit 0 with a hit and 1 without (tried). |
| withdrawn dependency, checks_over_mocks length | Solved. The file has 62 KB, below the earlier 85 KB. |
| goal titles | Solved, and the costs moved to the design |

## The owner's other words

Checked with `transcript search` and in context: "single best idea" and the three reasons, "never been recorded", "quite the burden", "overengineered", Q1477, Q1513, Q1518, Q1522, Q1523,
the list of sessions, the texts shown to owners, use in other projects, "significant architectural issue", "running it only at release", looking at the list of findings, and the goal titles.
All are faithful except number 1. The words of October and early November have no transcript left. For these I could compare only with the plans that quote them.

## What held

- 169 distinct citations in the test files of crates/testing: the only ones that do not resolve name mock projects. No remaining citation outside plans names a removed
  subject. The three moved to `harnesses` and the two to `a-manifest-is-read-as-written` still support their sentences.
- On a made-up store: labels of errors and notices, `--conversation` and its counts, notes on cuts, `show <session>/<agent>`, a new kind with and without text, hints of an empty answer, one unreadable file.
- Redaction: every row and every "stays" I tried, among them two homes in a list, `-I`, overlapping terms, an encoded path inside another name, a path term in encoded form, `/home/dashboard`, and an unknown key refused without being quoted.
- The goal list: 27 goals and 2,703 bytes, as stated.
- Counts in stored-sessions.md, repeated with `count.py`: 1,166 owner lines, 32 suggestions, 9 `textNotTyped`, 22 and 19 synthetic lines, compactions, 2 files with several ids. They agree within a day's growth, except number 2.
- 21 twin tests, as the issue on binary.rs says.

## For a newcomer

Titles are questions, and the first table of the transcript page tells a reader where they belong. The testing page answers "where does my test go" at once. The page on
cargo-reader is short and says plainly what nobody weighed. I would not split or merge anything.

## Not established

- The random comparison on 3,000 lists and the trial with the withdrawn `serde` were not repeated.
- Codex counts (6,545 of 21,137) and copied messages (377) were not repeated in full.
- Windows and macOS were not tried.
- I did not judge the changed code beyond what the text claims about it.
