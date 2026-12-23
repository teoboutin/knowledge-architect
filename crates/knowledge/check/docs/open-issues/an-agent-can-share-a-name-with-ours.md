---
kind: observation
---
# An agent of the project can share a name with a generated one

A harness finds an agent by its `name` field. Of two files with one name,
Claude Code loads one and says nothing. Generation refuses a repeated name
among the roles of the handbook. It never looks at the agents a project
keeps beside ours.

A reviewer tried two cases on 23 December 2026. In the first, a project had
an agent `observer` and a handbook role `observer`. In the second, the flat
file of an old spec-first reviewer stayed beside the new one. `check` passed
in both. The wrong brief could then run.

## What to consider

The changelog warns about both cases. A finding could compare the `name` of
other files in the two agent directories. It would need to read a little
YAML and TOML that belongs to the project. A real collision would be a
reason to add it. See `design@methodology@agent-definitions`.
