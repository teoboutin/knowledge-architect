# Implementing and verifying a change: what the old method knew, and where it went

Historical investigation at engineering-knowledge `01f78b862`. Read only. It covers
implementation and development, bounded work, code layout and preparation, claims,
mutations, verification, unexpected findings and work with reviewers.

Labels used below.

- **Evidence**: text, history or a recorded report I opened. An owner report or a
  session's own report is still testimony, and is named as such.
- **Inference**: my reading.
- `R:path:N` means `git show R:path`, line N. Paths with no revision are at `01f78b862`.
- Short names: `DEV12` is `v0.12.0:crates/agent-skills/content/skills/development/SKILL.md`,
  `FRAG12` is `v0.12.0:crates/agent-skills/fragments/`,
  `DEV-LIGHT` is `5f883f650^:crates/methodology/src/guidance/development.txt`,
  `RETRO79`, `RETRO20`, `RETRO47` are `docs/retrospective-reports/` at `1c59b37d8^`,
  `27afc4a68^` and `a973e5cb5^`.

## 1. Main conclusions

1. **Two different removals are easy to confuse.** The owner's design discussion retired
   *compulsory* claims, mutations and move-only commits, with reasons. A second group of
   topics vanished with no reason I could find: performance, caller documentation,
   internal compatibility shims, tests through a real interface, encoded incompleteness,
   shortfalls in shipped tools, and checking claims in commit messages. An intermediate
   text outside the seed revisions, `DEV-LIGHT`, had already dropped the compulsion and
   *kept* that second group. It was superseded two and a half hours later. (§2)
2. **The best-evidenced lesson concerns review repairs.** Recorded sessions found new
   failures and surviving mutants *inside the repairs*. v0.12.0 had the rule wrong, the
   executable guidance corrected it, and the reason was then dropped. Today's text asks to
   check repairs without saying why they are risky. (§4.1)
3. **Unexpected findings need a technique, not a route.** The old text gave a routing
   table and a class of work. There is a recorded case of the class trapping a session.
   Today's text gives one good sentence and no example. (§4.2)
4. **The author's own mutations have a known blind spot**, reported repeatedly. Neither the
   oracles reference nor the correctness brief mentions it, and no reviewer role mentions
   mutation at all. (§4.3)
5. **The opening instructions leave out `implement`.** `AGENTS.md:102` tells everyone to
   read investigation, design and recording before any change, 8,827 words, and does not
   name the implementation method, 1,023 words. The Rust direction meant for edits "even
   inside another task" sits in the last lines of that unnamed method. (§4.4)
6. **Some reasons survive where only maintainers read them.** The design record argues
   against shims, asks for documentation lints and warns about widened visibility.
   The handbook an adopter receives says none of it. One record states a setup duty that
   no longer exists. (§5)
7. **Much should stay gone**: the bounded class, a mutation per test, the triage table,
   the compulsory scout, the status line as a duty and the declared-path protocol. (§6)

## 2. When things disappeared

### Stages

| Stage | Revision | Implementation text | Character |
| --- | --- | --- | --- |
| Origin | `7ec5d40b9`, 2 Oct | Project skill forked from the sibling project thaum | Claims, mutations, three kinds of unreachable state, incompleteness, two comment species |
| Shipped | `87fea4651`, 2 Nov | Installed skill plus three reviewers | Adds default shape, performance step, checkpoint reviews |
| v0.12.0 | tag | 6,260 words installed, beside a 10,144-word primer | Adds internal/consumer status (`4bdc45021`), operating conditions (`7cfe25e40`), splits |
| Condensed | `25ec38900` = `b6ce331ed^` | 928 words | Nearly every rule, few reasons. The two versions are identical |
| **Lightened** | `05d4d8ffb`, 19 Dec 20:43 | 789 words, `DEV-LIGHT` | Compulsion removed, subjects kept |
| Handbook | `34f0dd3dc`, 19 Dec 23:14 | 705 words | New framing: drivers and oracles, reader's questions, usable commits |
| Today | `01f78b862` | 1,023 words, of which three lines are local | Adds grounds for a choice and citing reasons from code |

Word counts are `wc -w`, on installed copies for v0.12.0.

### The unexplained step (evidence)

