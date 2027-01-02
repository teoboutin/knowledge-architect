# The boundary between reading and checking

## Query builds without the checker `subject:query-builds-without-the-checker`

Someone adding a command here may find that the checker already computes
part of the answer. Depending on it would work. Every program that only
wants to look something up would then also build the project policies and
the extension machinery, and a change to a policy could alter a lookup.

### Decide where a new command belongs

- `relies-on` `design@knowledge-architect@model-crate`

Query gets the meaning of the record from the model. A command that
reports whether the project follows a rule belongs in Check.
`design@knowledge-architect@model-crate` explains why they can do without the checker.

A query that seems to need a check may have found a fact that both tools
should get from the model. Whether the record is fit for exploration is
the example at hand. Two functions of the model decide it, one that reads the record and one that
finds its broken citations, as `design@knowledge@validity-for-exploration` explains. So
a lookup that warns of them has no reason to depend on Check.

### A test watches the boundary

Cargo would accept the dependency and nothing would look wrong.
`path@testing@tests/dependency_rules.rs` lists the crates that Query and
the model build with, directly or through another crate, and fails if the
checker is among them. Dependencies used only by tests are outside its
scope, since they reach no user of the crate.

## Commands need to know what the project's extensions declare `subject:a-function-takes-a-configured-manifest`

A project can add its own checks as an **extension**. The extension may
read a table of its own in the manifest and generate documents. A command
that starts from the plain manifest reads those documents as if someone had
written them. If the extension has a table, the lookups refuse the project
altogether, because nobody has claimed it.

### The caller prepares the manifest

Applying the extensions is the work of a function in Check, which this
crate cannot call. Whoever calls a query does it first, with the extensions
of the running program. Query then reads the same project as that program's
checker.

The ordinary commands do this today, in one place. Another program that calls
queries would have to do the same.
A test follows an ordinary command over a project with an extension's table
and finds that it is accepted.

### A type could make the step impossible to forget

- `relies-on` `design@knowledge-architect@api-facade`
- `relies-on` `design@knowledge-architect@this-repository-s-consumer-interface`
  Only this project's own callers are meant to use the crate.

If queries accepted only a type returned by that function, a caller could
not skip it. We left this open because `Manifest` is part of the interface
offered to extension authors, and nobody had worked out how far the change
would spread. The crate has no intended users outside this project, so the
gain would be protection for our own callers.

That protection has become more valuable. There was one caller to get
right when we made the choice, and there are now three. Forgetting the step
shows at once in a project with an extension's table, since every lookup
refuses. It is easy to miss where an extension only generates documents,
because the lookups then answer normally. Weigh this
again once the effect on `Manifest` is known. A false pass that
someone observed and the proposal are in
`issue@knowledge-architect@a-caller-of-our-crates-can-skip-configuring-the-manifest`.
