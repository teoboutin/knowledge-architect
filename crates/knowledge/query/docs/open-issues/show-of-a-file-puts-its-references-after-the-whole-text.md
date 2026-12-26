---
kind: opportunity
---
# `show` of a file puts the references to it after the whole text

Someone who asks which passages cite a file gets its content first. For `path@git@src/history.rs` that is 40 kB, and the few places that cite it come
last. A harness that shortens long output drops the part the reader wanted. On 26 December 2026 a reviewer asked for each of the 48 files of one change
and got about a megabyte. `git grep` found the same issue at once, but misses a citation through `*`.

An option that leaves the text out would serve them. It could also serve
`issue@query@no-command-lists-the-standing-entries-citing-a-set-of-entries`, which asks for the uses of everything a change edited.
