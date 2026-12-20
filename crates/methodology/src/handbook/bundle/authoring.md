# Maintaining this handbook

Use [authoring guidance](handbook:methods/author.md) when deciding what
to teach and where readers need it. Use [review](handbook:methods/review.md)
to prepare or carry out a review of the result.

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
description = "Use before collecting measurements to select the calibration and units."
source = "measurement.md"

[[addition]]
id = "calibration"
target = "methods/project/measurement"
source = "calibrate.md"
```

The generator lists method and reference descriptions in AGENTS.md.
Describe an occasion someone can recognise before they know the method
by name. The handbook index also lists roles.

A reference or role uses the same fields as a method. Use the path below
the handbook directory without the file extension as the target of an
addition. Project documents have a project/ segment under their kind.

An addition follows the existing text. It cannot remove a shared passage.
Identify any technique the project replaces and when to follow the local
approach. If the addition conflicts with an essential responsibility,
raise it with the owner. For an agreed standing departure, state the
affected responsibility, the owner's decision and its scope in the
addition. Keep a one-time exception out of standing instructions.

Define fragments in your own catalog. The generator resolves bundled
and project fragments separately.

In Markdown, a line beginning with %% is a maintenance comment. Put a
fragment reference on its own line. Fenced examples remain literal.

```markdown
%% Revisit this on the next calibration run.
{{fragment:units}}
[Measurement](handbook:methods/project/measurement.md)
```

Run `{{command}} generate` and inspect the differences. For a partial commit,
stage the source changes and run `{{command}} generate --staged`. If generation
fails, fix the named source before relying on the published edition.
