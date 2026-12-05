---
kind: defect
---
# A `[locations]` key that TOML must quote is printed bare in the manifest's complaints

## Summary

The complaints of phase 1 about a location, in `path@model@src/manifest.rs`, name its table as
`[locations.{name}]`, the key as the manifest's table holds it once parsed. A key that TOML writes
only quoted, such as `"a b"`, is then printed `[locations.a b]`, a table header the manifest does
not hold and TOML would not read. `principle@printed-paths-with-slashes` says a manifest row or a
listed name the model refuses "is printed as it was written". The empty key alone is printed as
written, `[locations.""]`, since the branch that shows every refused `[project] components` row as
written.

## Details

### What

- Read from the code at the commit that opened this entry, not reproduced by a run: the format
  strings `"[locations.{name}] path"`, `"[locations.{name}] carries ..."` and the candidate's
  `declared_at`, `format!("[locations.{name}]")`, all in fn `resolve_anchors` and fn
  `normalise_paths` of crates/model/src/manifest.rs, interpolate the parsed key with no quoting.
  These items are named in prose, per `issue@model@a-rust-item-named-in-prose-has-no-checked-form`.
- Which keys reach a complaint at all is not established: a key with a space is no anchor name,
  so it is refused as a name that cannot be spelled in a reference, and that statement prints it
  bare too; a quoted key holding a `.`, `"a.b"`, is one key, printed `[locations.a.b]`, which TOML
  reads as a nested table.
- Met by the repairer of the review before the merge of the branch that shows every refused
  components row as written; that branch limited the fix to the empty key.

### Why it matters

A reader looks for the printed header in knowledge-architect.toml to find the row to change, and
`[locations.a b]` is not there; the principle exists so that a refused row is found as written.

### What would close it

Every complaint that names a location's table prints its key as TOML writes it, quoted where TOML
requires a quote, with a test over a key that needs one.
