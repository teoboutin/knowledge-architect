I found one test this diff leaves failing, three behaviour defects and two smaller problems. The core design holds up. I built and ran nothing: launching the existing `klarch` binary in a scratch directory needed a permission I didn't have. These findings come from reading the code, so the reproductions are untested.

## Findings

**1. An existing test now fails (`crates/testing/tests/binary.rs:2245`)**
- **Cause:** the test requires the exact output line `gdd  location  game-design`. `GAME_MANIFEST` now gives that location a description, so `anchors` prints `gdd  location  game-design  — Test gdd records`.
- **Reproduce:** run `a_declared_directory_register_places_one_anchor_per_entry_carrying_its_registers`.
- **Fix:** update the expected line. That would also be the only direct check of a location description in `anchors`.

**2. The old `init --component` syntax can create a project in the wrong directory (`crates/cli/src/cli/mod.rs:322`)**
- **Cause:** `--component` now takes two values, and `PATH` defaults to `.`.
- **Reproduce:** in an empty directory or inside a Git worktree, run `klarch init --component svc proj`. `proj` becomes the description of `svc`, and the project is written to the current directory.
- **Significance:** an old command or script writes to the wrong place with no error. `init proj --component svc` does fail safely.
- **Gap:** no test covers the old form. Refusing an omitted `PATH` when `--component` is present would close this.

**3. The suggested fix for a missing location description can break the manifest (`crates/check/src/check/generated/finding.rs:89`)**
- **Cause:** the message inserts the location name without TOML quoting, but names may contain dots.
- **Reproduce:** declare `[locations."a.b"]` without a description. The check says to add it under `[locations.a.b]`, which is a different, nested table. Following that advice makes the manifest fail to parse, because location `a` has no `path` and an unknown key `b`.
- **Fix:** `keyed_table` in the model's `toml_key.rs` exists for this, but it is `pub(crate)`, so it needs exposing.

**4. Handbook adoption reports success on a project that then fails its check (`crates/create/src/setup/adopt.rs:70`)**
- **Cause:** adoption looks only at manifest complaints, and missing descriptions are not among them.
- **Reproduce:** take a pre-handbook project with `components = ["svc"]` and run `setup --handbook --apply`. It exits 0 and writes `svc  svc  — ` into `AGENTS.md`. The next `check` reports the missing description, and once that is added `AGENTS.md` must be regenerated.
- **Significance:** this is the main upgrade path, and the preview doesn't warn about it.
- **Gap:** the fixture in `crates/cli/tests/setup.rs:15` has `components = []`, so no adoption test covers it.

**5. Minor: `new-component` rejects a component layout that parsing accepts (`crates/create/src/command.rs:886`)**
- **Cause:** components can now be tables, so `[[project.components]]` should parse and pass the check. `with_component` accepts only an inline array.
- **Result:** it refuses with "holds no `[project] components` array". Nothing is written, but the message is misleading.

**6. Minor: a misspelt component key gives an unhelpful error (`crates/model/src/manifest.rs:166`)**
- **Cause:** with `descripton = "…"`, the untagged enum reports only "data did not match any variant of untagged enum ComponentInput". It names neither the key nor the accepted form.
- **Significance:** people will be writing these rows by hand during migration, so this typo is likely.

## What held up
- **Old manifests:** bare paths and undescribed locations still parse. The description check covers the working tree and the index, not committed trees. `commits` therefore won't catch a new commit that lacks descriptions, which matches how generated files are already treated.
- **Migration findings:** bare, blank and missing descriptions are reported together, and a test covers this.
- **Containment:** parents print before children whatever the declaration order, and undeclared intermediate directories are skipped. I found no way for duplicate or root-path rows to cause a loop or panic.
- **Creation:** `init` and `new-component` reject blank or multi-line descriptions before writing anything.

## Remaining test gaps
- `AGENTS.md` is never checked for its locations section.
- `new-component` is not tested on a manifest that still has bare rows. By my reading it adds the new component, then exits 1 because of the old ones.
- No test shows a commit with bare rows passing `commits` while the same tree fails `check`.
- `generate` is not tested with an invalid description. A newline in one can close the map's code fence early and spill text into `AGENTS.md`. `check` still reports the description.
