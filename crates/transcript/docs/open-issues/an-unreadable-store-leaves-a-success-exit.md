---
kind: question
---
# Should `transcript` succeed when one harness's history cannot be read?

When Claude Code's history cannot be read and Codex's can, `list` and
`search` print "unavailable history" in the header, answer from Codex alone
and exit 0. A reviewer saw this under a memory limit. A script that checks
only the exit code takes part of the sessions for all of them. The header
gives no cause either.

Someone who uses one harness should still get an answer when the other's
directory is damaged. A different exit code, or the cause in the header,
could tell the two cases apart. See `design@cli@exit-code-ladder`.