Occurrences of each topic, by text search:

| Topic | `DEV12` | condensed | `DEV-LIGHT` | handbook `34f0dd3dc` implement, architecture, correctness | today's implement |
| --- | --- | --- | --- | --- | --- |
| performance | 5 | 1 | 1 | 0 | 0 |
| shim | 4 | 1 | 1 | 0 | 0 |
| panics (caller documentation) | 1 | 1 | 1 | 0 | 0 |
| public API (integrated tests) | in a fragment | 1 | 1 | 0 | 0 |
| lint | in setup | 1 | 1 | 0 | 0 |
| temporary refusal (incompleteness) | same idea, other words | 1 | 1 | 0 | 0 |

A wider search of today's whole handbook finds no guidance on performance beyond one word
in `methods/design.md:33`, and none on lints, following precedent or shims.

The retired plan `3cf8078f3^:docs/plans/project-foundations/implementation-practice/README.md`
argues for the changes it made: no compulsory inventory (:16-20), no blanket mutation
(:133-139), review-scaled preparation (:275-282). It does not mention the topics above.
Its own "Audit subjects" (:375-380) asks to "Review the old implementation procedure".
I found no recorded result of that comparison in the plan, the commit messages between
`5f883f650` and `3cf8078f3`, or the working design.

**Inference:** these were oversights of a rewrite, not decisions. **Counter-evidence I
cannot exclude:** the plan cites discussion questions Q432-470, but the committed
transcript (`.../material/transcripts/1.txt`) ends at Q100. A ruling could exist outside
Git. Ask the owner before calling any single item a mistake.

The port plan had predicted this failure. "A necessary duty disappears when its installed
trigger disappears", and a name inventory "alone would have missed both behavioural losses"
(`b6ce331ed^:docs/plans/milestones/executable-methodology/workflow-port/README.md`).

## 3. What today's method does better

A recovery must not undo these.

- **It asks what a check is for.** Driver versus oracle (`methods/implement.md:98`), and
  "did the tests reach the situation?", have no equivalent in v0.12.0. The old question was
  narrower: does this test fail on this mutant?
- **It separates intent, design, suggestion and example** (:11-13), and retains the best
  attested old lesson: verify a snippet. The owner reported implementers forcing plan
  snippets into code and copying their comments
  (`v0.12.0:crates/agent-skills/docs/design/plan-documents.md:50`).
- **It questions the requirement.** "When fixes accumulate at a boundary, ask whether the
  disputed condition arises in intended use" (:106). The old triage could only exclude,
  repair or file. The plan ties this to thaum's untrusted state reader, 327 refusal sites
  in 30 files, and says the counts alone prove no cause (:46-54).
- **It gives a route from code to reasons**, with an example (:48-79). This replaces a rule
  to read comments with a way to write ones worth reading.
- **Commits are shaped for a reader** (:115-128). v0.12.0 had an open issue saying it asked
  for no shaping at all (`the-workflow-shapes-no-branch-s-work-for-review.md`).

## 4. Findings worth acting on

### 4.1 A review repair is new code. Best evidence

**Old text.** Repairs that touched a design head were reviewed again, and "any other repair"
was not (`v0.12.0:.../skills/review/SKILL.md`, "What a review leaves behind"). So the old
procedure had this *wrong*, and its own issue said so.

**Evidence** (`RETRO79/2026-11-27-knowledge-architect-changelog-checks-slice.md:27-41`, and
`v0.12.0:crates/agent-skills/docs/open-issues/a-review-repair-that-changes-code-is-read-by-no-code-axis-again.md`):

- In one slice the repairs included a rewrite of about 700 lines. A second adversarial
  reviewer ran only because the first was lost. It found a writer silently dropping a
  crate's entries, and ten mutants no test caught, all in repaired or moved code.
- In another, on the owner's direction, repairs were reviewed again. The first repair
  commit held five new failures from accepted inputs and eight surviving mutants. The
  second held two and four. The third held only small gaps.
- In a third project, six repair commits and five later hot-path commits went unread. No
  defect is known. Nobody looked, so this neither supports nor weakens the case.

