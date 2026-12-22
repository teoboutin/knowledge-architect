---
kind: defect
---
# A finding without a file loses its commit when an extension judges a tree

An investigator reproduced this with the public library on Linux.
Have an extension return `Custom::new(.., None, ..)` from its tree
check and run `commits` over two commits. Both findings lack the
commit they concern. The per-commit verdicts identify failing commits
but cannot tell a reader which finding to repair in each one.

## Context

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

## Lead

Keep the commit identity even when no path can be supplied, as
`design@model@finding-source-is-data` requires for tracing findings.
Try a source variant for the commit alone. Check both the returned
findings and their rendered diagnostics, including message findings
to avoid misattributing a problem with the tree to the message.
