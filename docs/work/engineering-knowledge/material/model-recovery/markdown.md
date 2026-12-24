**One substantiated defect needs a repair: a rendered heading between two mid-document `---` or `+++` lines now disappears, and `check` can pass over the loss.** I found no regression in the project's current records.

## 1. Defect (regression): headings between thematic breaks vanish

**Cause**
- `analyse` in `crates/knowledge/model/src/source/md.rs` uses `Options::all()` minus wikilinks, which enables both metadata-block extensions.
- pulldown-cmark 0.13 tries those blocks at any unindented block start, not only at the top of the file (`firstpass.rs`, "metadata blocks cannot be indented"). A `---` directly followed by a non-blank line, with a later `---`, swallows everything between them.
- `scan.rs` (`section_starting_at(n).and_then(…)`) now relies on those sections alone. `unread_headings` uses the same parse, so phase 2 can't report the loss either.
- The base scanner still saw these headings.

**Reproduction** (design home):
```
### First choice `##first-choice`
…
---
### Unslugged choice
Body two
---
```
markdown-it in CommonMark mode renders `<hr />`, `<h3>`, `<hr />`.

| Case | Base 98fc15d | 027c842 |
| --- | --- | --- |
| Unslugged design heading | `check` fails: carries no slug | **`check` passes**; `show design@demo@first-choice` and `partition --bodies` include the lost section's text |
| Issue entry with `---`, then `## Supplement`, then `---` | `show --without-supplement` omits it | **The supplement is printed in full**, and `check` passes |
| The same entry with `## After` following | `check` fails: supplement is not last | **`check` passes** |
| Slugged heading | Not run; the base scanner reads this heading | Entry undefined. `check` fails, but says the slug is "in the middle of a line" and advises moving or deleting it |
| `**Relies on:**` under the swallowed heading | Assigned to the swallowed heading's section | Assigned to `first-choice`, the preceding subject |

**Impact**
- The last row is the wrong-owner failure that Q999–1002 sets out to prevent.
- The supplement case defeats a cut meant to withhold that text from a reader.
- It also contradicts `headings-open-with-hash-marks`, which says every other heading Markdown reads is reported.

**Why the tests miss it:** the new test in `scan/tests.rs` only places metadata at byte 0, where hiding the heading is right. Code and test share the assumption that a pulldown metadata block is always document metadata. There is no mid-document case.

**Possible repair:** recognise metadata only at the start of the document. Simply disabling both extensions would probably break the new `+++` and blank-line YAML cases. Add tests for a mid-document pair, both slugged and unslugged, and for a supplement.

## 2. Risk: headings hidden in raw HTML get no diagnostic without a slug

`<details>` directly followed by `### Hidden choice`, with no blank line, failed `check` on base and now passes. A reliance below it belongs to the previous subject.

This follows Markdown and the new design text, so I don't call it a defect. But a common typing mistake is now silent. The changelog asks people to review for missing entries, and the checker gives them no lead for unslugged ones. Whether to report heading-shaped lines that open no section is a design choice.

## What held up

- **This repository:** `model` output is identical on both revisions (789 documents, 11,064 observations). So are the `partition --bodies` outputs for design (643 entries), principles, assumptions and goals. I ran these on a copy with renamed packages and a changed version pin.
- **Fuzzing:** I compared 6,000 generated documents with markdown-it.
  - The new code added no heading that base lacked.
  - Documents with a heading markdown-it doesn't read fell from 1,101 to 12. The examples I looked at involve footnotes or metadata delimiters.
  - 23 documents lost a supported, rendered heading. 22 have a delimiter line above it; the other involves a footnote, where the two parsers differ.
- **Rust comments:** a sample with doc headings, HTML, a fence and dashes gave the same output on both revisions.
- **Frontmatter:** file entries starting in frontmatter still show whole. The preamble fallback in `records::section` looks correct.
- **Section lookup:** I found no way for two Markdown scopes to share a first line, so the binary search looks sound.
- **Changed records:** the deleted issue has no remaining references, and the cluster's count of three is right.
- **Tests:** the model and query suites pass, which confirms they don't catch finding 1.

## Not checked

- `containing_subject` (`partition.rs`), `IssueBody::read` and the supplement checks still derive boundaries from heading observations, not shared scopes. They agree when all headings are supported. I didn't test `partition` on non-design registers containing setext or quoted headings.
- I didn't exercise plan documents, changelog parsing, `show` on harness sections, or CRLF input. I also didn't run the full gates.
- I read only part of the owner conversation and none of the earlier worker reports. I didn't read the handbook methods.

## Side effect to know about

A failed `cd` made one `git add -A` run inside the principal checkout. I checked straight afterwards: it was clean, nothing was staged, and its index was last written on Dec 20. The feature checkout is unmodified apart from build output, and nothing I started is still running. The fixtures, base clone and fuzz script (`tools/fuzz.py`) are in scratch, not in supplements.
