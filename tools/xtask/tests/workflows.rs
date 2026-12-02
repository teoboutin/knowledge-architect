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

/// The claims: one matrix job runs CI's gates command on each of the three systems, on the pull
/// request's head with its history, under a timeout, with one artifact per system; and the job
/// `check`, the context the ruleset requires, runs whatever that job answered, and passes on
/// `success` alone; a pull request alone starts the workflow, on the default activity types, and
/// no job holds a condition on the draft flag, per `design@knowledge-architect@ci-skips-a-draft`. The whole file but
/// its comments is compared, since a line added beside those, in any spelling YAML takes, can take a
/// system out, let a failure pass or leave a step out; a change of the workflow is made here too. The command holds `--ci`, so a test that needs a tool a
/// machine may lack fails there without it, per `design@gates@ci-flag-for-ci-only-requirements`.
/// Mutations checked, each caught: `exclude: [{ os: windows-latest }]` added to the matrix;
/// `shell: bash -c "exit 0" {0}` added to the gates step, and to the step of `check`;
/// `"continue-on-error": true` added to the job; `"if": runner.os == 'Linux'` added to the gates step;
/// `--ci` made a comment of the command, ` # --ci`; `if: ${{ !github.event.pull_request.draft }}`
/// put back on the job `gates`, and `!github.event.pull_request.draft && ` on the job `check`;
/// `types: [opened, synchronize, reopened, ready_for_review]` put back under `pull_request`.
#[test]
fn ci_runs_the_gates_on_three_systems_behind_one_gathering_job() {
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
  gates:
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
    runs-on: ${{ matrix.os }}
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
          name: gate-logs-${{ matrix.os }}
          path: target/gates/
  check:
    needs: gates
    if: ${{ always() }}
    runs-on: ubuntu-latest
    timeout-minutes: 5
    steps:
      - name: the gates passed on every system
        run: test '${{ needs.gates.result }}' = success
";
    assert_eq!(lines(workflow), lines(expected));
}
