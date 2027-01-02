# knowledge-architect-testing

What an extension's tests need to run the checks over a mock project, as the binary runs them. A
project with no extension never names this crate.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@built-for-rust-projects-developed-by-agents` for the
conditions of the development workflow.

## What an adopter does

A project that writes an extension adds, beside its dependency on `knowledge-architect`:

```toml
[dev-dependencies]
knowledge-architect-testing = "=<the version it pins>"
```

Its tests then run the checker over a mock, a small project that it keeps in its own tree. The crate documentation, at
<https://docs.rs/knowledge-architect-testing>, has an example to copy, the four files a mock needs, and
how to write a test that still passes after an upgrade.

The rest of this directory is never published. It holds the tests of knowledge-architect that need a whole
project, and the mock projects they use. To add one, start at `design@testing@where-a-new-test-goes`.

The reasons are in `register@testing@design`, and what is still open in `register@testing@issue`.
