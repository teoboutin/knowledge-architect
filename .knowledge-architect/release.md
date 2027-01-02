# Release

Before adding a published crate, use the project handbook reference
on adding a published crate. It covers the dependencies, package contents
and release inventories to check before integration.

Read this procedure when the owner asks to release knowledge-architect. Also use the
placeholder section after a merge adds a published crate or removes one whose only
version is its placeholder. Tell the owner as soon as the merge lands.

Publish from main after review and merge, on the owner's word. A later commit can
repair a merge. A real version on crates.io can only be yanked. See
`design@knowledge-architect@publish-after-merge`. Every published crate shares one
version under `design@knowledge-architect@version-lockstep`. Get the set and each
crate's actual directory from the workspace, including nested ones. The maintenance
tool xtask is private.

```sh
cargo metadata --no-deps --format-version 1 --locked |
  jq -r '.packages[] | select(.publish != []) | [.name, .manifest_path] | @tsv'
```

## The release branch

Use a separate branch `release-<version>` under this project's Git rules. For code repairs,
use Implementation and the repository guide.

1. Choose the version under `design@knowledge-architect@versioning-policy`. Update
   `[workspace.package] version`, every exact inter-crate pin `version = "=<version>"`
   and Cargo.lock (run Cargo without `--locked` to refresh it). Check all remaining matches of
   `git grep -nF '<previous version>'`. Keep historical statements, released entries
   and unrelated example versions intact.
2. Each branch wrote its own entries. For each
   published crate move all entries under `## Next release` into `## <version>`.
   Keep the empty Next release section above it. Never add an empty version section.
   Run `cargo klarch generate` to regenerate the root CHANGELOG.md. The highest bump
   class across all crates determines the version, a patch at least. Check it with
   `cargo klarch check`, which does not notice a skipped patch number.
3. Run `cargo klarch check`. Commit
   before packaging because Cargo expects a clean tree. Push the branch. Open the
   pull request when ready under the project's Git rules.
4. Read the shared text that a consumer receives, meaning the introduction, guidance,
   worker instructions, review standards and scaffolding. Include strings built in Rust.
   Inspect the generated results with the pinned CLI in a disposable project without this
   repository's additions. Look for missing reasons, as explained in
   `design@knowledge@adopter-context`. The command of step 6 finds the citations of our record
   in `klarch` alone. Look for them yourself in the help and messages of `gates` and `testing`.
   Read the known gaps with
   `cargo klarch show 'register@*@design' --tag implementation-gap`. Check that
   the shared text and the changelogs promise nothing these passages say is
   missing. A gap alone does not hold a release.
5. Check every handoff. Compare methods and commands with `AGENTS.md`, `cargo klarch --help`
   and each command's help. Check crate names against the workspace inventory. Every required
   project document must have a creation route through setup or the supplied guidance.
   Require no local project addition or installed native skill for a shared operation.
6. Run the comparisons that need no judgement, from the committed branch. It takes about a minute
   and publishes nothing.

   ```sh
   cargo x release-checks
   ```

   It prints a line for each difference and exits 1 if there is one. Exit 2 means that something
   could not be compared, for example because crates.io did not answer. Run it again then.

   | It reports | Do |
   | --- | --- |
   | `klarch` ships a citation of our record | Write the reason there in words. An example uses a placeholder or a component we do not have. clap puts a `///` comment on an argument into the program, so use `//` for a citation. |
   | A package lacks a file or has another one | Repair `include` in the Cargo.toml of the crate, under `design@knowledge-architect@package-include-whitelist`, and tell the owner about an extra file |
   | A version is already on crates.io | The version is used up. Go back to step 1. |
   | crates.io has no such crate | Its placeholder is missing. Tell the owner to complete the placeholder procedure before step 11. |
   | Another owner, or a token is accepted | Tell the owner. Only they can change it. |
7. Read the CRATES-IO.md of each crate against what the crate does today. No tool compares them.
8. Require `cargo publish --workspace --dry-run` to pass, skipping xtask and placing
   each dependency before its consumers. When repeating the dry run for
   changed sources at the same version, use a fresh CARGO_TARGET_DIR for
   packaging. A repeat at integration picked up an earlier local package of
   the same version and failed to find a method in the new source. A test compares
   the list of crates in `path@knowledge-architect@.github/workflows/release.yml` and its order with
   the workspace. A warning about an ignored test is expected for integration
   tests excluded by the whitelist. Check names against
   `git ls-files ':(glob)crates/**/tests/*.rs'`.
