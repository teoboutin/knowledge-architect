//! The tests that read this repository's GitHub workflow files, under
//! `path@knowledge-architect@.github/workflows/`: what each workflow runs, on which systems, and
//! what blocks a merge or a publish. One test per workflow compares that file whole, comments and
//! blank lines excepted, through `lines`; `no_workflow_but_ci_names_a_job_check` reads the job keys
//! of every file of the directory, through `jobs`.

// This target links no library of its package, so it reads the variable itself.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// The lines of a workflow, without its blank ones and its comments. YAML reads ` #` in a plain
/// scalar as the start of a comment too, which CI does not run, and no scalar of these files holds
/// one.
fn lines(workflow: &str) -> Vec<&str> {
    workflow
        .lines()
        .map(|l| l.split(" #").next().unwrap_or(l).trim_end())
        .filter(|l| !l.is_empty() && !l.trim_start().starts_with('#'))
        .collect()
}

/// The claims: the job `check`, the one context the ruleset requires, runs CI's gates command
/// itself on Linux alone, on the pull request's head with its history, under a timeout, with its
/// artifact on a failure, and calls no reusable workflow, whose job GitHub would report under a
/// composed name, per `design@knowledge-architect@one-required-context`; a pull request alone starts
/// the workflow, on the default activity types, and no job holds a condition on the draft flag, per
/// `design@knowledge-architect@ci-trigger-shape`; and the gates command is `gates.yml`'s, with the
/// `flags` of `platforms.yml` substituted for its input. The whole file but its comments is compared,
/// since a line added beside those, in any spelling YAML takes, can add a system, let a failure pass
/// or leave a step out; a change of the workflow is made here too. The command holds `--ci`, so a
/// test that needs a tool a machine may lack fails there without it, per
/// `design@gates@ci-flag-for-ci-only-requirements`. Mutations checked, each caught:
/// `runs-on: ubuntu-latest` turned into `runs-on: ${{ matrix.os }}` under a matrix of
/// `[ubuntu-latest, windows-latest]`; `--fail-fast` removed from the command of `gates.yml`;
/// `"continue-on-error": true` added to the job; `shell: bash -c "exit 0" {0}` added to the gates
/// step; `--ci` made a comment of the command, ` # --ci`; `if: ${{ !github.event.pull_request.draft }}`
/// added to the job; `types: [opened, synchronize, reopened, ready_for_review]` added under
/// `pull_request`.
#[test]
fn ci_runs_the_gates_on_linux_in_the_one_required_job() {
    let workflow = include_str!("../../../.github/workflows/ci.yml");
    let expected = "\
name: ci
on:
  pull_request:
permissions:
  contents: read
concurrency:
  group: ci-${{ github.event.pull_request.number }}
  cancel-in-progress: true
jobs:
  check:
    runs-on: ubuntu-latest
    timeout-minutes: 30
    defaults:
      run:
        shell: bash
    steps:
      - uses: actions/checkout@v5
        with:
          ref: ${{ github.event.pull_request.head.sha }}
          fetch-depth: 0
      - name: toolchains
        run: |
          cargo --version
          rustc -vV
      - uses: Swatinem/rust-cache@6323deb102c322ba6fcbdcafc7e3dddab59af2b6
      - name: gates
        run: cargo --locked x gates --locked --fail-fast --require-rebased --full --ci
      - name: gate logs
        if: failure()
        uses: actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a
        with:
          name: gate-logs-ubuntu-latest
          path: target/gates/
";
    assert_eq!(lines(workflow), lines(expected));

    let ci = gates_command(workflow);
    let called = gates_command(include_str!("../../../.github/workflows/gates.yml"));
    let flags = value(
        include_str!("../../../.github/workflows/platforms.yml"),
        "flags:",
    );
    assert_eq!(ci, called.replace("${{ inputs.flags }}", flags));
}

/// The command of a workflow's step `gates`: the value of the one `run:` line that runs
/// `cargo --locked x gates`.
fn gates_command(workflow: &str) -> String {
    let runs: Vec<&str> = lines(workflow)
        .into_iter()
        .filter_map(|l| l.trim_start().strip_prefix("run: "))
        .filter(|r| r.starts_with("cargo --locked x gates"))
        .collect();
    assert_eq!(runs.len(), 1, "{runs:?}");
    runs[0].to_string()
}

/// The value of the one line of a workflow whose key, trimmed, is `key`.
fn value<'a>(workflow: &'a str, key: &str) -> &'a str {
    let values: Vec<&str> = lines(workflow)
        .into_iter()
        .filter_map(|l| l.trim_start().strip_prefix(key))
        .map(str::trim)
        .collect();
    assert_eq!(values.len(), 1, "{key} {values:?}");
    values[0]
}

