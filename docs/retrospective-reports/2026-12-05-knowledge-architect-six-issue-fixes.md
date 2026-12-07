# 2026-12-05-knowledge-architect-six-issue-fixes

- **Received file**: 2026-12-05-knowledge-architect-six-issue-fixes.md, the project file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from source. The session started at main commit 2c3e6b7a (`v0.11.0-190-g2c3e6b7a`) on branch `main`, with a clean tree, and worked on the branch `fix-finding-texts-and-publish-test`.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@knowledge-architect@changelog-entries` (seed): conflicts, check-reversal.
  - `design@knowledge-architect@versioning-policy` (seed): constrains, respect.
  - `design@knowledge-architect@entry-owning-component` (seed): constrains, respect.
  - `design@knowledge-architect@changelog-reviewed-at-the-release`: constrains, respect.
  - `design@knowledge-architect@changelog-per-published-crate`: constrains, respect.

## changed-finding-text-changelog-entry: whether a changed finding or refusal text owes a changelog entry

Members: 2026-12-05-knowledge-architect-six-issue-fixes P1.

- **a. What it says.** The record search's searcher read
  `design@knowledge-architect@changelog-entries` as owing no entry for a reworded finding or
  refusal; the session followed a release commit, 96912ae9, "[cli] The changelog of 0.11.0 names the
  changed repairs of the refusals over a generated file", which gave a changed refusal text a
  Migration, patch entry, and wrote such entries in `check` and `cli`. Two readers of one head gave
  opposite answers. Proposal, through the design skill: a clause in the Migration bullet, "A changed
  text of a finding or a refusal whose verdict does not change is an entry, a patch, since a
  consumer whose tests pin the text must change them" (adds 1). Rival named: such a change owes no
  entry.
- **b. Whether it still applies.** No: the question is settled on main by a head that landed after
  the file's start, `v0.11.0-190`.
  `design@knowledge-architect@printed-output-internal-unless-named`, written by 8204d2c5
  (`v0.11.0-333`), "Step 2 of slice 2 of the consumer interface: the root head listing the consumer
  interface, the head of the printed forms it names, and the part of agent-skills in it": "What a
  command prints is internal, so its wording changes with no changelog entry and no bump, except the
  forms this head names". Of `check`, it names "each finding line by its shape, its location, its
  message and its repair as lines; of a finding's words, each fragment that the failure tables of
  `agent@knowledge-architect-routing-reviewer` and
  `agent@knowledge-architect-standing-state-reviewer` quote ... while the other words of a finding
  stay internal", and "the refusal of `check --fix` naming its two repairs". So a changed text owes
  an entry exactly where it changes a named form: of the refusals the 0.11.0 precedent names, those
  of `index`, `index --staged` and `check --fix` over a generated file, the refusal of `check --fix`
  naming its two repairs is a named form and the refusal of `index` is internal; a reworded finding
  outside the named fragments owes none. The Migration
  bullet of `design@knowledge-architect@changelog-entries` rests on the consumer interface, "It
  exists only for a change of the consumer interface, as
  `design@knowledge-architect@this-repository-s-consumer-interface` lists it", which names that head
  for the printed forms of `klarch`.
- **c. Whether it is already recorded.** The act verdict on
  `design@knowledge-architect@changelog-entries` (`conflicts`, `check-reversal`) bears on the clause
  proposed, which no outcome here writes; `design@knowledge-architect@versioning-policy`,
  `design@knowledge-architect@entry-owning-component`,
  `design@knowledge-architect@changelog-reviewed-at-the-release` and
  `design@knowledge-architect@changelog-per-published-crate` (`constrains`, `respect`).
- **h. The proposal.** No change: the head on printed forms answers the question the file met, by
  one reading, and agrees with the release precedent. Held by the session.

Default: no change, already repaired.
Outcome: decided by the session: no change, already settled by 8204d2c5. Ground: `design@knowledge-architect@printed-output-internal-unless-named` makes every printed form internal but those it names, so a changed finding or refusal text owes an entry under `design@knowledge-architect@changelog-entries` only where it changes a named form.

## no-interaction-found: interaction sections that report none

Members in this file: interaction-none. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.
