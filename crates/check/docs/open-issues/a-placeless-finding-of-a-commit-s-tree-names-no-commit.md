---
kind: observation
---
# A finding with no place, raised over a commit's tree by `commits`, may name no commit

## Summary

`commits` names the commit of each finding of a commit's tree by setting the commit of the
finding's `Source`, and a finding with no `Source` keeps none. An extension's `Custom` built with no
source, over a commit's tree, would then reach the outcome and the printed text with nothing that
says which commit it belongs to. No `Source` shape names a commit alone. Read in the code, not run.

## Details

### What

In `path@check@src/commands/history.rs`, the loop that takes a commit's tree findings into the
run's sets the commit only `if let Some(source) = f.source_mut()`. A `Finding::Custom` whose
`source` is `None`, the shape the doc of `Custom::source` names for "a finding with no place",
passes through unchanged.

The same gap on the message side was measured by the adversarial reviewer of the commands, in the
review before the merge of the branch that made a finding an enum of kinds: an extension whose
`check_message` returned a `Custom` with no source over a two-commit range printed two findings,
each with no commit, and `CommitsOutcome.findings` held `source: None` for both. That branch
repaired the message side: `relabelled` gives such a finding `Source::Message` with the commit and
no region, the whole message. The tree side has no such repair, since `Source::File` needs a path
and `Source::Message` would say the finding is about the message.

Not established: whether an extension's finding with no source over a commit's tree reaches this
loop. A test would show it: an extension whose tree check returns `Custom::new(.., None, ..)`,
run by `commits` over two commits, then the outcome's findings read for their commit.

### Why it matters

A reader of the output of `commits` over a range sees a failing finding it cannot assign to a
commit, so it cannot tell which commit to repair. The per-commit verdicts still say which commits failed. Where such a finding reaches the
loop, the code diverges from `design@model@finding-source-is-data`, under which `commits` sets the
commit of every finding of a commit's tree, an extension's included: the head stands, so the code is
the defect.

### What would close it

The test above, run: where it shows no commit, a `Source` shape that names a commit alone, such as
a `File` whose path is optional or a variant of its own, which `commits` sets for such a finding,
and the test then passing; where it shows the finding cannot reach the loop, the reason recorded
at the loop and the entry closed.
