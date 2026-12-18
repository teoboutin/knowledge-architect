# knowledge-architect-model

What knowledge-architect reads of a project: its manifest, the walk git supplies, the parse of each
document, the entity table over them, and what a reference resolves to. It runs phases 1 to 3 of the
checker, which say whether that model can be trusted.

A project that uses knowledge-architect names the package `knowledge-architect` alone, which depends
on this one, and never names this crate. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-model>.

## Who it serves

knowledge-architect serves one kind of project, a target project, which holds all of these, per
`goal@serves-one-kind-of-project`:

- the code it builds and ships is Rust, built by Cargo, apart from the code in another language that a platform it is built for requires;
- AI agents drive its development: its code, its documents, its entries and its reviews;
- its main branch has a linear history, with no merge commit;
- its owner has decided to use knowledge-architect;
- it takes knowledge-architect from a version knowledge-architect publishes, unless it is
  knowledge-architect's own repository.

It asks more of a target project than these conditions: among what it asks, the project is a git
repository, and its agents run under the `claude` harness. Nothing is guaranteed outside these
conditions, or where an ask is not followed.

## What a tool does with it

```rust,ignore
use knowledge_architect_model::{foundation, table, Manifest, Model};

let manifest = Manifest::find(std::env::current_dir()?.as_path())?;
let model = Model::build(&manifest, &[])?;
// Refuses a model phases 1 to 3 stop, naming the phase.
foundation::complete_working_tree(&manifest, &model)?;
let anchors = table::Anchors::of(&manifest, model.listing());
let entities = table::Entities::build(&model, &anchors);
```

- `Model::build`'s second argument names the directories whose string literals are data: a tool run
  over this repository hands them, and over any other project hands none.
- A manifest table belongs to an extension, so a tool over a project with one calls
  `extension::contribute` before `Model::build`, or the gate reports the table. The version a manifest
  pins is the binary's to refuse, not this library's.
- [`resolve`](https://docs.rs/knowledge-architect-model/latest/knowledge_architect_model/resolve/) says
  what a reference names, or why it names nothing, with the words of each cause and no finding attached.
- `table::FoundationKind` names the root's goal, principle and assumption registers.
  `table::Applicability::read` reads the `**Applies to:**` list of a principle or an assumption as
  every Component or a nonempty set of Components, or as the problems that leave it uncertain, each
  at its line. `table::reliance` reads the `**Relies on:**` list of a design head, a principle or an
  assumption the same way. The checker and the record search use these readings alone.
- `foundation::Gathered` reads what phases 1 to 3 and the resolver read: one survey and the two git batches.
- [`changelog`](https://docs.rs/knowledge-architect-model/latest/knowledge_architect_model/changelog/)
  parses a crate's changelog, renders the preamble the manifest determines and the assembled file of
  the whole project, and says which Components are changelog crates, read from each `Cargo.toml`
  where the manifest declares `[changelog]`. It raises no finding: a line it cannot read is recorded,
  for a check to judge.

## What it needs and guarantees

- **`git` on the path, and a project inside a git worktree**: the walk is git's listing.
- **Nothing about a project is compiled in**: every list comes from the project's
  `knowledge-architect.toml`, or, for the changelog crates, from the `Cargo.toml` of each Component
  it declares, per `principle@nothing-of-a-project-is-compiled-in`.
- **A phase stops the run**: the first of phases 1 to 3 that finds anything is the answer, since what
  a later one computes over an incomplete model is unreliable in both directions.
- **A model is built once and read**: a phase and the resolver spawn nothing and read no file. What
  they need from the tree is gathered first and handed in.

Why it is shaped this way is `register@model@design`.