9. Read `design@knowledge-architect@dev-builds-optimise-only-dependencies` whole. The owner asked to
   measure again at a release whether our own crates should be optimised in
   development. Follow its last section, with the current
   profile and with workspace crates at level 1. If its two conditions hold, change
   the profile under design guidance. Revisit known risks whose assessment depends on
   a release and record any change at the relevant subject. Open no branch between merge and tag.

   Run `cargo --locked x gates --merge-ready`, push and follow Contribute for
   the merge. No pull request runs macOS, so start a run of the three systems on the
   pushed branch and read each job before merging, while a repair can still go on the
   branch. See `design@knowledge-architect@blocking-jobs`.

   ```sh
   gh workflow run cache.yml --ref <release branch>
   gh run list --workflow cache.yml --branch <release branch> --limit 1 --json databaseId,headSha
   gh api repos/{owner}/{repo}/actions/runs/<run id>/jobs --jq '.jobs[] | [.name, .status, .conclusion, .runner_name] | @tsv'
   ```

   Read the jobs, since the run also says `failure` when one never got a machine. That
   job is `cancelled` with no runner name. Start it again later with `gh run rerun <run id> --failed`,
   or tell the owner that macOS is still unchecked and go on. A release does not wait for macOS. The release runs it once more after the tag.

   Also review changelogs over the separate full range from the previous
   release tag to the exact head at dispatch. Set the comparison baseline to
   `v<previous>`. Name .knowledge-architect/changelog.md, all its predicates and
   the exact range in the reader's assignment. When the
   net diff omits necessary evidence, obtain the requested patches and have an
   independent reader check them before treating the gap as closed. Check coverage, class, category and owning crate for every
   change under `design@knowledge-architect@changelog-entries`.
   Divide predicates or subranges among independent readers as useful. Give at least
   one reader the whole range to judge net effects under
   `design@knowledge-architect@changelog-entries`. Follow review guidance for repairs
   and rerun each affected check of steps 2 and 4 through 8 on the repaired head.
## Merge, then publish

10. Record the reviewed head from `git rev-parse HEAD` in the conversation before
    merging under the project's Git rules. Branch deletion can remove the last ref
    naming it.
11. Confirm a clean checkout on main. Check each new crate has its placeholder.
    Ask the owner to confirm each trusted publisher configuration since only a
    logged-in request can see it. Step 6 reports a crate that still accepts a token, and
    cannot say which publisher is configured. See
    `design@knowledge-architect@new-crate-placeholder`.

    Substitute the actual main checkout and recorded commit below. Run the first two
    commands and stop on failure. Give the last two to the owner. Run those yourself
    only when the owner asks. See `design@knowledge-architect@publish-after-merge`.
    Pushing the tag starts the release workflow.

    ```sh
    git -C <main checkout> pull --ff-only
    test "$(git -C <main checkout> rev-parse HEAD^{tree})" = "$(git -C <main checkout> rev-parse <reviewed commit>^{tree})"
    git -C <main checkout> tag -a v<version> -m "Release <version>"
    git -C <main checkout> push origin v<version>
    ```

    Once the push has run, run `git ls-remote origin refs/tags/v<version>`, and go on
    only when it prints the tag's line. An absent tag also yields exit 0.
