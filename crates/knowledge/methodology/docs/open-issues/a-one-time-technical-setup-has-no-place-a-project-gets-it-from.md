---
kind: question
---
# A one-time technical setup that every target project would gain from has no worked-out place from which a project gets it

Some technical practices are set up once in a project and would serve every project. A project should meet one when
the problem it solves appears, and nothing works out how. Each project then meets the same problem and solves it on its own, or not at all.

The first example is ours. Our tests hold their scratch directories in guards of the `tempfile`
crate, per `design@knowledge-architect@scratch-removed-by-a-guard`, and a `disallowed-methods` row of
`path@knowledge-architect@clippy.toml` refuses `std::env::temp_dir`. Test runs had filled the temporary directory
in several sessions before we found this. Nothing we ship names it.

The owner would somewhat like this project to deliver such solutions, so that their other projects inherit them. They
said that no place for them is worked out. Setup is maybe one, but they do not really expect it to be read when the
problem appears. They suggested keeping the question in an issue for now.

## What carries a practice today

| Place | When a project meets it |
| --- | --- |
| The page references/setup/tools.md | At adoption, or when someone whose command does not start or whose tests feel slow recognises it in the list |
| The files `klarch init` writes, per `design@cli@rust-scaffold` | When a Rust project is created |
| A changelog entry, per `design@knowledge-architect@changelog-entries` | When its pin moves |
| A finding of `check` that names the repair, as for the ignore rules of `design@check@files-of-one-machine-stay-out-of-commits` | When the problem is there, in any session that runs the check |

Only the last one comes at the right moment, and it needs a practice that a rule can require.
`design@knowledge-architect@ask-a-project-only-what-we-rely-on` says which practices we ask for. The others we only offer.
The old instructions also left out the basics of Rust, and admitted a gate on idiom once the owner took it in. No design holds that today.

Two more examples show what is missing.

- **Clippy for another system.** A project finds the gate `cross_clippy` in `path@gates@README.md` when it looks for a gate, and not
  when its code first fails to compile on Windows. We considered a sentence in the setup text and wrote none, since setup should hold only what is needed.
- **How far to optimise a project's own crates.** The answer changes as the project grows. Version 0.12 asked for the
  measurement at each move of the pin, which tied it to our releases. Now the page on the tools suggests it when the tests feel
  slow. Since 25 December 2026 the list in AGENTS.md names slow tests as an occasion to open it. Nobody has seen yet whether that suffices.

## What to decide

Which place serves a practice that no rule of `check` can require, or whether we owe none. An instruction that every
session reads has a cost for all of them. Take up the question with the next practice that a session or the owner proposes for more
than one project, and carry one of the examples above through the answer.