**The correction in between.** The condensed text replaced the exemption with "commit repairs
and start a fresh pass on current inputs" (`b6ce331ed^:crates/methodology/src/guidance/review.txt:46`).
The lightened one kept "check repairs against the original failure and any new risks" and
"return substantial fixes to an independent reader" (`5f883f650^:`, same file, :49). The issue
holding the incidents was deleted at `25ec38900`, when its rule went. The current record kept
only the observation about record defects.

**Today: the responsibility is retained, its reason and its place are weakened.**
`methods/contribute.md:11` asks to repeat checks if a repair affects an earlier conclusion. `methods/review.md` says to verify
straightforward repairs directly and seek reassessment for a substantive change.
`methods/implement.md:112` says "verify repairs". A reader of implement alone gets no
hint that this is a moment when defects enter. `methods/contribute.md:32` does ask to "check
repairs and any new risks they introduce", but that line comes from this repository's own
replacement (`.knowledge-architect/handbook-src/integration.md:14`). An adopter's copy of the
shared text lacks it. The design record
`investigation-and-review.md`, "Reassess the repair", cites only record defects.

**Recover, adapted.** Put it in implement, where the repair is written:

> A repair can change behaviour nobody has reviewed. In one project the first round of
> repairs introduced five new failures. Ask what the repair itself could break, not just
> whether it answers the finding. If it adds a path, a refusal or a rewrite, have it read
> as new code. A corrected name needs no second reading.

Do not add a rule triggered by "any source file changed". It would cost a round per repair
commit, and the old proposal said that cost still had to be weighed.

### 4.2 Responding to an unexpected finding

**Old text.** Three mechanisms.

1. A first-match table for anything "met outside the task": bears on the work, checkable
   from the diff, can be written as an issue, otherwise dropped with a reason
   (`v0.12.0:.../content/PRIMER.md:241`).
2. Bounded work that met a decision failing its test had to stop, search, write a plan,
   have it reviewed, merge it alone, then move the branch
   (`v0.12.0:.../docs/design/plan-documents.md:342`).
3. Four rows of triage for adversarial failures (`DEV12:248-256`).

**Real problem.** The owner saw an agent find a small defect, neither fix nor record it, and
mention it in one line of a long report
(`v0.12.0:.../docs/design/project-configuration.md:475`, and the rejected entry
`finding-reported-not-recorded`).

**Cost induced by the procedure.**
`RETRO79/2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow.md`, section
"material-finding-on-session-choice": a reviewer's objection rested on a part the session
had itself chosen. The session read "no choice of the owner keeps it on the bounded path" as
leaving no other move. It did not ask whether the part could be dropped until the owner said
so. The intake called the text sound and changed nothing. This is one concrete instance
consistent with the owner's later recollection that agents following the workflow adapted
less well to bugs found by review
(`crates/knowledge/methodology/docs/grounding/workflow-experience.md:268-279`). One case and
one recollection establish no rate.

**Today: displaced and thin.** "If a premise fails ... return to design for the affected
choice. Keep independent work moving" (`implement.md:13-15`) has the right shape. The
developed version, separating what is settled, what the reader may judge and what is
unresolved, reaches only *authors of instructions* (`methods/author.md:337`). Investigation
has a good example for a partial import, aimed at scope of enquiry.

**Recover the question, not the table.** A worked case belongs in implement. For example, a
reviewer shows that a retry can import a file twice:

| Ask | In this case |
| --- | --- |
| What does the finding establish? | The duplicate happens after a timeout. Whether users retry is not yet known. |
| What still holds? | The file format and the parser. That work continues. |
| Is the part under attack needed at all? | Automatic retry was our idea. Dropping it may be the best repair. |
| Would the repair alter something promised? | Rejecting repeats would break a user who re-imports on purpose. Ask the owner about that alone. |

The third row is the one both the old text and today's text miss.

**Counterargument.** `methods/review.md`, "Judge findings and readiness", covers part of
this. But its reader is judging a report, not standing in half-finished code.

### 4.3 Test what you did not think of

**Old text.** "The author mutates the thing the claim is about, and the survivors are
adjacent to it" (`DEV12:209-211`). So the reviewer picks its own mutations, a brief says
nothing of what to find, and a survivor is checked against the wider suite first
(`v0.12.0:.../agents/adversarial-reviewer.md`).

