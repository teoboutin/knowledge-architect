---
kind: observation
---
# The test of a refusal before the write fails when the suite runs as root, which a file's mode does not stop

## Summary

`a_refusal_before_the_write_leaves_no_record` of `path@mutate@tests/modes.rs` sets the target's mode
to 0o000, then to 0o444, and expects each run to be refused, exit 2. The test failed in a run of
`cargo x gates` on a cloud container that ran as root, exit 0 where 2 was expected. Root reads and
writes a file whatever its mode bits, so the refusal the test expects never comes. Not reproduced
on a machine run as a user.

## Details

### What

- Seen: the test gate of `cargo x gates`, run as root in a cloud container with git 2.43.0, failed
  this test, the run exiting 0 where the test asserts 2. The log of that run is not kept.
- Ruled out: git's version. The whole workspace's suite, run as a user on the owner's machine with
  git 2.43.0 and with git 2.40.0 first on `PATH`, each built from its release source, passed this
  test.
- The mechanism, an assumption not measured: the loop `for mode in [0o000, 0o444]` relies on the
  kernel refusing the read of a 0o000 file and the write of a 0o444 file, and a process with
  `CAP_DAC_OVERRIDE`, as root has, is refused neither. Whether root runs the suite anywhere but in
  such a container is not established.

### Why it matters

A contributor or a CI runner that runs the suite as root meets a failing test whose cause is the
user it runs as, and no defect of the hand mutation. The gates then fail on every branch there.

### What would close it

A run as root of `cargo test -p knowledge-architect-mutate --test modes a_refusal_before_the_write_leaves_no_record`
that shows the mechanism, then either a skip of the two modes when the test runs as root, saying so
on stderr, or a refusal produced another way, such as a target that is a directory.
