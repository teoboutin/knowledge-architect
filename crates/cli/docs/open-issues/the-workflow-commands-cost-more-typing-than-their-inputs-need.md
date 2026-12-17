---
kind: design
---
# The workflow commands ask for full ids, a flag per concern and an option for the activity

## Summary

A session types the inputs of the workflow commands many times. Several accept only the longest form, and
the refusal of a shorter one does not always name the form that works.

## Details

### What

Observed on 2026-12-17 by one session:

- `guidance session` is refused. The activity is given by `--activity`, though every call names an
  activity or a search purpose.
- A Work id has 32 hexadecimal digits. `inspect` with its first eight answers "unknown Work id. Run
  orient": `find` in `path@cli@src/cli/ground.rs` looks up the whole id. `transcript show`
  takes a prefix of a session id.
- `resolve` takes one `--concern` per index, so a shared judgement over 32 concerns takes 32 options.
  Its help documents the repetition. `ResolveArgs` in `path@cli@src/cli/ground/resolve.rs` reads each value
  as one integer, so neither a list nor a range is accepted.

Suspected mechanism: the commands mirror the fields of the MCP tools under
`design@cli@workflow-interface`, where a caller fills a schema and types nothing.

### Why it matters

A shape that is long to write is one that is written wrong or avoided. The cost falls on the
CLI's callers, which are the sessions without a connected MCP server.

### What would close it

A discussion of the CLI's shapes apart from the tool schemas, under
`design@cli@workflow-interface`: a positional activity, an unambiguous id prefix, and a list or a range
of concerns. Each is adopted or ruled out with its reason. A prefix strains
`design@cli@grounding-pages`, which requires an explicit Work identity, and the same lookup serves
`resume` and `resolve`, which write.
