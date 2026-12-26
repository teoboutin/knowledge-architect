---
kind: observation
---
# The directory of a nested component can be cited through several components

`design@check@deepest-anchor-wins` says that a file or directory has one citation, through the closest component strictly above it. For the directory of a component the check
asks less. It accepts the citation through every component above. Here `version-control` holds the component `git`, and its directory can be cited through `version-control`
or through the root.

`show` lists the uses of the form it is given and not those of the other, so someone about to move the component can miss one. Seven components of this
repository are nested that way. We know of nobody who met it. A reviewer noticed it on 26 December 2026.

## Lead

In `anchored_target` of `path@model@src/resolver.rs`, a target that is an anchor's own directory is accepted at any anchor. Comparing with the closest anchor above
it would refuse the longer form, and would be a new finding for projects that use it.
