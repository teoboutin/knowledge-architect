---
kind: opportunity
---
# `list-large-paths` reads no Git LFS pointer, and its default size is not configurable in the manifest

The command was ported from `tcfd`, which reads these pointers. We counted no run of ours in December 2026, per
`design@history@changing-past-commits`.

- **Git LFS.** We measure a pointer by its own size, at most 1024 bytes by the specification of Git LFS. A branch that adds a large object to the LFS
  server therefore reads as adding nothing large. `tcfd` reads the size that the pointer states. It compares it with a
  threshold of its own, `--min-lfs-bytes`, and has a section for these objects, which says whether each is still in HEAD and counts the
  pointers below the threshold. The owner would keep that support.
- **The default size.** `--min-bytes` starts at 512 KiB, the value of `tcfd`. A project whose files are all larger or all smaller
  passes the option on every call. A key in the `[history]` table of the manifest could hold its own default.

`tcfd` also has `--min-lines`, for the lines of a text file. The owner named no use for it, and it is not built.

The original is in tools/triocfd-cli/src/triocfd_cli/list_large_paths/ of the triocfd repository, in select.py and report.py.

## Leads

- On 31 December 2026 the owner said that they expect projects that commit larger files on purpose, and would want to control how much gets
  committed. A gate that calls this command would need the opposite exit code, per `design@cli@exit-code-ladder`, and a way to
  accept the files that are meant to be there.
- A path is `alive` when HEAD holds any file there. A large version that a smaller one replaced is therefore reported as alive, although
  only the history holds it, and `prune-dead-paths` does not remove it, per `design@history@what-a-prune-removes`.
  To remove such a version, the prune would have to select by path and content, and say for each commit which version stands in. The Git library can write that. The check before the
  branch moves compares paths alone, so it would let a wrong version pass and has to change too.
