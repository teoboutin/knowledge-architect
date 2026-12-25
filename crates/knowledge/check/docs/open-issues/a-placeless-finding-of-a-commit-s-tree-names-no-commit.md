---
kind: defect
---
# A finding without a file loses its commit when an extension judges a tree

An investigator reproduced this with the public library on Linux. Have an extension return `Custom::new(.., None, ..)` from its tree
check and run `commits` over two commits. Both findings lack the commit they concern. The verdicts say which commits
fail and cannot tell a reader which finding to repair in each one.

In `path@check@src/commands/history.rs`, the loop over the commits adds the commit to the source of each finding of the tree. A `Custom` with no
source, which its documentation allows for "a finding with no place", passes through unchanged.

Findings on a message had the same gap. One without a source now gets the whole message as its source, with the commit. That
does not serve here, since `Source::File` needs a path and `Source::Message` would say that the finding is about the message.

## Lead

Keep the commit identity even when no path can be supplied, as
`design@model@finding-source-is-data` requires for tracing findings.
Try a source variant for the commit alone. Check both the returned
findings and their rendered diagnostics, including message findings
to avoid misattributing a problem with the tree to the message.
