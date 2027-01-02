# Open an issue

Read this before you open one. [Record](handbook:methods/record.md#track-unfinished-work) says what to do with an issue that exists.

Use the responsible component's open issues directory. The name of the file is the identifier of the issue, so
[choose one that tells what it teaches](handbook:methods/record.md#choose-an-identifier-that-tells-what-the-entry-teaches). While the cause is
open, name what someone can observe. Give the file a kind in frontmatter, a useful title and enough introductory
prose to judge relevance before any further heading.

```markdown
---
kind: observation
---
# Different file counts for the same commit

Two machines reported success with different counts. We have yet to
establish whether the two runs examined the same files.
```

| Kind | Why open it? |
| --- | --- |
| Defect | A known problem needs correction. Give expected and observed behaviour. |
| Observation | A finding may matter but its interpretation is uncertain. |
| Question | An answer would inform a decision. |
| Opportunity | An improvement looks promising without a commitment to pursue it. |
| Task | Intent is established and work remains. |

File an incidental observation with what you know. It can wait for
investigation. Keep apart what you observed, a possible explanation, the desired outcome and a **lead**, a promising direction to examine. A lead
gains no authority from appearing in an issue, a plan or a reviewer's report. Preserve
ideas, optionally under Leads. Say what would distinguish
explanations and what affects timing. Put detailed measurements or
reproduction notes in an optional final level-two Supplement, and
essential qualifications in the main account.

If a finding calls a design or promise into question, cite it in
the issue. Someone who extends that rule can then discover the outstanding question even
if the code later moves.
