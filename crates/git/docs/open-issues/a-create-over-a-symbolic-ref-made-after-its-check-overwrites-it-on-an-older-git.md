---
kind: question
---
# On git 2.40.0 and 2.43.0, a create replaces a symbolic ref another writer makes between `create_ref`'s check and its write

## Summary

`create_ref` of `path@git@src/refs.rs` refuses a name `git symbolic-ref -q` reads as a symbolic
ref, then runs `git update-ref --no-deref <name> <id> ""`. git 2.40.0 and 2.43.0 run that create over
a dangling symbolic ref, exit 0, and replace it with a ref at `<id>`; git 2.53.0 refuses it. So on
the older gits a dangling symbolic ref another writer makes between the check and the create is
replaced, a write `design@git@ref-writes-never-overwrite-another-writer` says the library never
makes. Whether one step can refuse it on those gits is not established.

## Details

### What

- Measured on 2026-12-14 with git 2.40.0 and 2.43.0, each built from its release source, and the
  system's 2.53.0: in a new repository, after `git symbolic-ref refs/klarch-test/link
  refs/heads/nowhere`, `git -c gc.auto=0 update-ref --no-deref refs/klarch-test/link <id> ""` exits
  0 on the first two, the ref file then holding `<id>`, and 128 on 2.53.0, "cannot lock ref ...:
  dangling symref already exists".
- The check before the write closes the case where the symbolic ref exists before the call, which
  `a_write_of_a_symbolic_ref_never_reaches_its_target` of the same file tests. The race is read
  from the code, not reproduced.
- What is overwritten is a symbolic ref whose target does not exist: it names a ref and holds no
  commit, so no commit is lost; the name of its target is.
- Measured on 2026-12-14 by an adversarial reviewer, on 2.40.0 and 2.43.0, each over a dangling
  symbolic ref in a new repository: `printf 'option no-deref\ncreate <name> <id>\n' | git update-ref
  --stdin` exits 0 and replaces it, and so does `git update-ref --no-deref <name> <id>` with an old
  value of forty zeros. Neither closes the race.

### Why it matters

`design@git@ref-writes-never-overwrite-another-writer` states that no write of the library overwrites
what another writer put there, and `design@git@a-ref-write-never-reaches-a-symbolic-ref-s-target`
states that this issue holds the race open on these gits. The versions between 2.43.0 and 2.53.0,
and 2.41 and 2.42, are not measured. The owner ruled that git 2.43.0, Ubuntu 24.04's, must
work.

### What would close it

A form of a create that refuses a dangling symbolic ref on git 2.40.0 and 2.43.0, which replaces the
read before the write, so the race leaves both heads; or the measurement that no form git offers
does, the two heads then keeping the race as a stated exception, with that measurement as its
ground.