**Evidence, repeated and independent of the rule's author.**

- `7ec5d40b9`: in thaum two units passed their own checks, and review found survivors in both.
- `RETRO47/2026-11-13-thaum-long-draw-klarch-workflow.md:49`: the implementer ran its own
  mutations, then review found five unguarded claims.
- `RETRO47/2026-11-11-...-searcher-check-reviewer-reports-klarch-workflow.md:234`: about
  thirty mutation runs, and "the reviews found survivors the author's own mutations had not".
- `RETRO47/2026-11-12-...-value-checks-while-parsing.md:67`: a check moved to the command
  parser meant no binary test reached the inner check. Deleting the inner check survived
  the whole suite. The author's mutations missed it and two reviewers found it.

**Today: lost.** `references/oracles.md:59-81` teaches a mutation on the thing you care
about. `roles/correctness.md` says "try targeted checks" and never names mutation. The word
is absent from `correctness`, `general` and `fitness`. A managed worker receives the role
and assignment, so it may not know the tool exists.

**Recover** as a technique in two places. In oracles: after mutating the obvious line, look
beside it, at the neighbouring branch, the second caller, or the check now hidden behind an
earlier one. The parser example teaches this well. In the correctness brief: an offer of the
command, and the advice to run a wider suite before calling something a survivor.

**Counterargument.** An adversarial reader can also drive needless hardening, which the
owner described. Pair the technique with "who meets this in real use?", which
`review.md` already asks.

### 4.4 The occasion to read the method

**Old problem, never solved.** Six small Rust edits made inside other work loaded no project
development skill
(`v0.12.0:.claude/open-issues/a-rust-edit-inside-another-task-is-made-without-the-development-skills.md`).
Five were trivial. The sixth, a 60-line lint repair, went against a recorded reading. In the
opposite direction, implementers who did load everything still missed an entry citing their
file (`RETRO20/2026-11-16-...-mutation-survivors-klarch-workflow.md:278`).

**Today.** The catalogue names the occasion (`AGENTS.md:227`). But the pre-change list
(`AGENTS.md:102`) omits implement, and names "repairs during review" as covered by the other
three. The local Rust line is at `implement.md:130-132`, after everything else. This
repository has another route, `AGENTS.md:9` and `guide.md:62`. An adopter does not.
`docs/plans/engineering-knowledge/authoring.md`, "Does a lead at startup reach a repair
hours later?", already asks about the addition's position. It does not mention the omission
from the list.

**Recommendation.** Decide this deliberately. Either name implement for changes to code, or
move what a code repair needs into a method that is named. Adding a fourth compulsory reading
to 8,827 words is the wrong reflex. A one-line direction could read: "When the change touches
code or its tests, use implement as well, even for a one-line repair."

### 4.5 Unreachable states and hidden guards

**Old text** (`DEV12:190-211`). Three kinds: the language makes the state impossible, so name
the guarantee; a boundary refuses it, so test the *refusal*; or only today's callers avoid
it, so test it now. Decide by asking the boundary, not by arguing about normal use.

**Today: mostly lost.** "Prefer excluding invalid states by construction" (`implement.md:86`)
covers the first kind. `DEV-LIGHT` had already cut the other two to one sentence.

**Value.** Short, transferable, and it settles a recurring question. **Danger.** The third
kind can justify testing every state a too-permissive boundary accepts, which is the thaum
expansion again. **Adapt** by adding a step before it: should the boundary accept this state
at all? If yes, exercise it. If not, refuse it there and test the refusal.

### 4.6 Internal compatibility nobody asked for

**Evidence.** The owner regularly stopped agents building shims for internal interfaces
(`DEV12:175-178`, `4bdc45021`), and still reports the habit
(`docs/principles.md:54`, `docs/plans/engineering-knowledge/first-contact.md`, Q912).

**Today.** "Change both sides together where practical. For temporary adapters identify what
will allow removal" (`implement.md:45`). **Inference:** next to each other, these read as
mild permission for an adapter. The architecture reference's importer example is good but
concerns stored files. An agent renaming an internal function finds no direct help.