/// The claims: `gates.yml` starts on a call alone, and one matrix job runs CI's gates command on
/// each system of its input `systems`, at the commit of its input `ref` with its history, under a
/// timeout, with one artifact per system, the command taking the caller's `flags` in place of
/// ci.yml's `--require-rebased`. The whole file but its comments is compared, as for ci.yml.
/// Mutations checked, each caught: `exclude: [{ os: windows-latest }]` added to the matrix;
/// `shell: bash -c "exit 0" {0}` added to the gates step; `"continue-on-error": true` added to the
/// job; `"if": runner.os == 'Linux'` added to the gates step; `--ci` made a comment of the command,
/// ` # --ci`.
#[test]
fn gates_yml_runs_the_gates_step_on_each_system_it_is_given() {
    let workflow = include_str!("../../../.github/workflows/gates.yml");
    let expected = "\
name: gates
on:
  workflow_call:
    inputs:
      systems:
        type: string
        required: true
      ref:
        type: string
        required: true
      flags:
        type: string
        required: true
permissions:
  contents: read
jobs:
  gates:
    strategy:
      fail-fast: false
      matrix:
        os: ${{ fromJSON(inputs.systems) }}
    runs-on: ${{ matrix.os }}
    timeout-minutes: 30
    defaults:
      run:
        shell: bash
    steps:
      - uses: actions/checkout@v5
        with:
          ref: ${{ inputs.ref }}
          fetch-depth: 0
      - name: toolchains
        run: |
          cargo --version
          rustc -vV
      - uses: Swatinem/rust-cache@6323deb102c322ba6fcbdcafc7e3dddab59af2b6
      - name: gates
        run: cargo --locked x gates --locked --fail-fast ${{ inputs.flags }} --full --ci
      - name: gate logs
        if: failure()
        uses: actions/upload-artifact@043fb46d1a93c77aae656e7c1c64a875d1fc6a0a
        with:
          name: gate-logs-${{ matrix.os }}
          path: target/gates/
";
    assert_eq!(lines(workflow), lines(expected));
}

/// The claims: `platforms.yml` starts on a pull request alone, on the default activity types, and
/// calls `gates.yml` on Windows and macOS, at the pull request's head, with `--require-rebased`, in a
/// concurrency group of its own. Mutation checked: `"windows-latest", ` removed from `systems`;
/// caught.
#[test]
fn platforms_runs_the_gates_on_windows_and_macos() {
    let workflow = include_str!("../../../.github/workflows/platforms.yml");
    let expected = "\
name: platforms
on:
  pull_request:
permissions:
  contents: read
concurrency:
  group: platforms-${{ github.event.pull_request.number }}
  cancel-in-progress: true
jobs:
  gates:
    uses: ./.github/workflows/gates.yml
    with:
      systems: '[\"windows-latest\", \"macos-latest\"]'
      ref: ${{ github.event.pull_request.head.sha }}
      flags: --require-rebased
";
    assert_eq!(lines(workflow), lines(expected));
}

/// The names of the jobs of a workflow: the keys indented by two spaces under `jobs:`, plain or
/// quoted, whatever value follows them, a flow mapping included. A form this reading does not take,
/// `jobs` written as a flow mapping or a key with no `:`, fails the assertion rather than hide a
/// job.
fn jobs(workflow: &str) -> Vec<String> {
    let all = lines(workflow);
    let start = all
        .iter()
        .position(|l| l.starts_with("jobs"))
        .expect("a workflow has jobs");
    assert_eq!(all[start], "jobs:", "`jobs` is a block mapping");
    let mut names = Vec::new();
    for line in all[start + 1..].iter().take_while(|l| l.starts_with("  ")) {
        if line.starts_with("   ") {
            continue;
        }
        let entry = &line[2..];
        let (key, rest) = match entry.chars().next() {
            Some(quote @ ('"' | '\'')) => {
                let end = entry[1..]
                    .find(quote)
                    .unwrap_or_else(|| panic!("an unclosed key: {line}"));
                (&entry[1..=end], &entry[end + 2..])
            }
            _ => match entry.find(':') {
                Some(colon) => (&entry[..colon], &entry[colon..]),
                None => panic!("a job key with no `:`: {line}"),
            },
        };
        assert!(
            rest.trim_start().starts_with(':'),
            "a job key with no `:`: {line}"
        );
        names.push(key.trim().to_string());
    }
    names
}

