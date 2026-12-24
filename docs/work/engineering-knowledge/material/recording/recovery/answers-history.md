# What tools can establish: history behind choosing-structure, explicit-knowledge and meaning-of-a-pass

Input revision `6ef75346e`. Read-only except one reverted experiment on
`crates/knowledge/check/docs/design/run-model.md`. Transcript line numbers
(`L…`) are native lines of the session family
`CODEX_THREAD_ID=01a27ad6-…`, read with `journal transcript --conversation`.
Labels: **Observed** (I reproduced or read it directly), **Said** (an owner
or agent statement in the transcript or a commit message), **Inference** (mine).

## A. design@check@meaning-of-a-pass

### Lineage

| Revision | What happened |
| --- | --- |
| `b9f9d8e46` (2026-08-13) | **Said:** a planted `CR:999.9` "reported nothing, 477/477 fragments verified". A clean summary coexisted with an unverified claim. |
| `de820a4f8` (2026-08-15) | **Said:** "Most work here is done by agentic sessions, which confuse rules with one another. The tool existed to make a wrong citation impossible to write unnoticed." |
| `f2cb8e67b` (2026-08-15) | "the regime has no opt-out": a rule held back applies to every file and expires with none. |
| `1561d6125`…`b5b5495ab` (2026-11-10) | Goal `##documentation-stays-consistent` in `docs/goals/built-on-the-model.md`: "A tree that passes the checker conforms, in the texts the checker reads, to every rule the checker holds for every project and to every rule the project declares, save those the project switches off by a declaration, and nothing cited there is missing. Conformance is established by running the checker, not by a reviewer remembering the rules." First paragraph: agents change code faster than review can follow; reviews judge meaning; "a mechanical tool cannot judge meaning". |
| `b587c252d` (2026-12-19) | Goal ID kept but rewritten as "Maintain the integrity of project knowledge" (`docs/goals.md`). The pass semantics became `design@check@meaning-of-a-pass` in run-model.md. Some citers were retargeted; others were left on the goal. Text of the subject unchanged since then. |
| `174c2e07e` (2026-12-21) | Citers of `principle@incomplete-verification` that paraphrased the pass were retargeted to meaning-of-a-pass. Plan (recording-foundations.md ~L388): "meaning-of-a-pass specifies what this checker promises. The root principle guides how to design and communicate such promises." |

**Said, L32851 onwards (agent proposal, adopted as the migration approach):** "Documentation consistency goal → Revised goal. What a reader must reconsider: Does the argument concern reliability of knowledge or a particular checking mechanism?" That sorting is unfinished.

### Citers still on goal@documentation-stays-consistent (19 outside plans)

Arguing the **old checker-verdict semantics**, which the current goal no longer states (repair or retarget candidates):

