# The command line

The tool's own call of a check that a clap declaration makes is reached by no test that passes the
value through the binary, so it is tested in process, or through a path the declaration does not
see, such as a name taken from PATH.

`path@testing@tests/extension_api.rs` uses the public paths alone, and a new public item is added
to the list of `path@cli@tests/public_paths.rs`.

Before adding a test that runs the binary, read `design@testing@binary-tests-in-testing` whole.
