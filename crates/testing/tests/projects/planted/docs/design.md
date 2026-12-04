# planted — design

Every defect this project carries is one a checker must find.

### A decision recorded here `##twice-defined`

The one decision this project defines at the root; the one with the same name a second
time, the one at a level its register does not declare and the one at the head of a plain
line are planted in the `unsound` project, whose run stops before they are read.

### A decision that names what it stands on `##names-what-it-stands-on`

It stands on `design@planted@twice-defined`, and serves `goal@planted-goal`.

**Relies on:**

- `design@planted@twice-defined`
- `goal@planted-goal`
- `design@planted@list-not-last`

### A decision whose list is not its last block `##list-not-last`

It stands on `design@planted@twice-defined`.

**Relies on:**

- `design@planted@twice-defined`

Planted: a paragraph after the list.

### A decision whose list is malformed `##malformed-list`

It stands on `design@planted@twice-defined`.

**Relies on:**

- the decision above
- `design@planted@malformed-list`
- `design@planted@twice-defined`
- `design@planted@twice-defined`

### A decision whose list holds no item `##empty-list`

Its argument, and a label with nothing under it.

**Relies on:**

### A decision whose label is misspelt `##near-label`

It stands on `design@planted@twice-defined`.

**Relies on**:

- `design@planted@twice-defined`
