---
kind: defect
---
# The advice for a link into another plan leads to a second refusal

A document of one plan linked to a file of another with a relative path.
`check` refused the link and suggested a backticked `path@<anchor>@<path>`
reference. Written that way, for example with the anchor `plans` and the path of
migration-method.md, `check` refused it too, since it "cites a plan by its path",
and asked for the citation of the plan.

The second answer is the intended one. The first message could give it directly when
the target lies in a plan. No form then leads to a file inside another plan, so the
reader has to be told its name in prose. Consider whether that is enough.
