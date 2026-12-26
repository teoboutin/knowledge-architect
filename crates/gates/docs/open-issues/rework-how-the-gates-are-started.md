---
kind: task
---
# Rework how the gates are started, with a meaningful option for CI

On 24 December 2026 the owner intended to rework the entry points of the gates command during the version after 0.13. That version was a quick release and
left them alone, so the time is open again. They have several ideas and have described one so far.

## An option for what only CI needs

`--ci` was removed because nothing used it. The need behind it remains, per
`design@gates@ci-needs-belong-in-the-command`. A project should be able to set up something for CI from the command
line and reproduce it locally with the same command.

Ask the owner for the other ideas before designing this one, since they are meant to fit together.

## Should every project use our gates library before a merge?

The owner reported a plan to make the procedures of work on a branch and of the merge a fixed part of the workflow, and to rely on the gates library
with one command, `cargo --locked x gates --merge-ready`. They chose that name. Contribute teaches the procedure for a merge on one machine and for a push to a shared
remote, and names the command as the one of the standard setup, so no project has to have it. A project that uses pull requests still
writes its own procedure, per `design@methodology@procedure-replacement`. The plan had two shapes, a local merge followed by a push and a pull request with CI,
so the second one is missing.

Making it a requirement would let the methods rely on it. A project would then also need the gate `clean` in its list. On 25 December 2026 three other
projects of the owner used the library. Thaum ran this command at 0.13. rootpoint, at 0.8, ran bare `cargo x gates`, and ventus, at 0.11, `--require-rebased`, which
`--merge-ready` has replaced since. The same command serves a local merge and a CI run that the merge waits for.

See `goal@common-development-workflow` and `design@gates@merge-checks-behind-one-flag`.