**Adapt.** Add the everyday case: every caller is in this repository, so change them and
delete the old name. Keep a second path only for a named caller you cannot update. The
exception matters: an internal item can be re-exported to consumers
(`crates/knowledge/methodology/docs/open-issues/re-exported-interface-items-are-hard-to-see-from-the-defining-crate.md`).

### 4.7 Performance

**Old text.** Measure before and after on paths the project declares critical. No reviewer
judges speed by reading (`DEV12:268-282`).

**Evidence on use is weak.** An open issue says no target project had declared a path. One
project did merge five hot-path commits read by no code reviewer. An issue records that
optimisation has no method
(`crates/knowledge/methodology/docs/open-issues/improving-performance-has-no-activity.md`).

**Today: absent**, although `design.md:33` names performance as a reason to discuss.

**Recover** two sentences in "Choose verification": if speed is the point or a likely casualty,
measure the same workload before and after; reading the code gives a suspicion to test. Keep
the full activity in its issue. Drop the declaration protocol.

### 4.8 What the caller and the next editor need

**Old text.** A documentation comment lets a caller work without opening the body: limits,
errors, panics. An inline comment gives the next editor intent and the cases it covers. A
past-tense story earns its place only where someone would reintroduce the defect
(`DEV12:303-317`).

**Today: the homes survive, the content does not.** The table (`implement.md:34-41`) says
*where*. The gap comment (:50-64) shows the inline kind well. Nothing prompts for errors,
panics or limits. The code-claims reviewer, which read those statements against the tree, has
no successor question. It was widened because an improvised reviewer of about 40 issues and
1,000 rows "produced the review's most consequential findings" in thaum
(`v0.12.0:.../docs/design/reviews.md:747`).

**Adapt** with one test: could a caller use this correctly without reading the body? The
reviewer half belongs to the roles investigation.

### 4.9 Tests through the interface a consumer has

Shipped as a fragment (`FRAG12default-code-shape.md:18`), kept in `DEV-LIGHT`, now only in
the local `principle@test-observable-behaviour`. `docs/plans/engineering-knowledge/recording.md:468`
already plans to bring the choice into implementation. I support that, with a warning from
history: the old rule said to *fix the API* when a test could not see something. Today's
principle asks first who else needs it. Keep today's version.

A related lesson from `64d050636`: a test helper computed the binary's path itself, so under
one environment variable it judged an older binary, and a mutant survived 198 tests. The
question "did the test run the code I changed?" belongs in oracles, and this is its best example.

### 4.10 Incompleteness recorded, not encoded

`DEV12:291-301`: a refusal added to mark unbuilt work looks like a decision a session later,
and removing it looks like weakening a guarantee. Present since the first skill. I found no
recorded incident in this repository, so its support is argument alone. The argument is sound
and fits the present concern with recovering reasons. Offer it as an example beside "leave a
route from the code to its reasons". Low priority.

### 4.11 Structural preparation

**Retained and improved** in design, planning and `implement.md:23-27`. Three details were lost
for adopters. They survive only in
`crates/knowledge/methodology/docs/design/planning-and-implementation.md:42-59`:

- signals: a second subject enters a module, parts change apart, or an invariant needs a
  visibility boundary. Counter-signals: parts always read together, one large item, one owner
  per external effect (`FRAG12module-split.md:16-31`);
- no line count is a signal, but failing to read a file whole is;
- a move can *widen* visibility and still build. A real move turned private decoders into
  `pub(crate)` (`v0.12.0:.../docs/design/development.md:446`).

**Recover** the last as a check during moves, and the signals as examples. **Let go** of
compulsory move-only commits: the owner's plan gives a better criterion, what should stay
equivalent and how to check. One session also found the split rule too strict for a
documentation pass (`RETRO20/2026-11-14-thaum-announced-store-slice-klarch-workflow.md:815`).

### 4.12 The mutation example can mislead, and the tool could prevent it

**Evidence.** `oracles.md:67` ends with `cargo test loses_visibility`. If that filter matches
nothing, Cargo exits 0 and the tool prints `SURVIVED`. The old text required the full path and
`--exact`. Today's prose does say to confirm the test ran (:71). But the open issue
`crates/mutate/docs/open-issues/a-filter-that-matches-no-test-reads-as-survived.md` records two
sessions that had read such a warning and still got the false verdict. Its sibling records full
disks reading as `caught`.

