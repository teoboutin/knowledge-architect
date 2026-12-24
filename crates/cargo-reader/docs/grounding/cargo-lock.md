# What a `Cargo.lock` holds

## Which version of a package does a project build? `subject:locked-packages`

### The file lists each version

Read in the Cargo book shipped with `cargo 1.98.0 (797e8a9bc 2026-08-05)`, in
guide/cargo-toml-vs-cargo-lock.html: "Cargo.lock contains exact information about your dependencies."
Observed with that Cargo in a project written by `klarch init`, on 24 December 2026:

- The file is TOML, `version = 4`. Each package is a `[[package]]` table with `name` and `version`.
- A package is listed once for each version. With `knowledge-architect-gates` required as `0.12` under one
  name and `=0.11.0` under another, the file held 0.11.0 and 0.12.0.
- After an edit of a Cargo.toml the file is unchanged until a Cargo command resolves again.

### A crate in a workspace can have one that Cargo ignores

A reviewer put a lock file with older versions beside a member of a workspace. Cargo used the one at the
root, and `cargo fetch` left the other as it was. Such a file can remain after a crate joins a workspace.

### Limits

Only version 4 of the lock file was observed.
