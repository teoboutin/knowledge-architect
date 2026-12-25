# Structure, wrong on purpose

### Pointers, one of each shape the resolver tells apart

A pointer into nothing: `design@planted@dangling-anchor`.

A pointer at an anchor nothing declares: `design@nowhere@twice-defined`.

A pointer with two segments: `design@planted`.

A pointer with four segments: `design@planted@twice@defined`.

An anchor where the kind goes, the old path form: `planted@notes/p.md`.

A reserved anchor where the kind goes: `*@notes/p.md`.

A slug with a hash sign in backticks, qualified, which nothing reads: `planted#twice-defined`.

The same, unqualified, naming an entry this project defines: `#twice-defined`.

A bare entry number, which nothing reads any more: R99.

A pointer that resolves, across a boundary: `design@widget@widget-decision`.

A pointer at a file that is not there: `path@planted@notes/missing.md`.

A pointer in the retired bare shape: `notes/missing.md`.

A pointer claiming a file where a directory stands: `path@planted@notes`.

An escape wearing a path this tree holds: `path@elsewhere@notes/p.md`.

A root pointer reaching inside a component: `path@planted@parts/widget/README.md`.

A generic pointer nothing carries: `path@*@notes/void.md`.

An issue nobody recorded: `issue@planted@no-such-issue`.

A link outside a navigation home: [a link](p.md).

A slug mentioned in the middle of a line is planted in the `unsound` project.

A pointer whose kind was forgotten: `@planted@notes/p.md`.

A pointer whose kind is misspelt: `desing@planted@twice-defined`.