**Recommendation.** Prefer the tool repair both issues converge on: print the command's last
lines with every verdict. That fits `principle@tools-and-judgement`. Until then, add `--exact`
to the example. Old measurement for proportion: performed by hand, three of five checks in one
thaum unit were invalid (`crates/mutate/docs/design/general.md`, `one-command-owns-the-interval`).

### 4.13 Claims in commit messages

21 of 23 workflow reports in one intake, and 36 of 46 in a later one, named false claims in
messages or answers, nearly all caught before merge
(`...open-issues/the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit.md`).
Restating the rule at the commit step did not help: nine of ten later files still reported it.

**Inference:** much of this was induced. Old messages had to carry mutations, search lines,
decision lines and review records, which multiplies claims. `87fea4651` runs to several hundred
words of them. Today's advice to explain motivation and how to assess the change removes the
pressure. **Let the checklist go.** Keep one thought in "Present the changes": re-check a
count or "nothing else uses this" against the commit, or leave it out.

## 5. The record promises what the handbook no longer says

| Record | Problem |
| --- | --- |
| `docs/design/build-and-tests.md:145` "Setup requires documentation lints" and `design@methodology@documentation-lints-asked-where-the-review-relies` | False today. `references/setup.md` has no such request, and no reviewer role relies on the lints. v0.12.0 setup did (:80, :572). |
| `docs/design/build-and-tests.md:149`, `crates/cli/docs/design/general.md:91`, `crates/git/docs/design/general.md:33`, several issues | Cite "development guidance" for rules on documentation, layout and size that it no longer contains. They are plain words, so no check reports them. |
| `crates/knowledge/methodology/docs/design/planning-and-implementation.md:109-118` | Argues against shims to maintainers. Adopters get no counterpart. |
| `crates/knowledge/check/docs/open-issues/no-mechanical-check-reads-a-declared-path-s-figures.md` | Waits on a declaration mechanism that no longer exists. |
| `docs/open-issues/no-command-finds-a-recorded-mutation-whose-code-left-the-source.md` | Assumes recorded mutations are still required. |

These are independent of any choice in §4 and could be repaired first. New projects also start
with `unsafe_code = "forbid"` on the maintenance crate alone
(`crates/create/src/scaffold/xtask-cargo.toml:13`), while `design@methodology@no-security-axis`
leans on lints rather than review.

## 6. Let go, with reasons

| Old practice | Why it can stay retired |
| --- | --- |
| Bounded work as a class | Of three early uses counted, two were misclassified and caught at merge review. The owner attributed one session's problems to the path (`v0.12.0:.../docs/rejected.md:934`). Its successor test still trapped a session (§4.2). |
| A claim for every test, a recorded mutation for every test of logic | The aim was real: agents added tests on a whim. The obligation produced its own busywork. In `c590b21c7`, a seven-line table row earned a mutation of an *existing* check. |
| Triage table for adversarial failures | Four rows encode judgement that `implement.md:102-109` now teaches. |
| Operating conditions as a formal entry | "With none stated, every situation is in scope" invited hardening. `principle@judge-failures-in-context` starts from ordinary use. |
| Compulsory split scout and split issues | Bounded work kept meeting split issues that no work weighed. |
| Status line on every crate | Useful here, where nine files carry it. As a universal duty it depends on interface entries most projects lack. |
| Diff mutation sweep | Optional, and I found one trial run and no reported use. |
| Task list with a skill per group | Its reason survives, see below. |

**Keep one idea from bounded work.** The owner reported lapses at the *end* of work, and the
answer was a list written at the start and compared with the tree, not with memory
(`v0.12.0:.../docs/design/plan-documents.md:305`). As an optional technique: note what the
request, the design and the project rules ask for, such as a changelog entry or a caller
outside the tree. Before review, look for each in the diff. The lightened text retained a
version, "Update affected examples, indexes and release notes"
(`05d4d8ffb:crates/methodology/src/guidance/bounded.txt`), and it too vanished.

**Two ideas from operating conditions deserve a sentence each.** A failure the code *does*
observe is still reported even when the situation is unsupported. And handling a case at one
place beats handling it at five: compute every write first, check all destinations once, then
write (`FRAG12operating-conditions.md:16-33`). The second would make a good architecture example.

