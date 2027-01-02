---
kind: opportunity
---
# A caller of our crates that forgets to configure the manifest can get a false pass

The functions of `check` and `query`, and `new_component`, expect a manifest that `extension::configure` has examined. Their documentation says so, and nothing
enforces it. In November 2026 a reviewer called `commands::check` directly on a project with an unknown table in its manifest. It passed, where `klarch check`
reported the table. With `CheckMode::Staged` it did not pass, since that mode configures its own copy.

## Who can meet it

`cli::run` configures for every command, so `klarch` and the programs of extensions do not meet this.

## Lead

A type that only `configure` can
return would rule it out. What that does to the public `Manifest` is not established. `design@query@a-function-takes-a-configured-manifest`
kept the plain manifest for that reason.