/// The claim: no workflow but ci.yml names a job `check`, the context the ruleset requires, since
/// GitHub matches a required check by its name alone, so such a job in another workflow would
/// report the required context, per `design@knowledge-architect@one-required-context`. Every file
/// of the directory is read, so a workflow added later is judged too. Mutation checked: the job
/// `gates` of `platforms.yml` renamed `check`; caught.
#[test]
fn no_workflow_but_ci_names_a_job_check() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut read = 0;
    for entry in std::fs::read_dir(&dir).expect("the workflows are readable") {
        let path = entry.expect("the workflows are readable").path();
        let text = std::fs::read_to_string(&path).expect("a workflow is readable");
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let names = jobs(&text);
        assert!(!names.is_empty(), "{name} names no job");
        read += 1;
        let check = names.iter().any(|n| n == "check");
        if name != "ci.yml" {
            assert!(!check, "{name} names a job `check`");
        } else {
            assert!(check, "ci.yml names no job `check`");
        }
    }
    assert!(read >= 4, "{read} workflows read");
}

/// The claims: `release.yml` starts on a version tag alone; its job `verify` checks that the tag
/// names a commit on main and the version of every published crate; its job `gates`, once `verify`
/// passed, calls `gates.yml` on the three systems at the commit the tag names, with no
/// `--require-rebased`, which judges a branch and not a tag; and its job `publish`, which waits for
/// the owner's approval in the environment `release`, needs both and publishes the tag's checkout,
/// so the approval is asked only once the gates passed on the tree that is published, per
/// `design@knowledge-architect@release-platform-check`. The whole file but its comments is compared,
/// as for ci.yml. Mutations checked, each caught: `gates` removed from `publish`'s `needs`;
/// `"macos-latest"` removed from the call; `--require-rebased` passed as its `flags`;
/// `if: ${{ always() }}` added to `publish`; `ref: main` given to `publish`'s checkout;
/// `|| true` added to `verify`'s ancestry check; `needs: verify` removed from `gates`.
#[test]
fn release_publishes_only_after_the_gates_on_the_three_systems() {
    let workflow = include_str!("../../../.github/workflows/release.yml");
    let expected = r#"name: release
on:
  push:
    tags: ['v*']
permissions:
  contents: read
jobs:
  verify:
    runs-on: ubuntu-latest
    timeout-minutes: 10
    steps:
      - uses: actions/checkout@v5
        with:
          fetch-depth: 0
      - name: the tag names a commit on main
        run: git merge-base --is-ancestor "$GITHUB_SHA" origin/main
      - name: the tag is the version of every published crate
        run: |
          for c in knowledge-architect-git knowledge-architect-cargo-reader knowledge-architect-agent-skills knowledge-architect-model knowledge-architect-check knowledge-architect-testing knowledge-architect-query knowledge-architect-transcript knowledge-architect-create knowledge-architect-gates knowledge-architect-mutate knowledge-architect; do
            v=$(cargo metadata --no-deps --format-version 1 --locked \
              | jq -r --arg c "$c" '.packages[] | select(.name == $c) | .version')
            test "v$v" = "$GITHUB_REF_NAME" || { echo "::error::$c is $v, the tag is $GITHUB_REF_NAME"; exit 1; }
          done
  gates:
    needs: verify
    uses: ./.github/workflows/gates.yml
    with:
      systems: '["ubuntu-latest", "windows-latest", "macos-latest"]'
      ref: ${{ github.sha }}
      flags: ''
  publish:
    needs: [verify, gates]
    runs-on: ubuntu-latest
    timeout-minutes: 30
    environment: release
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@v5
      - uses: rust-lang/crates-io-auth-action@c6f97d42243bad5fab37ca0427f495c86d5b1a18
        id: auth
      - name: publish
        env:
          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}
        run: |
          v=${GITHUB_REF_NAME#v}
          for c in knowledge-architect-git knowledge-architect-cargo-reader knowledge-architect-agent-skills knowledge-architect-model knowledge-architect-check knowledge-architect-testing knowledge-architect-query knowledge-architect-transcript knowledge-architect-create knowledge-architect-gates knowledge-architect-mutate knowledge-architect; do
            if curl -sf -A 'knowledge-architect release workflow' "https://crates.io/api/v1/crates/$c/$v" >/dev/null; then
              echo "$c $v is already on crates.io"
              continue
            fi
            cargo publish --locked -p "$c"
          done
"#;
    assert_eq!(lines(workflow), lines(expected));
}
