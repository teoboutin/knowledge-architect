---
kind: defect
---
# A misplaced declaration marker gives no usable order for combining it with a tag

In a design subject try the following level-three heading.

```markdown
### Clock `assumption:one-clock` `tag:warning`
```

The checker reports a misplaced or unsupported assumption marker. Reversing
the markers passes. The recording method describes both as heading endings.
An author cannot tell from the finding whether the combination is allowed.
See `path@model@src/subjects/read.rs`. Give the accepted order at the point
of repair and check the corresponding advice in the handbook.
