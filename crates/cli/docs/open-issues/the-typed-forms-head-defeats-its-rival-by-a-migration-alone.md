---
kind: question
---
# The head keeping `Manifest::find` and `cli::locate` beside their typed forms defeats its rival by a migration alone

## Summary

`design@cli@typed-forms-beside-find-and-locate` keeps two forms of the search for the manifest: the
`String`-error functions `Manifest::find` and `cli::locate`, and the typed ones `Manifest::find_typed`
and `cli::locate_typed` that answer `FindError`. The only ground it gives against the rival, the two
functions changed to answer `FindError`, is the build break of an extension binary whose closure
answers a `String` error: a migration. It names no use a consumer would lose.
`design@knowledge-architect@capability-cost-before-migration` ranks a migration as the lowest cost,
so the head's argument may not stand.

## Details

### What

The head's body states one argument against the rival: "The rival, the two functions changed to
answer `FindError`, breaks the build of every extension binary whose `cli::locate().and_then(...)`
closure answers a `String` error." Its other sentence, that "a second walk for the manifest file at
each site could disagree with the one `Manifest::find` makes", argues for one walk shared by both
forms, which the rival also keeps. Nothing in the head names what a consumer could do with the
`String` forms that it could not do with the typed ones, which can be turned into a `String` by
`to_string()`.

The question: does the head stand once the migration is weighed as the lowest cost, or does the
rival, one function per search answering `FindError`, win, its migration named by a Migration
entry of `cli`?

Seen by the changelog axis of the review of the release of 0.12.0, which judged it outside its
predicate. The same release range repaired an argument of the same shape on `Refused::repair` in
`model`, in the commit "[model, check, cli] Why the assembled changelog has no place for an entry is
`model`'s, ...", on the ground of the same head.

### Why it matters

Two forms of one search are two items of the consumer interface to keep documented and tested, and a
new caller has to choose between them. If the head's only ground is a migration, the record keeps
that cost on an argument `design@knowledge-architect@capability-cost-before-migration` ranks last.

### What would close it

The question taken to `skill@knowledge-architect-design`, on the head: either the head gains a
ground that names a use a consumer would lose with the rival, or the head is reversed, the rival
built, and the change's Migration entry written in `path@cli@CHANGELOG.md`.
