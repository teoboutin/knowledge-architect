---
kind: question
---
# What should `show` answer for a missing register and for the anchor `elsewhere`?

After staging removal of the design directory, `anchors` reported a missing home and exited 1. Showing the declared design register
described the absent home and exited 0. Both identified the absence. Decide whether displaying a declaration should succeed in this case
before treating different exit codes as a defect.

A second case concerns a path citation the checker accepts under the word `elsewhere`. `show` answers that no anchor has that name. Nothing
in the tree can be printed for it. Consider listing the passages that cite it.
