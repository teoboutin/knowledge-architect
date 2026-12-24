# Independent review: exposition changes to durable design and grounding

Subject: uncommitted working-tree changes on `engineering-knowledge`, compared with
`cc62c95df`. Perspective: a successor who wants to preserve and challenge the reasons
(knowledge integrity, with attention to authority, reach and limits). Organisation and
syntax are deferred, as the assignment asked.

**The subject changed while I reviewed it.** The handbook text (`record.md`, bundle and
installed copy) changed during the review. Some changes added the slot explanation, the
"Suppose … the owner asked" paragraph, the fenced Markdown example and "Preserve them as
grounding". I reviewed the state of the tree at 2026-12-20 22:48 CET (`git diff cc62c95df`
had a sha256 prefix of `cc192da57da3`). The design, grounding and changelog files did not
change between my two reads. Any edits made after that time are outside this review.

## Sources examined

- Changed files: `crates/methodology/docs/design/project-knowledge.md` (`##explaining-design`),
  `crates/knowledge/docs/design/project-knowledge.md` (`##design-subjects` addition),
  `crates/knowledge/docs/design/methodological-knowledge.md` ("What is left when we retire the
  activity?"), `crates/methodology/docs/grounding/workflow-experience.md` ("Report form
  incidents"), the handbook `record.md` (bundle and installed copy), both changelogs, the plan
  `docs/plans/engineering-knowledge/recording.md` (exposition trials and "What the exposition
  examples teach").
- The owner discussion: `target/exposition-disc.txt` (Q869–Q876).
- Historical evidence I followed myself:
  - the deleted Query issue at `2295bd4d1` and its repair at `c3ed11f75`;
  - the Query design subject at `5f883f650^`, the fix commit `d0ba6a451`, the spec
    `record-search-verdicts` at `c8297a46c`, the `--check` commit `a4543abf1` and the tag
    containment of each;
  - worktree commits `1a88eac7c` and `1e0271968`, the current worktree-pool record
    (`slot-persistence`, `take-resets-slot`, `a-failed-feature-run-leaves-nothing-of-its-own`),
    `src/unrecorded.rs` and the test in `src/take.rs`;
  - Git commit `9be9bdb00`, the current `design@git@repository-variables-dropped`,
    `design@git@index-file-variable-kept` and
    `issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook`;
  - archived retrospectives in `~/Documents/retrospectives/archives` from 2026-10-31 to
    2026-11-25, searched for relation, verdict and `--check` failures. I read the version
    section of each one I relied on.

## Claims confirmed

These need no action. They are listed so a successor knows they were checked.

- **Report form incident counts are accurate.** Across three searches, 13 of 45 searchers gave
  a refused relation. One session sent the lines back, and another normalised them with a script.
  The three searches were two in this project and one in thaum. The figures match the issue at
  `2295bd4d1`.
- **`5f883f650` removed the worklist implementation.** That includes `crates/query/src/worklist.rs`
  and its submodules.
- **Git environment measurements are accurate.** Under `git commit -a` and `git commit <paths>`, a
  pre-commit hook receives `.git/index.lock` or `next-index-<pid>.lock`. Repository variables are
  dropped, `GIT_INDEX_FILE` is kept and worktree operations refuse it. All of this matches
  `9be9bdb00` and the current Git record.
- **The worktree excerpt matches the code and record.** A worktree git made before failing is
  removed only while no index entry is hidden, tracked files match and HEAD is detached at the
  requested commit. Otherwise it is kept and reported. This matches `take-resets-slot` and
  `unrecorded.rs`. The "already exists" manifestation before the fix is asserted by the test in
  `take.rs` and described in `1a88eac7c`.
- **The owner discussion is reflected faithfully at the level of decisions.**
  - Q872, mechanism over root cause: the reasoning is carried in `##explaining-design` and in the
    handbook ("A useful explanation can leave the root cause open").
  - Q873, content separated from opening: carried.
  - Q874, informative headings with generic ones still allowed: carried, including the "Limits"
    nuance.
  - Q875, problem relevance separated from what solving it taught: carried in both knowledge
    design files. Its placement in `methodological-knowledge.md` honours the owner's emphasis
    ("very important in particular for developing methodology").
- **The record no longer overstates the report form's cause.** The earlier Query subject asserted
  "a searcher reads the table once and applies it from memory" as established. The new texts say
  that the incidents establish neither why the mistakes occurred nor whether the remedy worked.
  This is a real improvement in calibration.

## Findings, most consequential first

### 1. The owner ruling on hook support stays in a commit message and a plan. The open issue reads as if no grounds exist

**The evidence exists outside the durable record.** `9be9bdb00` records: "The owner ruled that
`check --staged` be usable as a pre-commit hook." It also gives the session's interpretation
that this follows from `design@core@staged-tree-source`. The discussion identifies this as the
key gap: the reported ruling is established, while part of the reasoning is still open. The plan
records it as "a lead for" the issue.

**The durable texts do not record it.**
- `issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook` still says only that
  no head argues the capability. It lists "the owner's word" as one possible trigger for a
  resolution, without citing the word already on record.
- `##explaining-design` says the trial "leaves the separate question of why to support hooks
  open" and points to that issue.

**Consequence.** Once the plan retires, a successor finds a capability that looks unargued and
unattributed. They may treat a ruled capability as negotiable, or ask the owner again for a ruling
they already gave. That is an authority question, not one of organisation.

**The handbook passage adds a smaller problem.** It now reads "Suppose the only further evidence
is a note saying the owner asked…". The advice to preserve who asked for what, and to leave the
reason open, is sound. But "asked" is weaker than what the project actually has, which is a
*ruling*. The passage also does not say what that evidence settles. A ruling binds the capability
until the owner revisits it, even though its reason is unknown. A reader could take "needs a
further argument" to mean that a capability without a stated reason is open for removal.

**Suggested direction.**
- Add the lead to the issue: the commit, the word "ruled", the session's interpretation labelled
  as such, and what remains open.
- In the handbook, say that a recorded request or ruling settles who decided and the scope, and
  leaves only the reason open.

### 2. The trial behind the shipped Git example lives only in the plan. The durable design cites a subject that does not hold it

**The handbook states an observed trial.** It says: "In a trial with Git 2.53.0 … the
pre-commit hook saw the edit through the index named by `GIT_INDEX_FILE`. With that variable
removed, it saw the previous content. The commit included the edit."

**That content-level trial was run on this branch.** It is recorded only in the plan, under
"What the exposition examples teach", with `git show :tracked` and HEAD holding the new content.
The same paragraph also reproduces the worktree behaviour: a failing post-checkout hook leaves a
listed worktree, and a second add reports that the path already exists.

**The durable record does not hold it.**
- `##explaining-design` says "The index trial in `design@git@index-file-variable-kept` helps
  explain that behaviour".
- That subject measured only the *values* of the variables with `env | grep '^GIT_'`. Its claim
  about content ("`.git/index` still holds what was staged before") is an inference from Git
  semantics, which `9be9bdb00` also phrased as "would judge".
- So the durable citation points to weaker evidence than the shipped example claims. Once the
  plan is archived, nothing maintained records the observation the handbook asserts.

**Suggested direction.** Record the content trial where challengers will look. That could be the
measurement list in `index-file-variable-kept`, which would also turn its inference into an
observation, or the methodology grounding. Then make the design cite that record.

### 3. The report form lesson keeps the least-supported mechanism and loses the levers that were actually pulled

This is the section most directly about "what obsolete procedures can teach". Its calibration is
good, but its content is narrower than the evidence.

**a. The line-level data points to other mechanisms.**
- The issue at `2295bd4d1` breaks down one search, 2026-11-03, with 113 refused lines:
  - 72 were `may-bear` lines carrying a relation, which no grade of that kind admits;
  - 38 were relations written as free text;
  - only 3 were relations meant for a different entry kind.
- `methodological-knowledge.md` summarises the incident as "relations their assigned entries did
  not admit. The permitted vocabulary varied by entry and was explained away from the point of
  use."
- That emphasises the per-kind vocabulary. In the only search with line counts, that explanation
  covers 3% of the lines. A conditional field (a relation only with `bears`) and a free-text slot
  in a structured field are better candidates on this data.
- The grounding mentions these categories only qualitatively. A successor designing structured
  answers should know which kind of error dominated where it was counted.

**b. The response was more than "printing the choices".**
- The fix (`d0ba6a451`, from spec `record-search-verdicts` at `c8297a46c`) did print the admitted
  values per line.
- It also merged grade and relation into one verdict and removed `may-bear`. That removed the
  dominant error class by construction.
- Release v0.10.0 also introduced `worklist --check` (`a4543abf1`), so searchers could verify
  their own reports before returning them.
- The spec itself notes that the new shape "names no verdict the role admits" unless the skeleton
  names them. So printing the choices was a deliberate addition on top of the restructuring.
- The durable text offers "Showing the choices locally is one approach worth trying". It is
  silent on the two other levers: shrinking the space of combinations, and letting the reader
  check their own output.

**c. Later evidence exists, and it is confounded.**
- The grounding says the figures "provide no comparison with the later one". That is true of the
  figures, but a successor may infer that no later evidence exists.
- Archived retrospectives from projects using v0.10.0 report no refusals of relations or verdicts.
  That absence is weak and confounded by (b).
- The same retrospectives show the new structured field failing almost universally: verbatim
  quotations checked by `--check`.
  - 2026-11-13, thaum (`thaum-long-draw`): 14 of 14 searchers.
  - 2026-11-13 (`split-guidelines-plan-directories`): 19 of 19 searchers whose first run is
    reported.
  - 2026-11-14 (`conformance-before-harvest-slice`): 22 of 25 searchers.
  - 2026-11-14 (`planned-splits-slice`): every searcher that reported its first run.
  - Each searcher repaired its report with its own script.
- For someone proposing structured answers, this is the more transferable observation. The form
  kept producing mechanical repair loops after the vocabulary fix, and they moved to a new field.

**d. Another pre-fix instance is missing from the count.** The 2026-11-12 thaum retrospective,
under v0.9.0, which predates the fix, reports that 4 of 14 searchers gave a relation their role
did not admit. The count of 13 of 45 is the issue's count, made at the 2026-11-07 intake, not a
complete tally. The grounding should say so.

**e. A ruled-out rival carried a transferable principle.**
- The issue's "Ruled out" section rejected letting the dispatcher repair refused relations.
- The reason: choosing a relation routes an act, so it is grading, which belongs to the searcher.
  Only dropping a relation from a `may-bear` line is mechanical.
- The principle that whoever owns the judgement a field carries decides who may repair it outlives
  the form. It is not preserved anywhere live.

**Suggested direction.**
- Extend the grounding item with the line breakdown, the extra instance and the confounds of
  v0.10.0.
- Add a short note on the later failures with quotations. They fall outside the issue's period, so
  they would be a separate item.
- Let the design passage name the alternative mechanisms and the levers, without claiming any of
  them worked.

### 4. The worktree citation lands on a subject that lacks the manifestation. The most instructive obsolete reasoning is only in commits

**The cited subject does not explain the chain.**
- `##explaining-design` asks the reader to "follow registration, hook failure and retry" to
  understand the "existing directory" error, and cites `design@worktree-pool@take-resets-slot`.
- That subject explains the checks after a failure. It never mentions the retry, the
  "already exists" message or why it hides the first error.
- The chain is in `1a88eac7c`, the comment near `take.rs:550`, and the test asserting
  `!why.contains("already exists")`. `slot-persistence` has only the clause that such a worktree
  "is no slot".

**The successor loses the reasoning that was later corrected.**
- `1a88eac7c` justified removal under `principle@a-tool-s-writes-lose-nothing-the-project-wrote`:
  the worktree is "what the run itself wrote".
- `1e0271968` found that a failed checkout could remove work, because the hook's writes are not
  the run's.
- That corrected authority argument is the clearest evidence for the design's own claim ("ask who
  could have changed the checkout and whether they relinquished that work"). The current
  durable texts carry only the conclusion.

**Suggested direction.** Cite both commits beside the subject, as the plan does.

### 5. The durable design omits the framework's provenance, limits and example rationale

**The design does not say where the framework came from.**
- The eight concepts and six openings in `##explaining-design` and the handbook came from three
  cases chosen and analysed by the session that proposed the framework (Q869–Q871).
- The owner agreed to them in Q872–Q876.
- No writer has yet used them to produce a subject, and the design does not say so.
- After the plan retires, a successor sees an apparently settled framework. They cannot tell that
  it is owner-agreed, which constrains changing it, or that it is untried, which invites a trial.

**Two smaller gaps:**
- **The experimenter case is invented.** `##explaining-design` presents it ("An experimenter
  comparing response times…") without saying so. Only the plan calls it hypothetical. A
  challenger may look for project evidence that does not exist.
- **The owner's reason for the Git examples is missing from durable texts.** Q876 chose them
  because they are concrete and use a tool everyone knows, with a caveat about reach: "not
  everyone would do this", since not everyone runs hooks. Neither the reason nor the caveat
  reached a durable text. A successor replacing the examples with abstract ones would not know
  what the owner valued.

### 6. Minor exposition points

- **Two different homes for a lesson.** The handbook's last paragraph says to "Give it a home with
  the problem that remains", right after describing a problem that left with the form. The
  knowledge design says "where it informs a live question". The latter is clearer and the two
  should agree.
- **Unattributed "we" in the shipped Git example.** "Our checker discovers…" is a real
  knowledge-architect behaviour. Adopters receive this text, and unlike the worktree case it is
  not introduced as a possible account or excerpt.

## Coverage and uncertainties

- **Covered:** every changed design, grounding and handbook passage against the discussion, the
  plan, and the commits and retrospectives named above.
- **Not covered:**
  - organisation, syntax and catalogue effects, which were deferred;
  - the changelog wording beyond accuracy;
  - other handbook methods that may refer to "subject" in the old sense;
  - retrospectives outside 2026-10-31 to 2026-11-25. I did not read every retrospective in that
    range whole; I searched them.
- **Finding 3c is an absence.** The lack of later relation or verdict refusals comes from keyword
  search. It shows only that nothing was reported, not that nothing occurred. I treat it as
  confounded, not as evidence that the fix worked.
- **Finding 2 depends on the plan's account.** I take its record of the trial on this branch as
  accurate. I did not rerun the trial, because the assignment excluded routine runs and
  reproduction was not needed to show where the evidence lives.
- **Thaum's version is taken from its retrospective.** That the 2026-11-12 thaum session used
  v0.9.0, before the fix, rests on the pin stated in its version section. Tag containment shows
  that `d0ba6a451` first appears in v0.10.0.
- **Earlier states of the handbook text were not reviewed.** It changed during the review (see the
  top of this report).
