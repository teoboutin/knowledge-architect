# The checker as engineering assistant: what its rules, diagnostics and repairs actually did

Input revision: `9fc1055f8` ("[plans, knowledge-architect, query, methodology, model] Recover what
readers could find through older record conventions"). Investigated in a disposable checkout with
the checker built from that revision (`cargo build --release -p knowledge-architect`). Experiments
edited files temporarily and were reverted; no project file was changed.

Labels used throughout:

- **Incident**: an event recorded in history (commit message, issue instance, retrospective file).
- **Verified**: something I reproduced or measured on the input revision.
- **Mechanism**: a recorded or proposed explanation, not itself an observation.
- **Inference**: my own reasoning from the evidence.

## Milestones used

| Revision | Subject (abbreviated) | Role here |
| --- | --- | --- |
| `1d94f7614` | The design of an MTG rules engine, and the system that records it | First commit; the checker began inside thaum |
| `de820a4f8` | rework how the knowledge tool parses documents and enforces rule citations | Founding statement of purpose |
| `b1c7fb616` | knowledge: the tool the citation migration needed | First large migration under checks |
| `f2cb8e67b` | knowledge: the regime has no opt-out, and the migration's scaffolding is gone | First retirement of a migration mechanism |
| `ac96ac649` | the tree speaks the anchored grammar, and the decisions land in the tool's design home | Anchored references replace bare paths |
| `v0.12.0` = `496e6a506` | last agent-skills release | Installed skills, primer, `rejected`/`tripwire` registers, plan layout |
| `a9dec4138` | [check, create, cli, model, testing] Retire live installation and prefix-based deletion | Shipped-text checks and primer test removed |
| `25ec38900` | Adopt the executable workflow in this repository | `skill@`/`primer@` era ends here |
| `0f0fe26db` | [plans] Link the integrated trial and test context across the goal transition | Executable guidance (`crates/methodology/src/guidance/*.txt`) |
| `a93779630` | Open the register transition and move active plans together | Plan layout, issue format, reliance rule relaxed; legacy flag |
| `b587c252d` | Adopt the revised foundations and reconnect dependent decisions | Principles moved into design; `meaning-of-a-pass` |
| `47230a406` | Keep alternatives and warnings beside the choices they explain | `rejected`/`tripwires` registers migrated |
| `1c50685b4` | Organize the methodology record by subject and leave migration mode | This repo leaves `legacy-records` |
| `c4a8bd70a` | Connect handbook wording to its governing design | `%%` maintenance comments citing design |

## Summary of main findings

1. **Purpose was always "make a wrong citation impossible to write unnoticed"** (`de820a4f8`). The
   recurring failure is the same from August to December: where a check has no satisfiable or
   known form, writers escape it (four sessions, four escapes in `b1c7fb616`; ten-plus instances of
   pointers written bare; owner quotations bent; Ventus renaming product-code literals; the
   migration's slashed identifiers). Strictness without a teachable accepted form converts checked
   relationships into invisible ones.
2. **Forced visits do not produce reconsideration.** Verified: the foundations rename rewrote the
   exact line `crates/check/docs/design/generated-files-and-fixes.md:146` from
   `principle@safe-fix-definition` to `design@check@safe-fix-definition` but kept the claim that the
   subject "refuses a fix that touches git", a clause the cited body had dropped two days earlier at
   `a9dec4138`. The checker passes.
3. **Teaching moved onto diagnostics, which arrive only after writing.** The v0.12.0 primer stated
   the whole reference model with a test tying it to the checker; both are gone. Today `**Applies
   to:**`, `path@elsewhere@`, `planned@`, `register@` are taught nowhere in the handbook; repair texts
   are the only teacher. They are good repair texts (verified), but they teach late.
4. **The checked link between method text and its rationale collapsed** from roughly 1,300
   `skill@`, 633 `primer@` and 103 `agent@` references at v0.12.0 to two `%%` comments in the
   handbook sources and one `path@` reference.
5. **Reverse lookup has verified blind spots**: 95 citation sites of 66 live entries in
   `crates/testing/tests/*.rs` (excluded from the walk) are invisible to `show`; ten doc-comment
   sites there still cite renamed `principle@…` ids. Former instruction pointers became plain
   phrases ("recording guidance", 37 sites) and at least one now states a stale premise.
6. **Silent classes remain**: a typo in the kind (`desgin@`, `des@`, `assume@`, `iss@`) passes and is
   not even counted. Open since `d21eac140` (2026-10-25). The surviving design text says the review
   of a migration after a grammar change must look for such spans, which applies directly to the
   planned syntax changes.
7. **Required structure without a consumer**: `**Applies to:**` is required on every principle and
   assumption, but 25 of 27 principles say `*`, and no tool outside `check` reads applicability or
   reliance today. The reliance `Uncited` rule's history is a well-evidenced case of a check
   suppressing recording (13 certain reliances omitted).
8. **Relaxations were mostly evidence-backed**, and migration was more faithful than feared:
   every evidence-bearing `rejected` entry (136/136 across three censuses) still has its figures
   somewhere in the tree. The losses are in purposes and techniques (why a workaround cites its
   issue; why a partial reader needed separation), not in measurements.
9. **Cross-cutting benefits easy to miss**: branch-SHA refusal keeps subject citations valid
   across rebase merges (the plan itself depends on this); manifest rows are checked to exist so a
   stale exemption cannot silently exempt new content; deletion yields a complete inventory of
   dependents, Rust comments included; retired kinds get purpose-oriented repairs; checked
   structure feeds downstream readers (`show --without-supplement`, generated indexes).

## 1. Origins: what the checker was for, and the first lapses

**Founding purpose (incident, message of `de820a4f8`).** "Most work here is done by agentic
sessions, which confuse rules with one another. The tool existed to make a wrong citation
impossible to write unnoticed." Citations were `CR:` markers with quotes verified against a pinned
corpus of the Comprehensive Rules. Its descendant is `issue@check@citation-regime-over-any-pinned-text`
(`crates/check/docs/open-issues/citation-regime-over-any-pinned-text.md`), which recording.md
already names for checked quotations.

**Misleading confidence from the start (incidents).**

- `b9f9d8e46` "Record two end-of-session findings: a checker gap and an unrecorded reading": a
  planted `CR:999.9` with no quote "reported nothing, 477/477 fragments verified, 0 unmarked
  references, and CR~999.9 does not exist". A clean summary count coexisted with an unverified claim.
  Found by "sweeping the session rather than by the gate".
- `b1c7fb616`: the tool's own `rules show` command printed normalised apostrophes, "teaching every
  session to write quotes that verify and differ from the pinned text" — 81 sites, 64 written by
  the migration under the defect. The assistant taught the wrong form and the check accepted it.
- `de820a4f8`: "Two claims this branch made about itself were false ... Three reviewers found it
  independently and no checker could." Also a mutation sweep "found eight behaviours no test
  pinned"; from then on each repair was pinned by a test verified by breaking it.

**Escapes from unsatisfiable rules (incident, `b1c7fb616`).** "`identifier-full-quote` and
`parent-rule-is-not-its-subrules` were JOINTLY UNSATISFIABLE ... Four sessions hit it independently
and invented four different escapes." This is the earliest instance of the pattern in section 2.

**Migration scaffolding retired at once (incident, `f2cb8e67b`).** A deferral mechanism counted a
backlog per rule and reported "a backlog of zero ... as an entry to delete, so the list cannot
outlive the work". It was removed after the migration: "a rule held back applies to every file and
expires with none". The same commit established "A DURABLE FILE MAY NOT POINT AT `docs/plans/`"
(pointers "guaranteed to dangle") and measured the write-time hook: 2.07 s blocking every Write and
Edit; "Twenty-one migrating sessions ran `cargo knowledge check` ... explicitly ... it fired
alongside them and caught nothing they were not already finding." Removed.

**Declared rows are checked (incident, `b1c7fb616`).** "a stale `exempt-files` row silently exempts
whatever is created at that path" led to checking that every manifest-declared path exists. This
survives (`knowledge-architect.toml` `[walk]`: "Every row is checked to exist"; unmatched
citation-free globs are reported).

**Implications.**

- Today's `legacy-records` flag (`a93779630`) parallels the August deferral. The early design made
  the mechanism announce its own retirement; the current flag does not report when a tree no longer
  needs it (the `migration` command lists sites, and `issue@model@retiring-legacy-records` sets no
  date). Inference: a "nothing left, remove the flag" signal is cheap and has precedent.
- Any new declaration that carries project knowledge (for example a future replacement for
  `search-whole-for`) should be checked to resolve, for the reason recorded in `b1c7fb616`.
- Timing of checks was measured, not assumed: write-time checks added cost without catching more.
  Teaching that must precede writing cannot come from the checker at all (section 3).

## 2. The recurring failure: a finding without a known form drives escapes

Suspected mechanism, as recorded in
`crates/check/docs/open-issues/pointers-written-bare-to-clear-a-finding-reach-no-check.md`: "a writer
who meets a finding with no form it recognises removes the backticks, and nothing reads text
outside backticks unless it is reference-shaped." Instances below are all incidents.

| Case | Source | What the writer did | Was a checked form available? |
| --- | --- | --- | --- |
| Jointly unsatisfiable quote rules | `b1c7fb616` message | four sessions, four escapes | no (rules conflicted) |
| Pointers written bare, ten-plus instances | issue above; first three, thaum 0.7.0, intakes 2026-11-01, 2026-11-11, 2026-11-22, thaum pin move 2026-12-02 | removed backticks, wrote plain paths or `#slug` | often yes, but the finding did not name it |
| Owner quotations bent to pass | v0.12.0 `crates/agent-skills/docs/rejected.md` `##owner-words-quoted-in-head`; summary in `crates/methodology/docs/grounding/workflow-experience.md:129` | turned spans into placeholders or bare forms | no form for quoted historical references |
| Product code renamed for a doc lint | Ventus, `1c59b37d8^:docs/retrospective-reports/2026-12-01-ventus-protocol-slice-2-klarch-workflow.md` § plain-word-slug-false-finding | renamed test literals and two supervisor labels; repair asked to rename the entry instead | partly; none for a run-time directory string |
| Commit-message references stale after rebase | `crates/check/docs/open-issues/a-record-of-a-deliberation-has-no-form-for-an-entry-another-branch-removed.md` | words, successor references, `filter-branch` (8 of 10 commits failed once) | no |
| Migrated issue excerpts | 27 files say "References in excerpts are paraphrased"; 10 say historical identifiers "use slashes" (e.g. `docs/open-issues/heads-stand-on-heads-they-do-not-cite.md`) | slashed, unchecked spellings | no |

**The 2026-12-02 thaum case is the clearest misleading pass (incident).** Twelve tripwire horizons
counted occasions from the deletion of plan files, written as plain paths. The 0.11.0 migration
moved those files, so the awaited deletion had already happened "in the migration commit, and
`check` passed; the standing-state reviewer found it." The session then rewrote the twelve paths by
text substitution, again unchecked.

**Verified on the input revision.** A verbatim owner quotation is still not safe:

- `> keep \`design@agent-skills@record-gate\` as it was` fails ("names `agent-skills`, which is no
  anchor"), and `“we keep \`tripwire@check@foo\`”` fails as a retired register with the repair
  "reconsider what this citation explained ... remove a pointer". Following either repair alters a
  quotation.
- A `##slug` inside a blockquote stops the run in phase 3 as a misplaced definition
  (`issue@model@a-slug-in-a-quotation-is-reported-as-a-misplaced-definition` is still open).
- `design@check@quotation-read-by-no-id-lint` exempts quotations only from the three id lints.

**Repairs improved when evidence named the gap (incident, `6c0771f37` "Two findings name the
checked form the writer was missing").** Thaum retrospectives showed writers lacking
`path@elsewhere@<project>/<path>` and the placeholder form; the repairs were extended, each pinned
by a test whose mutation was confirmed caught. A counter-case:
`crates/check/docs/open-issues/a-bare-id-repair-retargets-a-span-that-names-a-removed-entry.md`
(Ventus, 2026-12-04): a session followed the single named repair and retargeted 15 sentences and a
quotation to the wrong entity; two review axes caught it. A repair can be confidently wrong when
one finding has two causes, against `design@check@finding-names-the-repair`.

**Well-founded acceptance of silence (incident, `8b9087e8c`).** The lint on `#slug` spans was
retired on the owner's choice with the consequence stated explicitly: "such a span is silent text,
checked by nothing", premised on the form predating any release. Good model for recording a
deliberate coverage loss.

**Implications for the redesign.**

- Every new requirement needs an accepted spelling for each legitimate need it will meet,
  including historical, quoted, planned and cross-branch references. Otherwise the predictable
  response is an unchecked spelling, and the relationship disappears from both checking and
  reverse lookup. `principle@conventions-for-modelled-knowledge` already says "Where a plausible
  alternative would silently lose a relationship, show the author how to express it"; the history
  shows the failure most often arises where *no* form exists rather than where one was unknown.
- A historical-reference form, or a sanctioned place (`material/`) whose quotations stay verbatim,
  would address several rows at once. The migration's slash convention is the current workaround.
- A lint over code literals can change product code. Its scope is a design question, not only a
  false-positive rate (`issue@model@string-literals-in-code-may-not-need-reading-at-all`).

## 3. Forced visits are not reconsideration

**What the old contract promised.** v0.12.0
`crates/agent-skills/docs/design/documents-point.md` `##a-reference-claims-a-revisit`: "An entry that
is deleted or renamed dangles every reference to it ... so the repair list a change produces is the
list of texts that depended on what changed. A reference is therefore a claim of dependence." Its
table explained per text kind why to cite, e.g. a guard, workaround, stub or test cites "the issue
it exists because of ... closing the entry dangles the comment, so the site is revisited and the
workaround removed". The goal behind it, v0.12.0 `docs/goals/model.md` `##records-reach-their-reader`:
"a session changing the item can list what to read again."

**Verified: deletion produces a complete inventory.** Deleting the body of
`design@check@safe-fix-definition` on the input revision produced 22 findings at every citing site,
including the Rust comment `crates/check/src/commands/mod.rs:467`, other components'
design files and open issues. Each repair reads "define it ... or repair the reference" — it does
not say what the reference was for.

**Verified lapse: the visit happened and the claim did not change.**

- At `a9dec4138` (2026-12-17) the body of `safe-fix-definition` was rewritten ("Names alone cannot
  distinguish supplied material from a local edit ..."), dropping the v0.12.0 clause "A fix that
  makes a choice, or touches git or a hand-written file, would rewrite what a writer meant".
- At `b587c252d` the foundations refactor had to touch
  `crates/check/docs/design/generated-files-and-fixes.md` line 146 (then 141) because
  `principle@safe-fix-definition` no longer resolved. The diff changes only the identifier:
  `-It writes into git, where \`principle@safe-fix-definition\` refuses a fix that touches git.` /
  `+It writes into git, where \`design@check@safe-fix-definition\` refuses a fix that touches git.`
- The checker passes. The claim is now unsupported by the body it cites (whether it is false
  depends on reading "changes another path" broadly; classification: drift, consequence uncertain).

**Changed meaning under a stable slug is silent.** This is already named in model-recovery.md
("Changing meaning under a stable slug can leave every reference valid"); the case above is a
concrete, recoverable instance in the checker's own record, and it shows that even a forced rename
pass does not catch it, because the editor's task was framed as respelling.

**The issue-closure technique lost its teaching.** At `0f0fe26db`
`crates/methodology/src/guidance/issues.txt` still said "Cite the issue in comments at dependent
tests, guards, workarounds and stubs." `a93779630` replaced it with "Cite records where following
the link would help a reader act." The current handbook (`.knowledge-architect/handbook/methods/record.md`,
"Explain what resolved it, preserve remaining leads and repair references before removal") has no
mention of workarounds, guards or stubs. The practice persists in this repository (58 `issue@`
references in `.rs` files at both v0.12.0 and HEAD), so the loss is in what adopters and new
contributors are told. Inference: without the purpose, the cheapest repair of a dangling issue
reference in a workaround comment is deleting the citation, which leaves the workaround.

**Implications.**

- A rename or deletion finding could say what to reconsider, as the retired-kind findings already
  do ("reconsider what this citation explained"). A repair phrased purely as respelling invites a
  respelling pass.
- `principle@purpose-of-structure-and-citations` broadened citations to navigation as well as
  dependence. That is reasonable, but the reverse list is then no longer a revisit list by
  construction. The `**Relies on:**` list is the remaining explicit dependence marker (section 6).
- Keep the workaround/issue loop as an explained technique in implementation or recording guidance.

## 4. Teaching moved onto diagnostics

**What was delivered before first use.** v0.12.0
`crates/agent-skills/docs/design/project-configuration.md` `##checker-model-in-primer`: the primer
states every reference kind, register and how the checker is run, because "Every session reads
references before it writes any, and a finding arrives only after something is written". Drift was
bounded by the test `the_primer_s_model_section_names_every_kind_and_reserved_word`, removed at
`a9dec4138`. The port inventory test (`crates/methodology/tests/port.rs` at `25ec38900^`) only checked
that each decision id appeared in the mapping texts — `checker-model-in-primer` appears in
`baseline/setup.txt:57` — so the reason for delivery before first use was not protected (already
in the plan README; confirmed).

**What is delivered now (verified).** `AGENTS.md` and the handbook never state the reference grammar.
`record.md` shows `assumption@<id>` and `design@<component>@<id>` as list examples; `investigate.md`
says to use `cargo klarch show --help`, whose help says only `<kind>@<anchor>@<id>`. Searches of
`.knowledge-architect/handbook`, `crates/methodology/src` and `.knowledge-architect/*.md` find no
`path@elsewhere`, `planned@`, `register@` and no `**Applies to:**`.

**The diagnostics are good teachers (verified examples on the input revision).**

- Unbackticked reference: "write it in backticks, as `design@check@finding-names-the-repair`, so the
  check reads it".
- Plain word naming an id: "write `design@check@safe-fix-definition`; where the word is meant as an
  ordinary term, rename what it names".
- Markdown link in a design file: "a relative link is an index row and lives in a README.md or an
  index.md; in prose, point with a backticked `path@<anchor>@<path>` reference".
- `**Applies To:**`: "reads as the label `**Applies to:**` and is none, so no check reads its list".
- Retired `**Constrains:**`: "replace the label with `**Applies to:**` ... keeping its items".
- Retired kinds `rejected@`, `tripwire@`: "reconsider what this citation explained. Cite the
  surviving argument or remove a pointer that no longer helps"; `skill@`, `primer@`,
  `instructions@`: "route to the relevant activity or cite a project record that makes the
  argument"; `spec@`: names `plan@plans@<id>` / `item@<plan>@<slug>`.
- Setext heading: names the `#` form and the blank-line escape.

Repair texts rarely cite the explanation that governs them, then or now (7 strings naming a
teaching source at v0.12.0, 8 at HEAD).

**Implications.** The checker is now the main teacher of the notation, but it teaches after the
fact and only what the writer happened to attempt. Inference: the forms a writer never attempts
(e.g. `path@elsewhere@` for another project's file, `planned@` for a file still to be created) are
exactly where section 2's escapes occur. Stage IV ("reading conventions") should restore a short
delivered model, and a test tying it to the checker's vocabulary is cheap and has precedent.

## 5. Reverse lookup and content not reached

**Method text to rationale (measured).**

| Revision | Checked links between record and method text |
| --- | --- |
| v0.12.0 | about 1,320 `skill@…@…` (1,301 outside plans; 138 from agent-skills design files), 633 `primer@…`, 103 `agent@…`; skills carried `{{slug:…}}` sections such as `## Decision authority {{slug:decision-authority}}` in `crates/agent-skills/content/skills/design/SKILL.md` |
| `0f0fe26db` | executable guidance in `crates/methodology/src/guidance/*.txt`; `.txt` is outside the walk (`issue@model@references-are-read-in-markdown-and-rust-only`); only two placeholder-form references in `issues.txt` |
| HEAD | two `%%` comments citing design in `crates/methodology/src/handbook/bundle/introduction.md` (added `c4a8bd70a`), one `path@methodology@src/handbook/bundle/methodology.toml` reference; 44 `design@methodology` subjects, 69 citations to them overall |

`crates/methodology/docs/design/instruction-delivery.md` now recommends the `%%` comments ("someone
reconsidering the design can find affected passages through incoming references"). The direction
is recorded; coverage is two passages.

**Test doc comments are unchecked (verified).** `knowledge-architect.toml` excludes
`crates/testing/tests` and says "the row also leaves their comments unchecked". On the input
revision:

- 66 live entries are cited at 95 sites in `crates/testing/tests/*.rs` (77 lines are comments,
  the rest fixture literals). `show design@check@finding-names-the-repair` lists none of them.
- Ten doc-comment sites cite ids renamed in the foundations refactor, e.g.
  `crates/testing/tests/check_outcome/generated.rs:271` and `:534` (`principle@finding-names-the-repair`),
  `crates/testing/tests/extension_api.rs:487` (`principle@safe-fix-definition`),
  `crates/testing/tests/binary.rs:536,1405,1428`, `history.rs:540`, `transcript/output.rs:331`
  (`principle@exit-code-ladder`), `binary.rs:2403`, `worktree.rs:53`
  (`principle@a-refusal-by-arguments-writes-nothing`).
- These comments state which design claim each integration test pins. A maintainer changing that
  design cannot find the tests through `show`, and the comment's pointer has already gone stale.

**Former checked instruction pointers became plain phrases (verified).** Counts outside plan
material: "recording guidance" 37, "design guidance" 35, "planning guidance" 15, `primer “` 18,
`skill “` 33. Example of a stale premise: the issue
`crates/check/docs/open-issues/a-bare-id-repair-retargets-a-span-that-names-a-removed-entry.md` says
"Recording guidance lets a record of a deliberation ... name by its bare slug ... an entry that the
work it records removes". No current handbook or bundle text contains that admission (searched for
"bare slug", "bare name", "deliberation"), and the issue carries no "former installed suite"
disclaimer. `crates/check/docs/design/entities-and-headings.md` similarly rests a rule on "goals
guidance", now the foundations reference.

**Other content not reached, from records.** String literals in the checker's own 273 source files
are data (`design@check@checker-source-literals-are-data`); `.js` workflows at v0.12.0 held a `path`
reference no check read (two review axes found it, per
`crates/model/docs/open-issues/references-are-read-in-markdown-and-rust-only.md`); manifest comments
are unchecked (stated at the top of `knowledge-architect.toml`); `material/` is outside content
checks by design (`design@model@a-harvested-slice-is-frozen`), which is the right home for verbatim
history.

**Relative paths: a historical incident behind the anchored grammar.** `ac96ac649^:tools/knowledge/docs/open-issues.md`
recorded that bare paths such as `docs/tripwires.md` written inside a component silently named the
project root's file, because every component carries the same document names: "twelve candidates
and nine outstanding instances" in `crates/thaum-engine/` alone, one pointing into a different
component. `ac96ac649` closed it by making every path name its anchor. recording.md proposes simple
relative Markdown links under the same owner; those resolve against the linking file, so this exact
collision does not recur, but the incident is the recorded evidence for recording.md's concern that
an extract (a doc comment, `show`, `partition --bodies`) hides the base directory.

**Implications.**

- Any syntax change should preserve or extend reverse lookup before it widens accepted forms
  (model-recovery.md already warns about links leaving the incoming table).
- Consider checking comments (not literals) in excluded test files, or an explicit inventory of
  their citations: tests are where "what pins this design" lives.
- Plain phrases naming retired guidance are a second, quieter population of stale premises; a
  targeted sweep by the phrases above is cheap.

## 6. Required structure, consumers and the reliance history

**`Uncited` (incident; strongest evidence that a check can suppress recording).** v0.12.0
`crates/model/docs/design/registers.md` `##relies-on-list` required each `**Relies on:**` item to be
cited in the body too: "a list with no citation in the body would state a reliance nobody argued."
The conformance pass `852c00d88` marked only reliances already cited; v0.12.0
`docs/open-issues/heads-stand-on-heads-they-do-not-cite.md`: "Its agents found thirteen reliances
they were certain of that no body cites" because "a list item the body does not cite is a finding
and writing the citation adds argument". `a93779630` relaxed it ("allow a direct premise in the
reliance list alone"); current `##relies-on-list`: "Requiring a second mention encouraged repetition
without establishing that the author had explained the dependency." The 13 reliances remain
unrecorded; the issue is annotated to reassess them.

**Required with no consumer (verified).** `**Applies to:**` is required on every principle and
assumption (`NoAppliesTo`, `EmptyAppliesTo`, `SecondAppliesTo`, `WildcardWithOthers` in
`crates/check/src/check/lists/finding.rs`). In `docs/principles.md` 25 of 27 principles list `*`;
assumptions are discriminating (7 of 8 scoped). Outside `check` no code calls `applicability()`,
and `reliance` is used only by tests in `crates/model/src/model/project.rs`. At v0.12.0 the record
search read principle `**Constrains:**` lists for selection (`crates/query/src/graph.rs`), and the
reversal check read Relies on first. Both consumers are retired (`worklist` retired per CHANGELOG).
`crates/model/docs/design/registers.md` still records the rival "each caller reading the parsed
items itself ... a misspelled Component name silently left the principle out of an otherwise
successful worklist" — the reason one typed reading exists.

**Implications.** `principle@purpose-of-structure-and-citations` asks "Before requiring a field ...
show what a contributor or tool can do with it". By that test, the applicability list for principles
earns little today; for assumptions it carries information but no tool uses it. Either restore a
consumer (delivery or selection) or reconsider the requirement. Reliance is the opposite case:
explicitly optional, with a well-evidenced reason not to over-constrain it.

## 7. Retired diagnostics: what each protected and where that protection lives now

Finding enum variants, v0.12.0 against HEAD (`crates/check/src/check/*/finding.rs`,
`crates/model/src/*/finding.rs`):

| Retired at HEAD | Protected | Where the concern lives now | Evidence for retirement |
| --- | --- | --- | --- |
| agents: `PrimerNotImported`, `ShippedDiffers`, `ShippedNotListed`, `Unshipped`, `Shipped*Unstaged` | every session received the primer; installed skills matched the shipped text | managed AGENTS.md introduction (`Introduction`), generated handbook edition compared byte for byte (`crates/check/src/check/handbook.rs`, `Handbook`/`Retired` in generated) | installation retired (`a9dec4138`) |
| lists: `NoConstrains`, `SecondConstrains`, `EmptyConstrains` | principle scope for selection | `Applies to` family; `RetiredLabel` reports the old label | scope broadened; consumer gone (section 6) |
| lists: `NeitherHeadNorPrinciple` | reliance targets | `WrongKind` (assumptions admitted) | assumption register added |
| lists: `Uncited` | reliance argued in prose | removed | 13 omitted reliances (section 6) |
| registers: `DeliberationInReadme` | deliberation kept out of the document search read | nothing mechanical | "Deliberation and copied outcomes made about 80% of the goals-at-the-root README's bytes. A slice audit took 44 search agents where the spec alone needed about 15, and seven of its first 27 reports said the reader could not finish the document" (`workflow-experience.md`, `deliberation-in-the-searched-document`) — the premise (mechanical search of plans) has itself retired |
| entity: `UnsluggedItem`, `MisplacedItemLevel` | every plan item citable (`thread@`, `argument@`) | optional `item@<plan>@<slug>` headings (`design@model@plan-items-by-section`) | v0.12.0 tree: 246 `thread@`, 142 `argument@`, 2 `criterion@`, 6 `acceptance@` citations, all inside plans |
| tree: `NoSpecInGroup`, `NotHarvestedSlice`, `StrayInPlans`, … (11 variants) | the 18-section plan README and 5-section slice README (`v0.12.0:crates/check/docs/design/plan-documents.md` `##plan-document-sections-by-kind`) | one plan kind, free headings | "about 49 completeness checks and 3 measuring the built result in use" in 61 criteria; "The structured-plans README reached 1,624 lines" (`workflow-experience.md`) |
| manifest: `EmptySearchWholeFor`, `SearchWholeForUnknown` | project-specific whole-register coverage | the project's investigation method (CHANGELOG migration note) | model-recovery.md covers it |
| registers: required Summary/Details/What/Why/What would close it | each issue stated consequence and retirement condition | required introduction (`MissingIntroduction`), optional sections, `SupplementNotLast` | foundations register-transition slice |

**Counterevidence to the "plan items were unused" claim.** `design@model@plan-items-by-section` now
says the fixed vocabulary "no reader used to drive the work". Citations show threads and arguments
were used heavily *within* deliberations (the harvest traced argument → thread → head, e.g.
`argument@rejected-register@a25` carrying the owner's grep concern); criteria and acceptance were
barely cited. The claim fits criteria/acceptance and the section list; it overstates for threads
and arguments, which preserved owner intent with ids. Commit messages could never cite items
(refused by `##plan-item-scope`), so the zero count in messages is by rule, not disuse.

**The separate `rejected` register's protective reason (owner concern, a mechanism, not an
incident).** `51fd57b75` (spec of the rejected register), owner round 2: "an agent reading a decision
file partially (in particular with grep) might read the description of a rejected design and take it
for what is actually implemented. Separating the provenance at filesystem level was the best way I
found". No recorded incident of that misreading was found. The current
`design@check@rejected-register` keeps the reason and moves it to authoring: "Keep the distinction
explicit in the subject itself as entries migrate." `DeliberationInReadme` served a related
partial-reader concern for plans. Inference: both are now discipline-only; any outline/heading
convention adopted for design subjects (recording.md "Reading at several scales") is the natural
place to make an alternative recognisable to a grep or partition reader.

**Orphan-rejected check during migration.** `design@check@orphan-rejected-entry` retains the old
reachability check under the flag and warns "Creating a decision solely to satisfy this check would
defeat the purpose of migration." The v0.12.0 rejected entry `entry-reachable-by-citing-a-goal`
named the same risk ("the candidate if heads of absence prove to be written only to satisfy the
check"). No instance was found.

## 8. Migration behaviour: what worked

- **Retired kinds are recognised, not dropped (verified).** Register-transition plan step 5
  (`0f0fe26db:docs/plans/milestones/project-foundations/register-transition/README.md`): "Today an
  unknown kind yields no candidate, so removing a register would silently drop the reference from
  every check." Implemented; repairs are purpose-oriented (section 4).
- **Inventory without a ledger.** `klarch migration` groups remaining uses by subject and site and
  refuses when the flag is off ("legacy-records is off in the selected tree. Use check to verify the
  strict format"). Its module doc: "A site is a lead for a reader. Only a check with the flag removed
  establishes that the project can leave the window." Good separation of leads from verdicts.
- **Rejected/tripwire content survived (census, verified with a proxy).** For each entry of the
  deleted registers I extracted numbers and commit hashes and searched all tracked `.md`/`.rs`
  outside plan material and fixtures: technical components at `47230a406^` 42/42 evidence-bearing
  entries (of 101); methodology at `1c50685b4^` 44/44 (of 101); agent-skills at `25ec38900^` 50/50 (of
  115). Spot reads confirmed the check component's arguments moved into design prose
  (`--only` → `run-model.md:58`; 287 edges → `entities-and-headings.md:64`; autocrlf →
  `generated-files-and-fixes.md:12`). Tripwires were also carried: `candidate-rule-silence` into
  `design@model@at-span-candidate-rule`, `walked-count-differs-between-machines` into
  `design@model@git-supplies-the-walk`, and the latter became the issue example in `record.md`.
  Limit: entries without figures are not covered; figures may now sit in `workflow-experience.md`
  detached from the choice they informed.
- **Every commit judged by the tip checker** (`design@check@every-commit-judged-by-the-tip-checker`)
  forced active plans to move in the same commit as the reader change (`a93779630`), so history
  stays checkable. Cost (incidents): rebases failing 8 of 10 commits and `filter-branch` repairs
  (deliberation-form issue above); scripted message repairs (`no-command-applies-the-repair-a-message-finding-names.md`:
  111, 35, 4 findings on one message).

## 9. Silent classes and the meaning of a pass

**Kind typos (verified).** On the input revision `desgin@check@fix-scope`, `des@check@fix-scope`,
`assume@linear-development-history` and `iss@check@foo` produced no finding, and the summary's
reference count rose only for the two well-formed spans added alongside (4816 → 4818). Incident:
`d21eac140` "A defect: a span whose head shortens a kind's name passes the check silent" — 30 spans
`arg@<plan>@arg-<n>` passed; the decision-record reviewer found them. The defect
`crates/model/docs/open-issues/a-span-whose-head-shortens-a-kind-passes-the-check-silent.md` is open.
`design@model@at-span-candidate-rule` justifies the silence (email addresses) and keeps the old
tripwire's obligation: "The review of the migration that follows a grammar change looks for such
spans." Implication: the planned design-area references and group identities are a grammar change;
their migration review owes that search, and a near-miss check against the declared kinds (edit
distance or prefix) is a candidate that the email argument does not defeat.

**What a pass means now.** `b587c252d` replaced "a tree that passes the checker conforms to every
rule `check` compiles in" (`##the-regime-has-no-opt-out`, previous wording) with
`design@check@meaning-of-a-pass`: "A pass concerns the inspected tree, the declared walk and the
enabled rules ... During migration, accepted historical instruction pointers remain unresolved ...
A well-formed link alone answers none of those questions." This is an honest statement and should
be kept in view: the summary line `references: 901 entities defined, 4816 reference(s), 72 link(s)
… PASSED` says nothing about silent spans, excluded comments or stale paraphrases (sections 3, 5).
Same shape as `b9f9d8e46`'s "477/477 fragments verified".

**Phase gating protects against noise and also hides.** Verified: removing one slug stops the run at
phase 3 with one finding and "phase 4 was not judged"; dependents appear only after the definition
is fixed or deleted. Reasonable by design (`design@check@…` run model), but a writer seeing one
finding may underestimate the blast radius until the next run.

**A small misleading signal outside the checker (verified).** `klarch issues` "last change" uses the
committer date (`crates/git/src/history.rs` `last_changed`, `%cs`). After the branch's rebase all
221 issues show 2026-12-20 (e.g. a file authored 2026-12-19). Investigators reading recency should
know this.

## 10. Cross-cutting benefits a redesign could lose

1. **History stays citable by subject.** `[commits] refuse-branch-shas = true` and
   `design@check@branch-shas-are-refused` exist because GitHub's rebase merge rewrites SHAs. The plan
   documents cite commits by subject ("Separate what a repair resolves from what it teaches"), which
   works only because of this rule. (Component tags in subjects, which made this investigation
   tractable, are a convention not enforced by `commits`; I found no enforcing code.)
2. **Every declared row is verified** (`b1c7fb616`), so exemptions and walk rules cannot outlive
   their targets.
3. **Deletion produces a complete dependents list across docs and Rust comments** (verified, 22
   sites for one subject). This is the strongest mechanical support for "a route back from change";
   any form excluded from it (links, plain phrases, test comments) loses that support.
4. **Label near-misses are refused** (`NearLabel`, setext headings, other link shapes): the checker
   reports forms a reader would take as meaningful but the model would not read
   (`design@check@labelled-lists-checked`: "a list or a label no check reads is a finding"). This is
   the mechanical half of `principle@conventions-for-modelled-knowledge` and should extend to any new
   convention (e.g. group headings, design-area links).
5. **Structure feeds readers.** Required issue introduction and `## Supplement` last make
   `show --without-supplement` and listings safe; generated indexes are compared so navigation
   cannot drift (`design@check@generated-files-are-pure`).
6. **The goals home cites only goals and root homes** (`design@check@goals-home-cites-only-goals-and-root-homes`),
   the one checked direction rule, keeps goals from being tied to replaceable design.
7. **Retired spellings stay recognisable** with purpose-oriented repairs, so a vocabulary change
   prompts reconsideration rather than silent loss.

## 11. Implications for how much structure to enforce

Owner position, `0f0fe26db:docs/plans/milestones/project-foundations/transcripts/1.txt` (L27091):
distinguish "how the documentation model is shaped (good procedure that allows us to extract more
precise knowledge mechanically)" from "what the methodology asks of agents, which is kind of bad
procedure when it gets too 'mechanical'". Proposed test there: "What useful operation becomes
mechanically possible because this information is recorded?" Current homes:
`principle@structure-for-judgement`, `principle@purpose-of-structure-and-citations`,
`principle@conventions-for-modelled-knowledge`, `principle@tools-and-judgement`.

The history adds four refinements:

1. **Enforce identity and resolution; be sparing with content shape.** Every retired content-shape
   rule (18 plan sections, Summary/Details, Uncited) had evidence of filler, disputes or suppressed
   recording. Identity rules (anchored references, slugs, retired-kind recognition) kept paying.
2. **Never enforce without an accepted form for each legitimate need.** Section 2's table is the
   cost of violating this; the escapes are worse than no rule because they also hide the relation
   from reverse lookup.
3. **A requirement needs a live consumer.** `Applies to` on principles is the current counterexample;
   either restore delivery/selection or relax it.
4. **Repairs should carry purpose where the structure encodes a dependency.** Respelling repairs
   produce respelling passes (section 3).

Recommended checks for the planned changes (inference): near-miss kinds for any new reference kind;
reverse lookup covering every accepted citation form (links included); an inventory of excluded
comment citations; a delivered short notation model with a test against the checker's vocabulary;
a historical/quoted reference form or an explicit rule to keep verbatim history in `material/`.

## 12. Uncertainties and coverage gaps

- I did not read every retrospective file or intake analysis (16 deletion commits of analyses, e.g.
  `1c59b37d8`, `a973e5cb5`, `dd13763ab`); only the Ventus slice-2 analysis and issue summaries.
- Thaum's own repository was not available; thaum incidents are as recorded here.
- The rejected-content census is a proxy (numbers and hashes only); argument-only entries were not
  checked, and survival does not mean the figure still sits beside its decision.
- Counts of `skill@`/`primer@` references include plan documents; the 1,301 figure excludes plans
  but not harvested material inside milestones at v0.12.0.
- "No consumer of applicability/reliance" is from a grep over `crates/*/src` for the model API;
  an extension or handbook procedure using the lists by reading text was not ruled out.
- The safe-fix paraphrase is drift; whether the claim is now false depends on interpretation.
- No incident was found of a grep reader mistaking a rejected design for the built one; the
  separation rests on the owner's stated concern.
- The checker's `commits` subject-tag convention was not traced to its origin.
- Experiments ran only on this repository's tree, not on an adopter's.

## Appendix: reproduction

```
cargo build --release -p knowledge-architect     # CARGO_TARGET_DIR as assigned
target/release/klarch check                       # PASSED on 9fc1055f8
target/release/klarch show design@check@safe-fix-definition
git show b587c252d -- crates/check/docs/design/generated-files-and-fixes.md | grep 'touches git'
git log -S'Names alone cannot distinguish supplied' --format='%h %s'
git grep -n -E 'principle@(exit-code-ladder|finding-names-the-repair|safe-fix-definition)' -- 'crates/testing/tests/*.rs'
git show v0.12.0:crates/agent-skills/docs/design/project-configuration.md   # ##checker-model-in-primer
git show v0.12.0:docs/open-issues/heads-stand-on-heads-they-do-not-cite.md
git show -s de820a4f8 b1c7fb616 f2cb8e67b b9f9d8e46 d21eac140 6c0771f37 8b9087e8c
git show ac96ac649^:tools/knowledge/docs/open-issues.md | sed -n 160,210p
```

Experiments (reverted): inserting `desgin@…`, `des@…`, `assume@…`, `iss@…` into
`crates/check/docs/design/registers.md`; deleting `##safe-fix-definition` from
`crates/check/docs/design/run-model.md`; quoting owner text with stale references in
`docs/plans/engineering-knowledge/recording.md`; `**Applies To:**` and `**Constrains:**` in
`docs/principles.md`.
