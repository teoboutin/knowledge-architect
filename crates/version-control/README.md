# Version control

What do our Git tools need to know together? This component holds shared
knowledge and has no Rust crate.

- **How does Git behave?** Start from `register@version-control@grounding`.
- **What problem do several of these tools face?** Start from
  `register@version-control@design`.

| Component | What it holds |
| --- | --- |
| `git` | How our tools call Git, and the operations they share |
| `history` | The commands that inspect and rewrite a branch |
| `worktree-pool` | Feature worktrees, and the slots that agents lease |
