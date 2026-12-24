---
kind: opportunity
---
# Several checks of a release are done by hand

`path@agent-config@release.md` asks for some comparisons that need no judgement. A session does them by reading, for every crate and at every
release. After release 0.11.0 its author wrote that "a release preflight command could compute all of them".

| Step | The comparison |
| --- | --- |
| 4 | The shipped text cites nothing from our record |
| 6 | crates.io has no such version yet, and each crate belongs to the owner |
| 7 | The files in each package against the list we expect |

A published version cannot be replaced, so a package with a file missing stays that way. A crate that was overlooked in step 6 fails its
upload after the crates before it were published.

## Leads

- A command of `cargo x` could do all three and print what differs. It is work that only this repository has, as in
  `design@xtask@a-local-task-is-the-maintenance-tool-s`.
- Step 4 also asks for judgement about the text, which stays with the reader.
- Moving the `Next release` entries under a version concerns other projects too. See
  `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`.
