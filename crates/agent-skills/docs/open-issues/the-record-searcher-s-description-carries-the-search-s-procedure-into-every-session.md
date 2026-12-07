---
kind: design
---
# The record searcher's description carries the search's procedure into every session's agent list

## Summary

`agent@knowledge-architect-record-searcher`'s `description` holds the workflow's steps, against
`design@agent-skills@search-runs-a-saved-workflow`, which says it "restates no step", and the acts
on each result and every output, which that head keeps in it. The harness lists the description in
every session, so each session that never runs a record search loads it, a size cost under
`design@agent-skills@context-cost-of-agent-text`.

## Details

### What

- The description is 4366 characters on main and was 3079 at `v0.11.0`:
  `git show <rev>:crates/agent-skills/content/agents/record-searcher.md | awk '/^description:/{print length($0)}'`.
- The divergence: the sentence "The workflow writes the title listing with `{{command}} worklist
  --titles`, dispatches `agent@knowledge-architect-seed-reviewer` once per listing, which adds seeds
  and pulls in entries, then writes the work list of the selection with `{{command}} worklist --out`
  and dispatches the searchers." came with `0a7102f4`, whose message lists "the workflow's order"
  among the description's changes; the spec that commit built says nothing of the description.
- The rest: the description holds what the head keeps there, the `args`, the acts on `refusal` and
  `failing`, the session that cannot run the workflow, and each output and what it is for. The head
  argues that no dispatch passes through the session; it does not weigh where those acts are read.
- The instance: W7 of the retrospective workflow file
  2026-12-01-ventus-pin-move-0-11-klarch-workflow, which proposes that the description keep when to
  dispatch, and the procedure move to the agent's body or the workflow.
- The rivals:
  1. Delete the steps sentence only, which closes the divergence and leaves the cost.
  2. Move the acts on each result and the outputs to a fragment placed in the three skills that
     dispatch the search, the design, planning and retrospective-intake skills, each loaded only at
     its occasion; the description keeps what the agent does, the workflow's name and its `args`.
  3. Move them to the agent's body, which only the searcher reads, so the session that runs the
     workflow would not read them: this one fails on its reader.

**Re-entry point:** the next change to `agent@knowledge-architect-record-searcher`'s description, or
to `design@agent-skills@search-runs-a-saved-workflow`, whichever comes first.

### Why it matters

Every session of every adopting project loads the description in its agent list, and most never run
a search, against `goal@only-needed-instructions`; and a text that restates the script's steps
drifts from the script, the failure the head's "restates no step" prevents.

### What would close it

The steps sentence deleted or the head changed to admit it, and a discussion under
`skill@knowledge-architect-design` that keeps the acts and the outputs in the description on an
argument the head records, or moves them, rival 2 or another, with the head rewritten.
