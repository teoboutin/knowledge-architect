---
kind: question
---
# Which unfamiliar notations should the citation scanner leave alone?

The scanner reports an empty kind when a backticked span begins with
an at sign and contains a slash. A trial with a scoped JavaScript
package name produced this finding. The old primer import line also
met this condition. See `design@model@at-span-candidate-rule` for the
current recognition rule.

## What would we miss by narrowing it?

A path using the retired escape or a citation missing its kind can
look like a package name. Compare the consequences of missing these
errors with the cost to projects documenting scoped packages. We have
not established how many projects still need the old diagnostic.

Also try a Git remote in scp syntax in a project with an anchor named
git. Here a familiar username looks like a misplaced anchor. A remedy
for empty kinds alone would leave this collision untouched.