12. **The owner's approval.** The workflow's `verify` job checks that the tag names a commit on
    main and the version every crate carries, and its `gates` job runs the gates on Linux and Windows
    at the tagged commit. Its `publish` job waits for both, then for the approval of the
    environment `release`, which is the owner's word to publish. The job `macos` holds nothing. Tell
    the owner before they approve whether it passed, failed, is still waiting or never got a machine.
    Do not wait for it. Give the owner the run's address,
    `gh run list --workflow release.yml --branch v<version> --limit 1 --json url,databaseId`. With
    it, give the owner the published crates whose CHANGELOG.md holds no section `## <version>`. The
    release gives them a version with no change their consumers plan for, the cost
    `design@knowledge-architect@version-lockstep` accepts. A crate with no entry in a version has no
    section for it, per `design@model@absent-version-section`.

    ```sh
    cargo metadata --no-deps --format-version 1 --locked |
      jq -r '.packages[] | select(.publish != []) | .manifest_path' |
      while IFS= read -r manifest; do
        dir=$(dirname "$manifest")
        grep -qxF '## <version>' "$dir/CHANGELOG.md" || echo "$dir"
      done
    ```

    Never approve a deployment even when `gh` allows it. Only the owner approves. Then follow the
    run with `gh run watch <run id>`. Once its `publish` job has passed, run `cargo x release-checks` again. It must now report
    the version of every crate as already on crates.io. The publish credential is a token crates.io issues
    to the run, so nobody logs in to crates.io
    to publish a real version.

## A new crate's placeholder

A crate crates.io does not hold yet takes a placeholder version, which holds its name until the
release workflow publishes its real version, per `design@knowledge-architect@new-crate-placeholder`. After the merge of the branch
that adds a published crate, the owner, never the agent, publishes its placeholder with an API token.
They have a script of their own for it. These commands do the same without it,
from a scratch directory outside every repository, `<directory>` being the crate's directory under
crates/, including any intermediate directories.

```sh
cargo new --lib --vcs none <crate> && cd <crate>
: > src/lib.rs
printf '%s\n' "# <crate>" "" "A placeholder that holds this name for the crate developed in https://github.com/teoboutin/knowledge-architect/tree/main/crates/<directory>. Its first real version is published by the next release of knowledge-architect." > README.md
# In Cargo.toml: version = "0.0.0", license = "MIT OR Apache-2.0", readme = "README.md",
# repository = "https://github.com/teoboutin/knowledge-architect", and
# description = "Placeholder of a crate of knowledge-architect, published at its next release"
cargo publish
```

Then, in the crate's settings on crates.io, the owner adds its trusted publisher, this repository,
the workflow file release.yml and the environment `release`, and turns on "Require trusted
publishing for all new versions". crates.io limits how many new crates one account publishes in a
short time, per `grounding@knowledge-architect@publish-limits`. On HTTP 429 the owner waits until the stated retry time before trying again.

After the merge of a branch that removes a crate whose only version on crates.io is its placeholder,
the owner removes it from their script and deletes that crate on crates.io. crates.io allows this while the crate has one owner, few
downloads and no dependents, per `grounding@knowledge-architect@crate-removal`.

## When the publish fails

The `publish` job uploads the crates one by one, in the order of its list in
`path@knowledge-architect@.github/workflows/release.yml`, and skips a crate whose version crates.io
already holds. A crate it uploaded stays published.

Confirm what reached crates.io before deciding how to recover. Resolve uncertain
results with the owner before any tag deletion.

- If a gate failed at the tag, find the cause before you delete a tag. If it strikes at random, the last release has
  it too and it costs a user no more than running the command again, tell the owner this and ask whether to
  run the failed jobs again. If they agree, run `gh run rerun <run id> --failed`. GitHub may refuse while `macos`
  is unfinished, see the last point. The owner still approves the publication. Open an issue for the cause. If they
  decline or it fails again, go on with the next point.
- If nothing was uploaded, including when verification or gates failed or the owner
  declined approval, give the owner `git push origin :refs/tags/v<version>` to
  delete the remote tag. Run it yourself only on explicit request. Confirm
  `git ls-remote origin refs/tags/v<version>` succeeds and prints nothing before
  running `git tag -d v<version>`. Repair on a branch, repeat the affected steps
  named in step 9 and resume at step 9 with the same version.
- If any crates were uploaded, keep the tag. GitHub may refuse to rerun while the `macos` job is unfinished. Wait for it or, if it has no
  machine, cancel the run with `gh run cancel <run id>`. Run `gh run rerun <run id> --failed`
  for that tag. It skips what is already published. Only the
  owner grants any renewed approval. If a repair needs code changes, retain the
  uploaded versions and use the next patch version for every published crate under
  `design@knowledge-architect@version-lockstep`. Only consider yanking a broken
  version and leave that decision to the owner.
