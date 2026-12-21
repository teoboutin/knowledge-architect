# Review of the grounding migration

**Verdict:** most new citations reach the right evidence with its conditions attached. The migration did break two things. Two crates.io findings no longer say where they came from, and five "per the same file" claims now point to a subject that lacks the evidence. `klarch check` passes with all of these present.

## Defects introduced by this change

### 1. Two crates.io subjects lost their source
**Location:** `docs/grounding/crates-io-publishing.md:46-63`

- `crate-removal` opens "The same repository and commit." `name-policy` says "of the same repository, at the same commit".
- The repository, commit 07a026ab6cb3 and date (2026-11-12) appear only inside `publish-limits`. In the old single file, the reader had already passed them.
- `klarch show` on either subject delivers the area opening and the subject, and neither names a revision. The opening still says the numbers are "those of the source at the revision named".

**Consequence:** someone checking whether a placeholder can still be deleted sees "less than 1000 times for each month" without knowing which revision that describes. `name-policy` is cited by a design subject, so readers will arrive there directly.

**Suggested repair:** move the repository, commit and date into the area opening.

### 2. "Per the same file" now points to the wrong subject in five places
Narrowing the preceding citation from a file to a subject changed what "the same file" means.

| Location | Claim | Nearest preceding citation | Where the evidence is |
| --- | --- | --- | --- |
| `.knowledge-architect/release.md:181` | crates.io allows deleting a crate with one owner, few downloads and no dependents | `publish-limits` | `crate-removal` |
| `docs/design/versions-and-releases.md:605` | Same deletion rule | `name-policy` | `crate-removal` |
| `docs/design/versions-and-releases.md:610` | Deletion within 72 hours or while barely used | `name-policy` | `crate-removal` |
| `docs/design/reaching-main.md:184` | A failed scheduled run notifies the last editor of the cron line | `cache-reuse` | `workflow-triggers` |
| `docs/design/reaching-main.md:232` | `workflow_dispatch` runs satisfy no required check | `workflow-triggers` | `required-checks` |

**Consequence:**
- A reader who follows the citation finds no support and could conclude that the claim is unfounded.
- `crate-removal` shows "referenced by nothing", although three passages depend on it, one of them an owner procedure. Someone changing the finding would not be led to them.

The same phrase still works at `reaching-main.md:35` and `:181`, and at `versions-and-releases.md:615`. I searched for phrases such as "same file", "that file" and "that page", so other wording could hide more cases.

**Suggested repair:** cite the actual subject at each of the five places.

### 3. The GitHub survey lost its instruction to re-read the source
**Location:** `docs/grounding/github-actions.md:3-6`

- The migration removed "Each is read again at the source it names before a decision relies on it."
- The commit and date remain, but the condition on using them is gone. It covered workflow triggers, required checks, shells and caches.
- `docs/plans/engineering-knowledge/investigation.md` says an ordered comparison "checked the preservation of the prose", without mentioning this deletion. My comparison found it was the only substantive statement removed from the 19 documents.

**Suggested repair:** restore the sentence, or record why it was dropped.

## Risks and weaker context

### 4. The Windows heading suggests tests that the survey does not report
**Location:** `docs/grounding/temporary-directory-crates.md:9-11`

- The survey describes findings "read in the sources of crates" and adds "None was run on Windows." It reports no run on any system.
- The new applicability heading, "Windows cleanup was not tested", invites the inference that cleanup was tested elsewhere.
- `design@knowledge@grounding-subjects` reinforces this with "the missing Windows trial limits the comparison".
- The planned delivery of applicability headings alone would show only the misleading part.

The original sentence was already ambiguous, and I can't rule out unrecorded runs. If there were none, "Read from source; no cleanup was run" would be a better heading.

### 5. The goal survey refers to a standard the reader cannot identify
**Location:** `docs/grounding/goal-standard.md` in methodology, lines 3-5

- The new note rightly warns that rule numbers describe "the standard at the time of this survey", but gives no date or revision.
- The survey relies on rules 1, 2, 3, 6, 7 and 8. I found no numbered rules in the current handbook or methodology design.
- A reader of `goal-evaluation` therefore cannot look up "its rule 7".

The missing rules predate this change, but the note is new. History dates the survey to 2026-11-03 (`ec382ba18`), with later edits. Naming the matching revision would fix it.

### 6. Some subject boundaries and titles hide relevant evidence
These are discoverability issues. The citations themselves are not wrong.

- **Manifest path:** `manifest-selection` asks which package the path selects. The workspace-member and virtual-root results are in `metadata-output`.
- **Package locations:** `metadata-output` promises "packages and paths". The measured registry and path-dependency locations are in `metadata-resolution`, titled as being about fetch failures.
- **Crate boundaries:** `workspace-examples` is titled "in one project". It holds general Cargo rules, including dependency cycles, plus evidence from gitoxide and thaum.
- **Missed consultations:** `methodological-knowledge.md:436` cites the whole workflow area, about 22 KB. The evidence is in `nested-activities` and `shared-wording`, and `nested-activities` has no direct citation.
- **Shell behaviour:** `.github/workflows/ci.yml:55` still uses a bare file path for the `step-shell` evidence, so that use is not tracked. The bare path predates this change.

## The handbook example

I followed it in a new scratch project, and it works:
- The map bullet, subject file and lookup passed as written. The lookup delivered the "Only the live export was tested" limit.
- Splitting the area into a directory kept the subject's citation. A broken reference under `material/` was ignored, as documented.

Three gaps remain for a real reader:
- **Provenance:** the example omits the logger model, firmware, date and capture. The handbook's own table asks for source, circumstances and reproduction. An author copying the example could repeat finding 1. One sentence of provenance in the area opening would teach the right habit.
- **Misplaced context:** text placed after a navigation bullet passes `check` but is not delivered with the subject. The handbook warns about this and an earlier review reported it, so it is a known limit.
- **One-word identifiers:** `subject:samples` fails with "end this heading with a subject identifier", though it has one. The message should mention the two-word rule.

The `AGENTS.md` table of citation forms still lists only goals and design. Adding `grounding@<component>@<id>` would help someone who meets one in a code comment.

## Coverage and limits

- **Compared:** the prose of all 19 grounding documents before and after, ignoring heading levels, and the citation changes in the diff. I read the surrounding use most closely for crates.io, GitHub, Cargo, workflow and goal evidence.
- **Confirmed:** 40 subjects across 19 documents, as the plan states.
- **No problem found:** the Git, history, CommonMark, XDG and Codex subjects keep their version or installation conditions.
- **Not checked:** external sources, repeated measurements, MCP output, or the test suite and gates. I read the owner conversation only for the start of the thread, and sampled earlier worker reports.
- **Future work:** semantic reliance and the design-register switch are not counted as defects. Automated reliance would not have caught findings 1 or 2, because both depend on prose.

I left no tracked changes in the checkout, removed my scratch files, and have nothing still running.
