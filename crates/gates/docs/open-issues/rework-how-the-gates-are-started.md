---
kind: task
---
# Rework how the gates are started, with a meaningful option for CI

The owner intends to rework the entry points of the gates command during the version after 0.13. They have several ideas
and have described one so far, on 24 December 2026.

## An option for what only CI needs

`--ci` was removed because nothing used it. The need behind it remains, per
`design@gates@ci-needs-belong-in-the-command`. A project should be able to set up something for CI from the command
line and reproduce it locally with the same command.

Ask the owner for the other ideas before designing this one, since they are meant to fit together.
