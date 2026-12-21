# Scratch directories

## A take makes one scratch directory per agent, named by the agent under the take's id `subject:scratch-per-agent-of-a-take`

One take is one batch, such as one review. The take id is its UTC time as
`YYYYMMDD-HHMMSS`, with `-2`, `-3` and so on for collisions. Reserve the id with
an exclusive regular file at `<common>/klarch/scratch/<take id>` where older
binaries create a directory. Otherwise two takes in the same second could each
create their own scratch directory and overwrite one shared take record.
Exclusively create `<pool>/scratch/<take id>/` and give each agent a directory
`<pool>/scratch/<take id>/<agent>/` holding one file, the
`Cargo.toml` of `design@worktree-pool@scratch-holds-a-workspace-of-its-own`. It refuses an agent
name given twice, and a name or a kind outside ASCII letters, digits, `-` and `_`, with exit 2,
writing nothing, so each is a directory name on every system the tools run on, and never `..`. The
take id reads in order in `list` and by eye; an id the caller passes costs the dispatcher a choice
and a refusal on a collision, and a counter tells nothing. The take's record,
`<common>/klarch/takes/<take id>`, a JSON object, holds its time, its agents and slots, and the
time its last lease ended, by a release or by the take itself where it failed after its first
write.

The scratch directories sit outside every slot, so the clean of a slot never reaches them. Naming
the scratch by the agent within a take tells whose report a directory holds with slots that stay
anonymous; the rival that names the slot by its agent for that keeps the costs of slots named by
axis: two sessions compete for one name, and every name ever used keeps a warm `target/` of its own.

## Each agent's scratch directory holds the `Cargo.toml` of a workspace of its own `subject:scratch-holds-a-workspace-of-its-own`

A take writes into each agent's scratch directory, as it creates it, a `Cargo.toml` that holds
`[workspace]` and `resolver = "2"` alone, which makes the directory the root of a workspace of its
own. A scratch directory lies inside the main checkout's directory, per
`design@worktree-pool@pool-location`, and Cargo searches the parent directories of a new package
for a workspace root: without the file, `cargo new` run in a scratch directory adds the package to
the main checkout's `[workspace] members`, and the next cargo command that resolves that workspace
writes the package into its `Cargo.lock`, an edit of the live tree its agent does not see, where
review guidance forbids a reviewer any edit of the live tree. With the file, Cargo adds the
package to the agent's file and keeps the lock file beside it. The test
`a_package_made_in_a_scratch_directory_leaves_the_main_workspace_unchanged` of
`path@worktree-pool@src/take.rs` takes the measurement again.

The `resolver` key keeps the feature resolution a package made today gets on its own: a virtual
workspace that names none defaults to resolver 1, under which a feature a build dependency enables
reaches the normal build too, and Cargo warns at each command. `"2"` is read by every cargo since
1.51; `"3"`, the default of edition 2024, adds only the choice of dependency versions by
`rust-version`, and a cargo older than 1.84, which a project's own `rust-toolchain.toml` can select
in a scratch directory, refuses to read it. The source is the section on resolver versions of
Cargo's reference page on the dependency resolver.

What an agent meets in its scratch directory: `cargo new <name>` works there, and `cargo init` in
the directory itself refuses, since it already holds a manifest; a cargo command that names a
package of the project, such as `cargo klarch`, refuses there, exit 101, the package not found in
the scratch workspace, where without the file the same command builds and runs the main checkout's code
against the main checkout rather than the commit the agent's slot holds. Such a command runs in the
agent's slot.

The nearest rival, one such file at `<pool>/scratch/`, would keep every package made in a scratch
directory out of the main checkout's workspace with one file written once. It loses because Cargo
writes each package made under it into that file's `members`, as `<take id>/<agent>/<name>`, and
once `prune` deletes a take directory listed there, every cargo command under any other take fails,
exit 101, a member's manifest missing. Measured with cargo 1.98.0, in a directory outside any
workspace:

```sh
mkdir -p r/t1/a r/t2/b && printf '[workspace]\nresolver = "2"\n' > r/Cargo.toml
(cd r/t1/a && cargo new -q --vcs none p) && (cd r/t2/b && cargo new -q --vcs none q)
rm -r r/t1 && (cd r/t2/b/q && cargo build)    # exit 101: failed to load manifest for member r/t1/a/p
```

- `relies-on` `design@worktree-pool@pool-location`

## No verb but `prune` deletes a scratch directory `subject:take-deletes-no-scratch`

Another session can take the same slot immediately after release.
Keep scratch separate from checkout reuse. Managed workers preserve
reports and selected files through execution, but a manual caller can
still have its only copy in scratch. Releasing a checkout gives no
indication that the caller has collected those files.

## A take makes the scratch directories under the pool and prints them, and its caller names no path `subject:scratch-in-command`

A take creates every scratch directory of its batch under `<pool>/scratch/` and prints
each beside its slot, so the caller chooses and passes no path, and every take's reports sit in one
place, where they are found later. The nearest rival, a root the caller names, `take --scratch
<root>`, costs the dispatcher a path to choose at each batch and spreads the reports over as many
places as callers chose.
