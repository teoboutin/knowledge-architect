---
kind: defect
---
# `show` of a file under the wrong component says that nothing refers to it

A file belongs to the innermost component that holds it, and a citation of it names that component. `show` also answers for the file under an
enclosing component, and then says that nothing refers to it, with exit status 0. Someone who takes a path as Git prints it gets this answer.

On 26 December 2026, in this repository, two places referred to `path@git@src/history.rs`, and `show` listed them for that citation. With the anchor
`knowledge-architect` and the path from the root of the repository, it printed the same file and "referenced by nothing".

`check` refuses the second citation and advises to anchor at the deepest component that holds the file. `show` should do the same, since it answers from the resolver
of the checker, per `design@query@show-a-path-of-every-component`.

## The answer comes after the whole file

`show` prints the content of the file first, 40 kB in this case, and the places that refer to it last. A harness that shortens long output drops the part
the reader wanted. For 48 files of one change the output was about a megabyte. An option that leaves the content out would serve a reader who only
asks who refers to a file. See `issue@query@no-command-lists-the-standing-entries-citing-a-set-of-entries`.
