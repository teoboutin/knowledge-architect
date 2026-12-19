---
kind: design
---
# A one-time technical setup that every target project would gain from has no worked-out place from which a project gets it

## Summary

Follow the next cross-project technical practice through setup, pin upgrades and prerequisites before settling delivery.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

A technical practice can be set up once in a project, such as a development dependency with a lint
that requires it, and would serve every target project. Nothing works out where a project gets one:
where an agent meets it at the moment its problem appears.

## Details

### What

The instance: this repository's tests hold their scratch directories in guards of the `tempfile`
crate, per `design@knowledge-architect@scratch-removed-by-a-guard`, and a `disallowed-methods` row of
`path@knowledge-architect@clippy.toml` refuses `std::env::temp_dir`. The problem it answers, test runs that fill the temporary directory, was met
in this repository's sessions before the practice was found, and nothing in the installed text
names it.

The owner reported a hedged wish: that this project kind of delivers such generalisable solutions, so
that the owner's projects that use knowledge-architect inherit them. The owner reported also that no
place for such information is properly worked out right now; that the setup skill is maybe one, but
is not really where the owner expects it to be read when needed; and that an open issue could maybe
keep the question for now.

An installed skill serves one activity, per decision “one-skill-per-activity”. A setup done
once belongs to no change of code, the activity of the development skill; it is an act of the setup,
whose skill an agent reads at the adoption and at each move of the pin, where the problem the setup
answers is not met. So the setup skill stays open as a place, and what it lacks is the moment.

What exists, each of which carries one practice to a project at another moment. The recorded precedent
of a one-time setting is decision “harness-shell-fails-on-a-pipe”, which uses two of them:
the setup skill writes the setting at a setup, and a Migration entry tells existing projects to add
it. It is carried to a project whether or not that project has met the problem, which is what an
instance of this entry could do too; it does not answer how a session finds the practice when the
problem appears, since neither is read then.

- the section skill “knowledge-architect-setup / rust-project”, which asks lints, the documentation
  ones per decision “documentation-lints-asked-where-the-review-relies”, and is read at a setup;
- the files `klarch init --rust` writes, per `design@create@rust-scaffold`, into a project
  with no `Cargo.toml` alone;
- the Migration entries of each published crate's changelog, per
  `design@knowledge-architect@changelog-entries`, read through `klarch changelog` when a pin moves,
  for what a project must change.

What is missing: the place where an agent meets a practice when the problem it answers appears.
Which practices are asked is `former principle ask-by-reliance`'s: a practice that the
installed text or a tool relies on, every other one offered. A lead:
decision “the-workflow-teaches-no-rust-basics” keeps instructions on the language's
basics out of the installed text, and admits a mechanical gate on idiom once knowledge-architect's
owner takes it in.

A later instance: the work that had the gates run on Windows and macOS carried two practices to a project, a gate that
runs clippy for another system and the alias `cargo x` in the release profile. A project meets the gate in
`path@gates@README.md`, in the documentation of `cross_clippy` and in the changelog, so it finds it where it
looks for a gate, and not when code for another system first fails; it meets the alias in the snippet that
`klarch init --rust` writes, in the setup skill and in a Migration entry. The work weighed a sentence on the
gate in the setup skill and wrote none, on `former goal only-needed-instructions`.

A third instance: the dev profile, in two halves that meet the question differently. The
dependencies at opt-level 1, decision “shipped-dev-profile”, answer no problem met later,
since their one cost, the clean build, does not grow with the project's code: they are carried by
the precedent's places alone, the workspace's Cargo.toml that `klarch init --rust` writes, the setup
skill's section for a Rust project, and a changelog entry for a project set up before it. The
workspace's own crates at opt-level 1, decision “workspace-opt-level-measured”, answer a
question whose answer moves as the project grows, and that half has a moment: every pin move
re-takes the measurement, per decision “workspace-opt-recheck”, in the section "Moving
the pin" of the setup skill. The pin move serves a choice that a measurement decides at any time; it
does not answer the moment this entry asks for, a practice whose problem appears during work. That
occasion also depends on knowledge-architect publishing new versions: an occasion for the re-check
that does not depend on them is still missing.

A fourth instance, which has its moment: the line `CLAUDE.local.md` in `.gitignore`, which every
project serving the `claude` harness owes, per `design@check@local-file-ignored`. A checker
finding names the repair at the moment the problem is met, in any session that runs the check
before the file is ignored, and `klarch init` writes the line, with a Migration entry for a project
set up before it. A practice a checker rule can require is carried that way; the question stays open
for a practice no checker rule delivers, as each instance above.

Suspected mechanism: the places that carry a practice are tied to an activity, a setup, a pin move or
a change of code, and the problem a one-time setup answers is met during any of them.

### Why it matters

`former goal generic-tools-and-procedures-are-shipped` ships the generic part of a tool once
knowledge-architect's owner takes it in. With no place to ship it from, each project meets the same
problem and solves it on its own, or not at all. The place may be an installed instruction, which
`former goal only-needed-instructions` weighs.

### What would close it

A design discussion under skill “knowledge-architect-design” that argues the place, or argues that
no place is owed, and the first instance carried through what it decides.

### Re-entry point

The discussion of the next practice of this kind, a one-time technical setup that a session or the
owner proposes for more than one project.
