**The repair fixes my finding: every reproducer now gives the right result.** I found no blocking regression. Two smaller points remain: a gap when a file opens with a delimiter, and a behaviour change the changelog doesn't mention.

I compared eb9edd9 with a build of the same tree using the 027c842 `md.rs`, the only non-test code that changed.

## Reproducers

| Case | 027c842 | eb9edd9 |
| --- | --- | --- |
| Unslugged design heading between `---` lines | `check` passes | Reported: carries no slug |
| Two slugged headings, one with a `**Relies on:**` list | Both reported as "in the middle of a line" | `check` passes; `show` ends `first-choice` at its own boundary |
| `show --without-supplement` with the supplement between `---` lines | Prints the supplement | Omits it, with the usual notice |
| `## After` following that supplement | `check` passes | Reported: supplement is not last |
| A `---` or `+++` pair right after valid frontmatter | Heading lost | Heading read |

## Wider evidence
- **Fuzz:** I compared 10,000 generated documents with markdown-it. For documents that don't open with a delimiter, missed headings fell from 197 to 0 and extra headings from 27 to 0.
- **This repository:** `model` output is identical between the builds (9,710 lines), and `check` passes on the new revision.
- **Tests:** the model suite passes. The new test covers a mid-document pair for both delimiters, with slugged and unslugged headings, so it would have caught the defect.
- **Offsets:** masking replaces bytes with spaces, so later offsets hold. A reference after a masked block was still found on the right line.

## Remaining points

**1. Low risk: a document that opens on a thematic break can still lose headings silently.** With `---`, `## Opening heading`, text, then a later `---`, the model records no heading and `check` passes on an ordinary note. The same happens with `+++`.
- This is the deliberate "document opening" rule, and it is unchanged from 027c842. All the remaining fuzz mismatches are in files that open with a delimiter.
- Issue entries with valid frontmatter aren't exposed, because that block already takes the opening. A design area or note without frontmatter is.
- The bytes are ambiguous, so I wouldn't block on it. An optional improvement is to report a heading-shaped line inside an opening block that isn't valid frontmatter.

**2. Behaviour change worth a changelog line: some mid-document text now fails phase 2.** For example:
```
Text.

---
Note: a line
---
```
- The old build passed this. The new one reports "markdown reads a heading here that the checker does not read" at the `Note:` line, and phases 3 and 4 don't run.
- The new result is correct, since CommonMark reads a setext heading there, and the finding gives a workable repair.
- From the code, the released parser options hid this too, so adopters could see a new failure on upgrade. I didn't run the release to confirm.
- The current entry only mentions headings moving out of raw HTML and metadata. It doesn't mention these new findings.

## Limits
- I didn't exercise plan documents, changelog parsing or harness sections, or run the full gates.
- Rust comments also lose the metadata extensions, through the shared `analyse`. This repository's output didn't change, but I tested no targeted Rust case.
- My earlier note on unslugged headings inside raw HTML still stands as a design choice; this repair doesn't touch it.

I staged and committed nothing. I temporarily swapped `md.rs` in the assigned slot and restored it; the slot is clean and none of my processes are running. The fixtures and scripts are in this assignment's scratch directory.