## 7. Surprises beyond the present framing

1. **Sessions rarely called the code rules too strict.** In the last large intake most
   answers were "no", and others named a cost they judged repaid
   (`RETRO79/2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.md:684-719`).
   Elsewhere mutation "found about a dozen untested behaviours"
   (`RETRO20/2026-11-14-thaum-announced-store-slice-klarch-workflow.md:816`). This sits
   awkwardly with the view that mutations were mainly overhead. The reporters were also
   following the rule, so weigh it as testimony. It suggests the loss is in *reach*: make the
   technique easy to choose, not just permitted.
2. **Repeating an instruction nearer the act did not reliably work** (§4.13, §4.12). That is
   evidence for changing tools or removing the occasion.
3. **The old suite documented its own gaps.** It had an open issue on unreviewed repairs. The
   rewrite fixed the rule and deleted the issue, incidents included, so no later editor could
   see why the fix mattered. Issues at a retired revision are a better recovery source than
   the instructions.
4. **An over-applied good rule.** The snippet rule made one plan label a decided command line
   as "illustration", leaving eleven places where an implementer could not act
   (`RETRO79/2026-12-05-...-worktree-pool-spec-klarch-workflow.md:68`). `implement.md:11` could
   say that a decided interface is a decision even when shown as code.
5. **Precedent is already in the owner's hands.** `first-contact.md` asks what to assume when
   code and design disagree. The primer's answer is at `PRIMER.md:203`, with a companion worth
   recovering at :121: before removing code as unneeded, read its comment and the commit that
   introduced it. Today's investigation method asks "try removing it in thought" and offers Git
   history, but never connects the two for deletion.

## 8. Suggested order for discussion

1. Repair the record statements in §5. No design choice needed for the first row's falsehood.
2. Decide how a code change reaches the implementation method (§4.4), since it affects where
   everything else goes.
3. Discuss one worked example covering an unexpected finding *and* its repair (§4.1, §4.2).
4. Give the correctness brief and oracles the "look beside it" technique (§4.3), with the
   tool change (§4.12).
5. Consider short additions: internal callers, performance, caller documentation, the boundary
   question (§4.5-4.8).

Together, 3 to 5 should cost a few hundred words. If they need much more, that is a sign of
restoring procedure.

## 9. Coverage and limits

**Read whole or nearly so:** the v0.12.0 development and bounded-work skills, their fragments,
six code-related reviewer briefs, plan-execution, `development.md`; both condensed texts and the
lightened one; the implementation-practice plan; today's implement, investigate, design, plan,
contribute, review, oracles, architecture, setup and code roles.

**Read in part:** primer, design, planning and review skills, `reviews.md`, review-audit plan,
today's `record.md`, `author.md` and local plans.

**Approach:** I followed content backwards with `git log -S`, compared every stage by topic,
searched today's handbook for alternate routes before calling anything lost, and extracted nine
sets of deleted retrospective analyses. I read those by keyword and by cluster, not whole.

**Limits.**

- The retrospective *analyses* are in Git. The original reports are not, so I relied on summaries.
- The Q432-470 discussion is not in Git (§2).
- No figure here is a rate. Most incidents come from two projects and one owner.
- I ran no build, test or mutation, and did not run the checker or CLI. The false `SURVIVED`
  is from the issue and the README, not reproduced.
- I did not open the sibling projects. Where thaum is evidence, it is through this repository.
- Dispatch, planning and the full set of roles are left to the parallel investigations.

**Leads worth pursuing.**

- Read the retired issue registers at `25ec38900^` against the current one, looking for problems
  dropped with their rules. I checked only those on implementation.
- Ask the owner about Q432-470: were performance, shims and caller documentation discussed?
- Thaum's original development skill, last seen by the first fork at its `e98e296`, holds the
  incidents behind "incompleteness" and the three kinds of unreachable state.
- A dispatched implementer once ran no review checkpoint because nobody said whose it was
  (`RETRO47/2026-11-13-thaum-long-draw-klarch-workflow.md:42`). Check today's delegation text.
- Watch a real review-and-repair episode under the current handbook. That is the only evidence
  that would tell whether §4.1 and §4.2 are needed.
