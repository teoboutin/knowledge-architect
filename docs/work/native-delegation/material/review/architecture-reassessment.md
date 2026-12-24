# Architecture reassessment of native-delegation at 67b4f27e0

Code is unchanged since d2f24a6da; only the plan and its material changed. I built a throwaway generator in the slot (proto.py here, plus one
later change to the link base) and ran it. [X] = run. [C] = read. [I] = inferred.
Context: the owner's messages were copied in. No conversation from the implementer. My own earlier review is in context, so this is
a reassessment and not a fresh reading.

## Earlier findings

| Finding | State | Why |
| --- | --- | --- |
| A1 ownership against setup-ownership | Resolved, one leftover (N2) | Own directory. The live design and its tests can stand. |
| A2 project prefix claims hand-written agents | Resolved | [X] A hand-written agent beside the directory survived; a stale file inside was retired. |
| A3 slimming breaks managed workers | Resolved | Pages stay whole until step 5, after the trial. |
| A4 goals removed before the trial | Resolved | Step 7. The six citations are named. |
| A5 one text, working links | Partly | Per-destination rendering is right. Which base to use is not settled, and it matters (N1). |
| A6 AGENTS.md delivery | Resolved as far as we control it | Conditions stated, fallback in the opening, size check to consider. The owner ruled on the environment (Q1463). |
| A7 records | Mostly resolved | Grounding, declarations, reports and release lists named. Not named: `partition_without_workers` shares ground.rs with the worker tests; release.md:50; the crate rows in testing/tests/binary.rs. |
| B1 harness selection | Resolved | [X] below |
| B2 ignored output | Open, now listed | [X] .codex/ ignored: 11 findings that `generate` cannot clear. |
| B3 repeated ownership test | Resolved | Step 2 opens with it. |
| B4 ids | Resolved | Ids stay. Needs a catalogue field (N3). |
| B5 start the trial in the worktree | Resolved | But see N4. |
| C1 transcript export | Resolved | Filter on `show`. After the journal goes, live.rs and `redact_excerpt` have no caller. The plan does not say so. |
| C2 empty MCP server | Resolved | `cli::Embedding.prefix`, public and in the scaffold, still needs a decision before a release. |

## What the prototype showed [X]

About 40 lines: two directories added to `classify`, a harness list passed to `assemble`, one rendering per harness.
- 22 files generated, `check` passed, the walk skipped them. TOML parsed, 3.3 to 12.5 KB each.
- Selecting `claude` alone: `check` reported the Codex files as no longer belonging, `generate` retired all 11.
- `commits` passed over a commit that contains the definitions.
- `setup --migrate` with the v0.12.0 spec-first agent present: previews normally. No path collision remains.
- First run failed because apply.rs creates parents only under the handbook. Step 2 already covers that place.

## New or remaining problems

### N1. The two obvious link bases each fail, one of them silently
- Root-relative links, as AGENTS.md uses: `generate` refuses. "architecture.md:25 has an unresolved link to
  .knowledge-architect/handbook/references/architecture.md". `navigation` resolves against the file's own directory.
- File-relative links, `../../../.knowledge-architect/...`: everything passes. But the agent has the text in context and is never told which file it came
  from. From the checkout root that path leaves the checkout [I]. The sentence that used to say where links start is in the block being slimmed.
Seven of the eleven roles have such links. Use root-relative links and make `navigation` resolve these two directories from the project root.
An implementer following "render for each destination" would naturally pick the version that passes and is wrong.

### N2. An old agent with the same name can stand beside the new one
`knowledge-architect-spec-first-reviewer` and `knowledge-architect-transcript-reviewer` exist in v0.12.0 under those names. Claude identifies by
name and the study says one of two loads, without saying which across nested directories. A project that adopts the handbook without `--migrate`, or
whose old files migration refuses (0.11.0 and earlier are not in its digests), keeps both.
[X] `check` said nothing about the duplicate. It failed only on an unrelated old section marker in the file.
Consequence: a main session may dispatch the old text, with its tool limits, under the new name. Report a duplicate name in `check`. Find out in the trial which loads.

### N3. Names that differ from ids need a field and two checks
[C] `Document` accepts only id, description and source, and refuses unknown fields. "A name the project chooses" also needs refusal of a name used twice in the edition,
and of one that a hand-written agent already has: thaum could give a project role the name `thaum-rules-reviewer` that its own file holds.
Write TOML with a serializer. A role containing three single quotes would break a hand-made literal.

### N4. Steps 2 and 3 as separate contributions contradict the trial
"Each step can be a contribution of its own", but "main has no definitions yet". If step 2 merges, every session here sees untried agents, and Codex forks by
default until step 3 teaches otherwise. If step 3 merges, the methods teach an untried route beside the managed one. Keep 2 to 4 on one branch, or at least
make no release between 2 and 5.

### N5. The opening does not fit every definition
"You are a reviewer working for a main session" is proposed for every definition. The investigator is not a reviewer, and the stop rule applies to
reviews only. Use two openings. Also, "slimming leaves the shared guidance alone" conflicts with the Links bullet: findings.md:10 says "catalogues below". A wording that
is true in both places, such as "Use the project context and catalogues", avoids two versions while pages stay whole.

## Does a step break a review route or `check`?

| Step | Review route | `check` |
| --- | --- | --- |
| 1 | Managed and direct both work | Passes if the new principle is regenerated into its reading copy |
| 2 | Same | [X] Passes |
| 3 | Same, with two routes taught | Passes |
| 4 | Same | No change |
| 5 | Native, proven by the trial. Managed workers now lack context, by design | Passes |
| 6 | Native | Passes if targets move before citations |
| 7 | Native | Each removal must edit its citations in the same commit; 43 in total. The order given matches the calls and manifests [C] |

If the trial fails on one harness only, the plan returns to design with everything still standing. That is sound.

## Limits
No agent or model was launched, so N2's loading order and how an agent resolves links are untested. I did not compile the removals of step 7, and
did not run the test suite on the prototype; `assemble` changes signature, so its tests need edits.
The slot was reset to 67b4f27e0. The trial commit was on the detached head and is unreferenced.
