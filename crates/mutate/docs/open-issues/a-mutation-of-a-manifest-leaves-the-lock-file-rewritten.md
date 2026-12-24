---
kind: defect
---
# A mutation of a build file has effects the tool does not undo or explain

`mutate run` restores the file it changed and nothing else. A few files influence more than their own content, and the author learns of it
late or not at all.

| File | What can happen |
| --- | --- |
| `Cargo.toml` | With another dependency, the build rewrites `Cargo.lock`, which stays changed after the run. A reviewer and a session met it in another project and restored it by hand. We saw it here too on 24 December 2026. |
| .cargo/config.toml | Cargo also reads the one of an enclosing checkout, as with our own worktrees. A setting you remove can still be in effect. |
| Source of the tool that runs the mutation | `cargo x mutate restore` cannot build if the mutation broke it. A reviewer provoked that. `path@xtask@README.md` explains how to keep a copy of the program. |

Passing `--locked` to the command does not help. Cargo then fails over the changed lock file, and the mutation reads as `caught`.

## Leads

- Compare the files that Git tracks before and after the command, and name those that differ. That covers every file a command writes. It must
  not restore them, since it cannot know whether someone else wrote them.
- For `Cargo.toml` the owner would consider, "in the long term", that `mutate` "detect it and refuse with an error message that explains the problem, and tells how to run it
  safely, plus a special mandatory flag to accept running on a cargo.toml". A flag can become a habit, and accepting it does not
  make the run safe.
- The owner also asked whether there is "really a need to even mutate .cargo/config.toml". We found one useful case in two.

If the tool explains these, the advice in the implementation method can become shorter.
