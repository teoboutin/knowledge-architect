---
kind: defect
---
# Two repairs of the writers' refusal send the reader to the changelog check, which `index` does not run

## Summary

The writers' refusal, fn `refusal` in `path@model@src/changelogs/refusal.rs`, gives two of its
cases a repair that names no repair but the `changelog` check's: an unread line of a crate's
changelog, `OMITTED_REPAIR`, "repair the line as the changelog check reports it, and run again",
and a changelog crate's file the changelog checks cannot read, `UNREAD_FILE_REPAIR`, "repair the
file as the changelog check reports it, and run again". `index` and `index --staged` run no check,
so their reader is sent to a command they did not run to learn what to do.

## Details

### What

- Reproduced with the debug `klarch` built from the commit that gives the changelog's causes of an
  omitted entry their texts in `model`, over a mock of two Components `a` and `b` whose manifest
  declares `[changelog] categories = ["A", "W"]`, with a line `stray text no entry holds` below an
  entry under `## Next release` of `a/CHANGELOG.md`, separated from it by a blank line. `klarch index`
  exits 2 with:

  ```text
  error: a/CHANGELOG.md:11: the line is no entry, no version heading and no continuation of an entry, and the assembled changelog would omit it. Nothing was written.
         repair the line as the changelog check reports it, and run again
  ```

- The sites, named in prose per `issue@model@a-rust-item-named-in-prose-has-no-checked-form`: the
  `Omitted::Unread` arm of fn `refusal`, which returns `OMITTED_REPAIR`; and the arms over
  `Crates::trouble` and over a `CHANGELOG.md` a `[walk]` row keeps out, which return
  `UNREAD_FILE_REPAIR`.
- Ruled out: an entry the assembled changelog has no place for, whose refusal states the repair of
  its cause, as the `changelog` check does, by `NoPlace::texts`.
- Not reproduced: the repair of `UNREAD_FILE_REPAIR`, read from the code alone.

### Why it matters

`principle@finding-names-the-repair` asks each refusal to name the repair of its case; these two
name another command instead. `design@model@assembled-file-not-overwritten` says each refusal names
its repair. `check --fix` runs the checks after it writes, so its reader sees the check's finding,
but `index` and `index --staged` refuse before any check and print nothing more.

### What would close it

Each case of the refusal states its own repair: the unread line, the repair the `changelog` check's
finding on a line of no grammar gives, and each kind of unreadable file, the repair of the check's
finding on that kind, both taken from one text in `model` as the causes of an entry with no place
are; with a test per case that compares the repair whole, and a recorded mutation.
