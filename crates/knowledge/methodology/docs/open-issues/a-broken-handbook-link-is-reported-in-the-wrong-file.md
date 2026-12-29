---
kind: defect
---
# The error for a broken handbook link names a line of generated text

A project's introduction.md links to `handbook:references/setup.md`, a page that 0.15.0 no longer has. `generate` stops with
"AGENTS.md: unknown handbook destination references/setup.md at line 11". The link is on line 6 of the introduction. Line 11 is a
line of the assembled text, which was never written, so the reader cannot open it. Found on 29 December 2026 in a trial upgrade
from 0.14.0.

The run also stops at the first such link. Whoever has several repairs one, runs `generate` again and meets the next.

Every release that renames a page sends adopters here. The function that resolves the links in
`path@methodology@src/handbook.rs` receives the assembled page. To name the source, it would have to resolve the links before the
parts are joined, or be told where each part begins.