- `crates/knowledge/check/docs/design/commit-messages.md:223` — "kept by running `commits`, not by a reviewer remembering it" (old goal's last sentence).
- `crates/knowledge/model/docs/open-issues/the-walk-does-not-report-what-the-per-clone-exclude-file-removes.md:47` — "met while the checker's verdict fails on a tree where any of its three conditions fails" (the old goal's three conditions).
- `crates/knowledge/methodology/docs/open-issues/audit-axes-beyond-the-design-record.md:150` — "gives reviews and audits the judging of what the documents mean…" (old goal's first paragraph, nearly verbatim).
- `crates/knowledge/model/docs/open-issues/a-backslash-or-a-drive-prefix-in-a-pointer-is-read-by-the-system.md:34` — "read as one rule for every machine".
- `crates/knowledge/model/docs/open-issues/an-ignored-path-with-no-slash-passes-by-build-state.md:16` — verdict identical on fresh and built trees.
- `docs/design/components.md:11` — "question the checker's verdict depends on, which [the goal] needs".
- `crates/knowledge/check/docs/open-issues/a-linked-manifest-splits-the-readers.md:80` — `check` passes while `commits` refuses.
- `crates/knowledge/check/docs/open-issues/index-staged-leaves-the-working-tree-s-generated-file-stale.md:74` — found by a reviewer, not the session.
- `crates/cli/docs/design/general.md:296` — quotes the new goal wording but argues gates reading an exit code as the verdict (mixed).

Plausibly fine under the **new goal** (detecting obsolete or unsupported claims): quotation mismatch, false README sentence (create issue), bare pointers and kind typos dangling, string literals, `Next release` names, slug in a quotation, link-target escapes, unread changelog `Cargo.toml`. `run-model.md:141` cites both and is fine. This split is my judgement from reading 1–3 lines of context per site.

Paraphrases of meaning-of-a-pass that use words it no longer contains: `changelogs.md:108`, `run-model.md:143`, `model/.../run-model.md:8`, `model/.../registers.md:281` ("conforms to what its manifest states"), `entities-and-headings.md:277` ("save what a declaration switches off"), `reference-lints.md:289` ("conformance is established by running the checker … not by a reader who knows the level's rules").

### Stale issue

`crates/knowledge/check/docs/open-issues/no-opt-out-reads-the-consistency-goal-more-narrowly-than-its-words.md` quotes "The goal: … save those the project switches off by a declaration" and attributes those words to `design@check@meaning-of-a-pass`. Neither the subject nor the goal contains them now. `anchors.md` no longer carries the wide reading the issue cites. The only remaining occurrence is `entities-and-headings.md:278`. The substantive residue is that the subject says "enabled rules", while `the-regime-has-no-opt-out` already names `legacy-records` as the one declaration that changes accepted forms.

### Experiment (Observed, reverted)

On `6ef75346e`, I appended `` `desgin@check@meaning-of-a-pass` `` and `` `design@check@meaning-of-a-pas` `` to run-model.md. `cargo klarch check` reported only the second. The reference count rose from 5494 to 5495. The kind typo is neither reported nor counted. Baseline: `PASSED: no findings`, walk 865 files. The file was restored, and `git status` was clean afterwards.

## B. design@knowledge@explicit-knowledge

### Problem trail

- **Tripwire register retired** (Q505–509, L41291–L43236, 2026-12-19). There were 30 tripwires: 25 in methodology, 3 in model and 2 at the root. **Owner:** premortems were once valuable, and tripwires grew out of a goal-driven "record everything" tendency. "I have not seen one trigger", and "I doubt recording these outside of a design subject has that much value."
- **Counter-evidence** (L49831 ff., 2026-12-20): "We had preserved evidence against tripwires while losing evidence in their favour." 8 of 49 firings were useful. In thaum, 5 of 6 useful cases came from a reviewer reading the standing list. This evidence is preserved in `crates/knowledge/methodology/docs/grounding/workflow-experience.md:263-278` ("When a warning changed the judgement").
- **Q703–Q706** (L65131–L65190). Integrating warnings into subjects leaves a discovery gap. The agent separated three responsibilities, preservation, discovery and accumulation: "Our previous tripwire register attempted to serve all three simultaneously. Our replacement primarily addresses preservation." **Owner:** agreed. Q706 distinguished warnings about methodology effectiveness. Adopters cannot see our register.
- **Q707–Q714** (L65219–L65268). Optional tags were agreed. On Q708 the owner said a controlled vocabulary "facilitate[s] providing an explanation of the purpose of the tags … If free they would serve little purpose above the titles themselves". On Q710, "subject is the unit of what to read at once". The other rulings were `tag:` spelling, several tags allowed and no inheritance. Q714 made the reviewer outline of warning headings the first application.
- **Q715–Q720** (L65304–L65380). Warnings are taken from both revisions, and a removed warning stays visible. The candidate-rule-silence example: "Neither version would appear in our proposed tagged heading search." Do not infer whether a warning was resolved. **Owner:** mismatched pins should produce a warning and a request for manual investigation, and only minimal machinery should be built.
- **Q772–Q777** (L68700–L68791, 2026-12-20). There are four perspectives. **Owner** on Q774: keep "the parts that argue the necessity of mechanical enforcement", which is "completely independent of any implementation". Q777 asks to diagnose a misplaced declaration when reserved syntax shows intent. `52ca4229a` then wrote the subject.
- **Owner** L68870: the checker must report "a significant problem that undermines the integrity of mechanical tools and exploration, but otherwise we can leave them to be found over time". This is preserved in `principle@migration-by-hand`.

### What exists today (Observed)

- Live design headings with `tag:warning`: exactly one, at `crates/knowledge/methodology/docs/design/instruction-delivery/writing-and-testing-methods.md:198`. Live design headings with `tag:alternative`: none. `tag:applicability`: 9 grounding headings, consumed by Query when delivering premises (`selecting-material-for-investigation.md:41`).
- The former tripwires were folded into untagged prose by `47230a406`. Examples are `design@model@git-supplies-the-walk`, with "The quiet case remains…", and `at-span-candidate-rule`.
- No tag selection exists. `partition --help` offers only `--heading`, and `show` has no tag filter. The outline does display tags (`crates/knowledge/query/src/show.rs:475-490`). The plan acknowledges this at `recording.md:39`.
- The design of the reviewer outline, base-only warnings and "requiring a verdict on each line would turn it back into the old sweep" lives only in the plan, at `docs/plans/engineering-knowledge/recording-navigation.md:223-245`.

## C. design@knowledge@choosing-structure

- **Owner**, Q691–Q692 (L63915, 2026-12-20): "There is something dangerous about leaving many things to judgement … every single item added to this category accumulates…" Also: "Prefer a rigid shape that cannot be 'wrong' over a freedom that leaves uncertainty in the meaning…" Also: "there is knowledge in nearly everything, including the way in which text refers to other texts". On optional identities: "If optional, no one bothers … agents will judge [it] out of scope … and find a workaround. Then we need a costly agent reviewer…"
- The agent's response (L49258 area) contrasted implicit meaning, explicit meaning and meaning established by construction. It said this was "incorporated into principle@structure-for-judgement" (`f08f7f97d`). The current subject keeps "prevent a mistake or make it detectable" but drops the three-way framing. The group-identity example moved to `finding-an-explanation.md:158-169`.
- Q1247–Q1250 (L91442–L91510, 2026-12-21, `64a2423b9`) consolidated three principles into two. Q1248 is the cumulative cost of small judgements, and it is kept. Q1249 says recognising an intended relationship can justify stricter syntax, while a new kind needs an argument about the knowledge gained. Q1249 is only implicit now ("For a distinction the model already carries…").
- The pre-switch `structure-for-judgement` text (`64a2423b9^:docs/principles.md:253-280`) said "Requiring such declarations can draw attention away from the investigation. Prefer evidence the work already produces". The current subject drops that sentence. It also drops the worker-reply marker and plan-identifier examples of leaving room for prose.
- The retired `purpose-of-structure-and-citations` said "Check whether a tool can actually establish the property a reader might infer from its verdict." `recording-foundations.md:329` planned to keep "what can a check establish about it" locally. The nearest homes now are `principle@preserve-opportunities-for-judgement` and meaning-of-a-pass. choosing-structure asks only what a mistaken *declaration* would lead a reader to believe.
- Evidence for the opening claim that completeness declarations add little is not cited in the subject. It is the retired `Uncited` rule, under which 13 certain reliances went unrecorded (`material/model-recovery/checker.md` §6), and the retired per-entry verdicts, where 16 of 18 closing notes went unread and whole lists were marked `unrelated` (`material/model-recovery/search.md` finding 5). The `Applies to` requirement has since been removed (no live use at HEAD), which is an application of the principle.
