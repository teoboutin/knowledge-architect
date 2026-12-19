# knowledge-architect-testing

What an extension's tests need to run the checks over a mock project, as the binary runs them. A
project with no extension never names this crate.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@development-scope` for the
conditions of the development workflow.

## What an adopter does

A project that writes an extension adds, beside its dependency on `knowledge-architect`:

```toml
[dev-dependencies]
knowledge-architect-testing = "=<the version it pins>"
```

Its test then configures its extensions, gathers the inputs, and runs the phases with `foundation`
and `run_with`, over a mock project it keeps in its own tree. The crate documentation, at
<https://docs.rs/knowledge-architect-testing>, holds the example, what a mock plants and what a test pins.

Why it is shaped this way is `register@testing@design`, and what stands open is `register@testing@issue`.
