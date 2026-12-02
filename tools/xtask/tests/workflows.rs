//! The tests that read this repository's GitHub workflow files, under
//! `path@knowledge-architect@.github/workflows/`: what each workflow runs, on which systems, and
//! what blocks a merge or a publish. Each test reads a file whole, comments and blank lines
//! excepted, through `lines`.

// This target links no library of its package, so it reads the variable itself.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// The lines of a workflow, without its blank ones and its comments. YAML reads ` #` in a plain
/// scalar as the start of a comment too, which CI does not run, and no scalar of the file holds one.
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
/// `design@knowledge-architect@ci-skips-a-draft`; and the gates command is `gates.yml`'s, with the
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

/// The names of the jobs of a workflow: the keys indented by two spaces under `jobs:`, the
/// indentation every workflow of this repository writes.
fn jobs(workflow: &str) -> Vec<&str> {
    lines(workflow)
        .into_iter()
        .skip_while(|l| *l != "jobs:")
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .filter(|l| !l.starts_with("   ") && l.ends_with(':'))
        .map(|l| l.trim().trim_end_matches(':').trim_matches('"'))
        .collect()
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
        if name != "ci.yml" {
            assert!(!names.contains(&"check"), "{name} names a job `check`");
        } else {
            assert!(names.contains(&"check"), "ci.yml names no job `check`");
        }
    }
    assert!(read >= 4, "{read} workflows read");
}

/// The lines of the job `name` of a workflow, its key included: from the key, indented by two
/// spaces, to the next key so indented.
fn job<'a>(workflow: &'a str, name: &str) -> Vec<&'a str> {
    let key = format!("  {name}:");
    let all = lines(workflow);
    let start = all
        .iter()
        .position(|l| *l == key)
        .unwrap_or_else(|| panic!("no job {name}"));
    let mut job = vec![all[start]];
    job.extend(all[start + 1..].iter().take_while(|l| l.starts_with("   ")));
    job
}

/// The claims: `release.yml` calls `gates.yml` on the three systems at the commit the tag names,
/// with no `--require-rebased`, which judges a branch and not a tag, and its job `publish`, which
/// waits for the owner's approval, needs that job as well as `verify`, so the approval is asked only
/// once the gates passed, per `design@knowledge-architect@publish-after-merge`. Mutations checked,
/// each caught: `gates` removed from `publish`'s `needs`; `"macos-latest"` removed from the call;
/// `--require-rebased` passed as its `flags`.
#[test]
fn release_publishes_only_after_the_gates_on_the_three_systems() {
    let workflow = include_str!("../../../.github/workflows/release.yml");
    assert_eq!(
        job(workflow, "gates"),
        [
            "  gates:",
            "    uses: ./.github/workflows/gates.yml",
            "    with:",
            "      systems: '[\"ubuntu-latest\", \"windows-latest\", \"macos-latest\"]'",
            "      ref: ${{ github.sha }}",
            "      flags: ''",
        ]
    );
    let needs: Vec<&str> = job(workflow, "publish")
        .into_iter()
        .filter(|l| l.trim_start().starts_with("needs:"))
        .collect();
    assert_eq!(needs, ["    needs: [verify, gates]"]);
}
