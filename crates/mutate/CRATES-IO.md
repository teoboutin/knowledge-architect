# knowledge-architect-mutate

Would a test notice this mistake? This library applies one change that you write to one file, runs a command such as a test, tells you what
happened and puts the file back. It is made for a file with uncommitted work in it.

It provides the arguments and the two commands, `run` and `restore`, for a program of your own, such as a crate named xtask that is started as `cargo x mutate`.
To use it without writing a program, install the crate `knowledge-architect` and call `klarch mutate`.

## Documentation

- The library API: [docs.rs](https://docs.rs/knowledge-architect-mutate).
- How to use it: [the README in the repository](https://github.com/teoboutin/knowledge-architect/blob/main/crates/mutate/README.md).
- The project: [the repository](https://github.com/teoboutin/knowledge-architect).
