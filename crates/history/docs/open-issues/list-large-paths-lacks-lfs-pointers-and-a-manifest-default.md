---
kind: todo
---
# `list-large-paths` reads no Git LFS pointer, and its default size is not configurable in the manifest

## Summary

`klarch history list-large-paths` takes `--min-bytes <size>` alone, the default D6 of
`milestone@plans@history-commands`, which the owner approved. tcfd's `list-large-paths` also
reports, in a section of its own, the Git LFS objects a branch adds, by the size their pointers
state, and the owner would keep that support. The owner also proposed that the default size be
configurable in the project's manifest, beside `[history] base`. The session judged both too much
for the first slice of the milestone, and both wait here.

## Details

### What

- **Git LFS pointers.** tcfd reads a blob that is a Git LFS pointer by the size of the object the
  pointer names, against a threshold of its own, `--min-lfs-bytes`, and reports it in a section of
  its own, alive or dead at HEAD, with the count of the pointers below the threshold:
  `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/list_large_paths/select.py` and
  `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/list_large_paths/report.py`. The port
  reads every blob by its own size, so a pointer, at most 1024 bytes by the Git LFS specification,
  is never reported, whatever the size of its object.
- **A default size in the manifest.** The default of `--min-bytes` is 512 KiB, tcfd's value,
  compiled in. The owner proposed a key of the manifest's `[history]` table, beside its `base`, so a
  project states its own default.
- tcfd's `--min-lines`, a threshold on the lines of a text blob, is dropped by the same default D6;
  the owner named no use for it.

### Why it matters

In a project that stores large files in Git LFS, `list-large-paths` reports none of them, so a
branch that adds a large object to the LFS server reads as adding nothing large. A project whose
files are all larger or smaller than 512 KiB passes `--min-bytes` on every call.

### What would close it

The LFS section built in `list-large-paths`, with its threshold and its tests, or recorded as a
design not kept in `register@history@rejected` with its reason; and the manifest key built, its
grammar recorded where the manifest's built-in tables are decided, or recorded as not kept.
