# What the consistency goal used to promise, and what the opt-out question still asks

Input revision: "[knowledge-architect, xtask, agent-config, plans, model, cli]
Prepare a single contribution and retain the integration findings"
(`e6bca9049`). This is a commit of the unmerged branch. Name it by title in
the record. Every other SHA below is an ancestor of `origin/main` at
`4a55080fe`, unless marked.

Labels: **Observed** (I ran it or read it at that revision), **Said** (a
participant's words, with who said them), **Inference** (mine), **Proposal**.

## 1. Answers

1. `goal@documentation-stays-consistent` kept its identifier while its meaning
   changed on 2026-12-19. The old goal held a checker guarantee and a division
   of labour between tools and reviewers. The current goal asks us to help
   contributors detect and resolve bad claims. Of 19 citers outside plans, 9
   lean on the old meaning and 10 still work.
2. The commit citation check is worth keeping. Its closing argument is not.
   That sentence was added by a review to serve a different goal, which was
   later merged into this one. A better reason is already in the subject.
3. The opt-out issue as written is obsolete. The clause it disputes had one
   known referent, an empty harness list. The referent, the clause and the
   competing reading in Model are all gone.
4. A different opt-out question is live. `legacy-records = true` holds back a
   compiled-in rule across the whole tree. **Observed:** 562 findings appear
   when it is off. A pass does not mention it. Neither
   `design@check@the-regime-has-no-opt-out` nor
   `design@check@meaning-of-a-pass` says which rule it holds back.

## 2. How the goal's meaning moved

| Date, revision title | What the goal, or its source, said |
| --- | --- |
| 2026-09-27 "[knowledge] Two statements that disagreed with the code are corrected, and the goals follow the core and extension split" (`3b2277fa2`) | Introduces a separate checker goal, `declared-instructions-are-checked`. As read in the next revision: "no project can hold part of it back. Conformance is established by running one command, not by a reviewer remembering the instructions." |
| 2026-10-01 "Restructure the imported checker into the knowledge-architect workspace" (`831519e8b`) | First appearance of this goal's ID, in docs/goals.md: "The reviews of the workflow keep it consistent. The tool supports them." The reason: agents change code "faster than review alone can follow". |
| 2026-10-31 "[goals] Step 6 lands…" (`25410cd92`) | The checker goal is now `document-rules-are-checked`. No project can hold a rule back beyond walk exclusions and "the rules a declaration of its manifest switches off, **as an empty list of harnesses switches off the checks of the installed text**". A third goal, `documents-stay-current`, lists three conditions: references resolve, entries have their shape, generated listings match. |
| 2026-11-10 "[goals] The one pass: 21 goals in the root's goals home…" (`1561d6125`) | The three are merged under this ID. "save those the project switches off by a declaration" survives **without its harness example**. |
| 2026-12-19 "[…] Adopt the revised foundations and reconnect dependent decisions" (`b587c252d`) | Rewritten as "Maintain the integrity of project knowledge". The verdict semantics move to `design@check@meaning-of-a-pass`. |

**Said (owner).** In the foundations discussion, asked whether integrity of
project knowledge deserves its own goal (Q32), the owner answered "Q32 I think
so too." The agent's stated reason was that a record can be internally
consistent and still contain false claims. Source at `b587c252d`:
docs/plans/project-foundations/material/transcripts/1.txt, lines 4455-4483
and 4617. The change of meaning was deliberate. The ID was reused.

**Correction to the earlier answers-history report.** Its table starts this
goal at `1561d6125`. The ID is older (2026-10-01), and the sentences people
still paraphrase came from two *other* goals merged into it. It also calls
the three conditions in the per-clone exclude issue "the old goal's". They
belonged to `documents-stay-current`. Before `1561d6125` that issue cited
`goal@check@documents-stay-current`. The merge redirected the citation and
left "its three conditions" pointing at nothing.

## 3. The commit citation check

Subject: `design@check@branch-shas-are-refused`,
crates/knowledge/check/docs/design/commit-messages.md:183-240. The passage in
question is at lines 223-225.

### Where the reasons came from

- **Said (owner)**, in "commits refuses a citation of a commit of its range by
  SHA, where the manifest turns it on" (2026-10-02, `0a60241b1`): "maybe we
  could add a check in the gates that looks for references to commit sha's of
  the current branch". The owner then placed it in `commits`, because the core
  "already scans and models the git history (AFAIK)" and a gate "would
  probably duplicate quite a bit". No goal is mentioned.
- The first version of the subject argues only the consequence: "a citation
  of one would name nothing once the branch merges."
- The closing sentence was added the same day by "[review] Four reviewers read
  the branch-SHA check…" (`00bbb2397`), citing
  `goal@core@declared-instructions-are-checked`. It borrowed that goal's
  wording, "not by a reviewer remembering".
- The citation was redirected at each goal merge. The sentence never changed.
- "[check] `commits` refuses a citation of any commit of the branch by SHA…"
  (2026-12-14, `fb55f9191`) records the strongest practical reason: judging
  only the range let a bad citation through until the merge gate, after the
  push. The owner proposed widening the refused set to the whole branch.

### What I ran

In the disposable checkout I added a sentence citing HEAD's SHA to a plan
document and committed it.

| Run | Result |
| --- | --- |
| `check` on the tree | PASSED |
| `commits` with the option on | FAILED, names the file, the line and the repair |
| `commits` with `refuse-branch-shas = false` | PASSED |

So `check` alone gives no warning. I did not repeat the GitHub probe showing
that a rebase merge rewrites SHAs. That remains a report, in
`design@knowledge-architect@no-branch-sha-is-cited`, with steps to redo it.

### What holds

| Reason | Status today |
| --- | --- |
| After a rebase merge the citation names nothing, so a reader cannot follow the evidence | Holds. This is what connects the check to the current goal: a claim loses its support. |
| The SHA still resolves on the branch, so its author sees nothing wrong | Holds. **Inference** from the mechanism, and the best argument for a tool. |
| Judging the whole branch reports it while an amend still repairs it | Holds, already in the subject. |
| `commits` already has every input | Holds. It explains placement, not need. |
| The goal assigns this to a tool rather than to a reviewer's memory | Lost. The current goal assigns nothing. |

**Proposal** for lines 223-225, keeping the citation:

> The SHA still resolves while the branch exists, so its author sees
> nothing wrong. After the merge a reader can no longer follow it to the
> evidence. Reporting it before then serves
> `goal@documentation-stays-consistent`.

## 4. The opt-out question

### What the rule was for

- "rework how the knowledge tool parses documents and enforces rule citations"
  (2026-08-15, `de820a4f8`) introduced a per-rule deferral for one migration.
  Deferred rules still ran, and their findings were "counted and printed as a
  backlog on every run". A backlog of zero was reported as an entry to delete.
- "knowledge: the regime has no opt-out, and the migration's scaffolding is
  gone" (same day, `f2cb8e67b`) removed it. **Said (commit author):** it left
  "a way for any tree to be conformant with less than the regime — a rule held
  back applies to every file and expires with none." The rejected alternative
  added that the self-retiring report "did nothing about that".
- The original subject cites **no goal**. "The constraint derives from" a
  goal was added later (present by 2026-10-25).

### Why the issue exists, and why its premise is gone

Issue: crates/knowledge/check/docs/open-issues/no-opt-out-reads-the-consistency-goal-more-narrowly-than-its-words.md,
opened by "[…] Step 4: the principle candidates judged…" (2026-12-04,
`df1870327`).

1. The question had already been examined on 2026-11-10 (Q11a). The analysis
   first saw a conflict. The triage classed it "SETTLED BY THE RECORD": both
   sides named the same single declaration, the harness list, and the manifest
   held no other. Its author read the field list, not every code path.
2. The same review asked whether the clause was the owner's intent. It was
   **dropped before reaching the owner**: "A question of how much, left open.
   `design@check@the-regime-has-no-opt-out` holds it." I found no owner ruling
   on opt-outs in general. Do not attribute one.
   (docs/goal-reviews/ at `d840cd760`; those files left in `c35fe607c`.)
3. The harness exception was retired on 2026-12-17. "[…] Adopt the executable
   workflow in this repository" (`25ec38900`) removed the paragraph "One
   declaration removes obligations". "[…] Record supported clients and
   distinguish historical checks" (`4f79a7208`) removed Model's wide reading.
4. The goal clause went on 2026-12-19 (`b587c252d`). In that discussion the
   agent separated four questions: does the owner want a prohibition, is it
   good design, does the code do it, and does the goal require it? It judged
   the fourth unsupported. (Same transcript, lines 5275-5295.)

The issue now quotes a goal sentence that no longer exists and credits it to
`design@check@meaning-of-a-pass`, which never contained it. One echo of the
wide reading survives: "save what a declaration switches off", in
crates/knowledge/model/docs/design/entities-and-headings.md:278.

### What today's checker does (observed)

| Change to this repository | Result |
| --- | --- |
| None | PASSED, 870 files |
| Add `[lint] exempt-files` or `[migration] defer` | FAILED: a table no extension reads "looks like a check in force" |
| Skip a register's home (docs/open-issues) | Stops at phase 2 with one finding |
| Break a reference in the root README | FAILED, 1 finding |
| Same break, README added to `skip-files` | PASSED, 869 files. The excluded file is not named. |
| `legacy-records = false` | FAILED, **562 findings**, all missing internal headings. Phase 4 not judged. |

I restored the checkout after each run.

### Which arguments survive

**Hold.**
- One way to silence a rule is a way for an agent stuck on a finding to pass
  without repairing it. `design@check@checked-sentinel-values` (prose.md:209-213)
  gives the concrete case.
- A declaration nobody reads looks like a check in force.
- Excluding a register home would make a whole register pass unread.
- A file exemption can end with its file. A rule exemption has no such end.

**Overstated or lost.**
- "The goal requires it." Lost. Argue it as design.
- "Conformance means the same thing in every tree." Overstated, and already
  removed from the subject. Walk rows, declared registers, optional checks and
  the legacy window all change what a pass covers.
- "Conforms to every rule the checker holds." False here while the window is
  open. Six paraphrases survive (section 5).
- "Files named are leaving the tree." True of the extension exemption it
  describes. It does not explain walk exclusions: `crates/testing/tests` is
  excluded permanently, for another reason.

### The live question

The legacy window resembles the deferral removed in August. It applies to the
whole tree and no date ends it (`issue@model@retiring-legacy-records`). In one
respect it is quieter. The old deferral printed its backlog on every run. The
new one needs a separate command, `cargo klarch migration`, and `check` prints
only `PASSED: no findings`.

There are good reasons for the window. `design@model@record-migration-window`
and "What can wait for an editorial visit?" in Model's registers.md explain
that forced headings would invite repeated titles, and that identity and
boundaries are still enforced. I am not suggesting closing it.

The gap is in what a reader is told.
`design@check@meaning-of-a-pass` mentions only "historical instruction
pointers". `principle@incomplete-verification` asks us to make such a limit
visible where someone relies on the answer.

**For the owner or main session:** should `check` say that the window is open,
perhaps with the count? The text repair does not depend on the answer.

## 5. Where to make changes

### Citers of the goal: 9 to change

| Site | Problem | Suggested destination |
| --- | --- | --- |
| check/docs/design/commit-messages.md:223 | Old division of labour | Keep the goal, replace the reason (section 3) |
| docs/design/components.md:11 | "question the checker's verdict depends on" | `design@check@meaning-of-a-pass` |
| cli/docs/design/general.md:296 | Quotes the new goal, argues that a gate must tell "did not run" from "passed" | `principle@incomplete-verification` (its Execution row) |
| model issue the-walk-does-not-report-what-the-per-clone-exclude-file-removes, :47 | "three conditions" of a retired goal | `design@check@meaning-of-a-pass`. Drop the clause and keep "a pass on one clone can judge fewer documents". |
| model issue a-backslash-or-a-drive-prefix…, :34 | Goal "read as one rule for every machine" | State the consequence directly: passes locally, fails in CI. `design@model@unportable-names-refused` is already cited. |
| model issue an-ignored-path-with-no-slash…, :23 | Verdict depends on disk state | `design@model@ignored-targets-are-not-asserted` suffices. Drop the goal. |
| check issue a-linked-manifest-splits-the-readers, :80 | `check` and `commits` disagree | `design@model@links-are-no-documents` is already cited. Add meaning-of-a-pass if a second reason helps. |
| check issue index-staged-leaves…, :74 | A stale generated file found by a reviewer | `design@check@index-staged-write` carries it. Drop the goal. |
| methodology issue audit-axes-beyond-the-design-record, :150 | Says the goal "gives reviews and audits the judging" | Keep both goals. Say that detecting contradictions needs someone to read beyond a diff. |

Paths starting check/, model/ and methodology/ are under crates/knowledge/.
cli/ is under crates/. The destinations are my judgement.

### Citers that still work: 10

These concern a claim that dangles, contradicts or misleads:
versions-and-releases.md:274, run-model.md:141, and the issues on the "no
entry yet" sentence, string literals, a slug in a quotation, link-target
escapes, shortened kinds, the unread changelog Cargo.toml, bare pointers and
unchecked quotations.

### Paraphrases of meaning-of-a-pass that promise too much: 6

- check/docs/design/run-model.md:143
- check/docs/design/changelogs.md:108
- check/docs/design/reference-lints.md:289 ("not by a reader who knows the level's rules")
- model/docs/design/run-model.md:8
- model/docs/design/registers.md:281
- model/docs/design/entities-and-headings.md:277 (also "switches off")

Each argument needs only this: silence would be read as a pass over input
nobody checked. Say that and cite the subject without restating it.

### The two central subjects and the issue

- `design@check@the-regime-has-no-opt-out`: say what is protected (an agent
  cannot clear a finding by silencing its rule). Name the legacy window as a
  deliberate tree-wide exception that defers missing internal headings.
- `design@check@meaning-of-a-pass`: add the missing headings beside the
  instruction pointers. Its second paragraph already states the division of
  labour the old goal carried.
- The opt-out issue: delete it once those edits land. If the visibility
  question stays open, record it as a new issue, or in
  `issue@model@retiring-legacy-records`. Rewording the old one would keep a
  dispute about a sentence nobody holds.

## 6. Coverage and gaps

- Read: all 19 citers with about 20 lines of context; the goal at each
  revision in section 2; the opt-out subject at `f2cb8e67b`, `831519e8b`, just
  before `b587c252d`, and today; the origin and two later revisions of the
  commit check.
- The foundations transcript was searched by keyword, with the relevant
  passages read. An owner remark on opt-outs in other words could be missed.
- Journal searches through observation 3707 found nothing on the opt-out
  question beyond the earlier report and copies of the record. I read two
  transcript ranges by keyword, not the whole conversation.
- The citer count comes from a literal search of tracked text outside
  docs/plans. Arguments using the old meaning without the citation are not
  counted, apart from the six paraphrases.
- I did not run the test suite or examine other projects, including Thaum.
