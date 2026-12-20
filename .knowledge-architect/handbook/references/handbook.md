# Maintaining this handbook

The generator owns the root AGENTS.md and everything in the handbook directory.
Regeneration removes obsolete files there. Keep editable sources in the sibling
handbook-src directory.

Edit introduction.md for a project overview. The file may be empty.
Declare methods, references, roles and additions in methodology.toml.
Use paths relative to that directory.

```toml
version = 2

[fragments]
units = "units.md"

[[method]]
id = "measurement"
description = "Prepare a measurement run"
source = "measurement.md"

[[addition]]
id = "calibration"
target = "methods/project/measurement"
source = "calibrate.md"
```

A reference or role uses the same fields as a method. Use the path below
the handbook directory without the file extension as the target of an
addition. Project documents have a project/ segment under their kind.

An addition follows the existing text. It cannot remove a shared passage.
When local practice differs, identify the advice it replaces and explain
when to follow the local approach. Define fragments in your own catalog.
The generator resolves bundled and project fragments separately.

In Markdown, a line beginning with %% is a maintenance comment. Put a
fragment reference on its own line. Fenced examples remain literal.

```markdown
%% Revisit this on the next calibration run.
{{fragment:units}}
[Measurement](handbook:methods/project/measurement.md)
```

Run `cargo klarch generate` and inspect the differences. For a partial commit,
stage the source changes and run `cargo klarch generate --staged`. If generation
fails, fix the named source before relying on the published edition.
