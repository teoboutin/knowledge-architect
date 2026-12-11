---
kind: defect
---
# The literal-scan command of the checker's own source prints a placeholder, where its head says it prints none

## Summary

`design@check@checker-source-literals-are-data` gives a command that prints each line of the
tool's source outside its test modules holding a string literal with a reference-shaped span, and
says that it prints none. It prints one line: a repair text in `path@model@src/tree/finding.rs`
whose span is a placeholder, `milestone@plans@<id>`. Either the command or the head's claim is
wrong.

## Details

### What

- **The command.** The fenced `sh` block of the head, in `path@check@docs/design/prose.md`, run at
  the project's root.
- **What it prints**, on the main branch after the change that made the findings of phases 1 to 3
  variants of their families, rendered with the run's context, which added the text:

  ```text
  crates/model/src/tree/finding.rs:689:                     "rename the directory; a milestone is cited `milestone@plans@<id>` and its \
  ```

  The literal is the repair that `TreeFinding::texts` gives a milestone directory whose name is no
  anchor. Its second span, `spec@<id>@<slice>`, sits on the next line of the literal and is not
  printed, since the command reads line by line.
- **Ruled out.** Not a test fixture: the command's test-module skip holds, and no moved test module
  of the branch that moved four modules' tests into child modules is printed. Not a reference the
  checker judges: a span with a placeholder in angle brackets is an illustration, per
  `primer@where-knowledge-goes`, so the text is no defect of its own.
- **Found by** three reviewers of that branch, each running the command, and reproduced by the
  session that dispatched them.

### Why it matters

The head's argument for reading the whole source rather than test modules only rests on that
command printing nothing: "a narrower rule would cost an attribute lookup to protect a class with
zero members". A run that prints a line reads as a member of that class, so the next session that
runs the command either takes a false member for a real one or learns to skip its output, and a
real member would then pass unseen. It strains `design@check@checker-source-literals-are-data`.

### What would close it

One of:

- the command's pattern made to skip a span whose anchor or id is a placeholder in angle
  brackets, run again, printing nothing, and the head's command replaced by it;
- or the head's claim reworded to name the placeholders it prints and why they are none of the
  class, if a pattern that skips them would cost more than the line it prints.
