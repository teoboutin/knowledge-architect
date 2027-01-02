---
kind: opportunity
---
# A project's additions can push a method over what Codex shows in one read

Codex shows at most about 40,000 bytes of a call, and our own pages stay below that, per `design@methodology@no-handbook-page-over-40000-bytes`. Author is at our own limit of 39,500, so an addition of a few hundred bytes in another project puts it over. Codex then leaves out the middle.

`generate` knows the size of each page it writes and could print a note that names the page and the limit. A refusal would be too much, since Claude Code reads such a page whole.

- Would a note at each `generate` be read, or become noise for a project that uses Claude Code alone?
- `[agents] harness` says which definitions a project generates. Could the note depend on it?
