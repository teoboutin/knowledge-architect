---
kind: defect
---
# The agentic-workflow audit takes an unknown value of `from` as a restart, and skips its preflight, drafts, verify and dedup steps

## Summary

`path@agent-skills@content/workflows/agentic-workflow-audit.js` does not check `args.from`. A
value outside `verify`, `cluster` and `repairs`, such as the typo `verfy`, runs no preflight, no
drafts, no verify and no dedup: it reads back the preflight's take as a restart does, then starts at
the cluster step, with no error on the value. The two other audit
workflows, `path@agent-skills@content/workflows/design-record-audit.js` and
`path@agent-skills@content/workflows/tripwire-audit.js`, throw on an unknown value before any step.

## Details

### What

Reproduced by reading the three scripts, as installed from this repository's source; no run was
made.

- `design-record-audit.js` and `tripwire-audit.js` each open with the check
  `if (args.from && args.from !== 'calibration' && args.from !== 'verify' && args.from !== 'application')`,
  which throws `from: calibration, verify or application` before the first `phase` or `agent`
  call.
- `agentic-workflow-audit.js` holds no such check. Its header comment documents
  `from` as "optional: 'verify', 'cluster' or 'repairs', to restart from the files a run wrote", and
  `path@agent-skills@content/skills/project-audit/SKILL.md` gives the same three values in the
  workflow's argument table. Its steps branch on the value as follows, traced for `from` set to
  `verfy`:
  - the preflight, which takes the slots of the pool, copies the kept list and writes the
    listings, runs under `if (!args.from)`: skipped, and its `else` branch runs instead, an agent
    that reads back the preflight's take from `preflight/take.json` under `args.scratch`, with the
    check step's take from `repairs/take.json` where it exists; a fresh scratch directory holds
    neither, and an earlier run's scratch directory holds that run's, whose slots this run's agents
    then work in;
  - the drafts and the verify step run under `if (!args.from || args.from === 'verify')`: skipped,
    so `verdicts` stays empty;
  - the dedup step, which writes `dedup/confirmed.md`, runs under the same condition: skipped;
  - the cluster step runs under `if (args.from !== 'repairs')`: it runs, and its agents read
    `dedup/confirmed.md` under `args.scratch`, which a fresh scratch directory does not hold and an
    earlier run's scratch directory holds from that run;
  - `countLines` branches on `args.from && args.from !== 'verify'`, so the report says "verifiers:
    not held, since this run restarted after the verify step".
- A typo of `repairs`, such as `repair`, runs the cluster and merge steps again, where the caller
  asked to restart at the repairs.

Assumption, not established by a run: the harness checks no `args` against the header comment,
which is a comment, so the scripts' own checks are the only ones; the `throw` statements of the
two other scripts are written on that assumption.

Not established: what the read-back agent returns when `preflight/take.json` is absent, and so
whether the run stops there, as the script does where that agent returns nothing; and what the
cluster agents do when `confirmed.md` is absent. The brief tells each to
read it; an agent may report the missing file in its grouping, or write an empty grouping.

### Why it matters

A run started with a mistyped `from` reports a pass that drafted and verified nothing, or groups the
confirmed findings of an earlier run as this run's, and its report reads as a restart the caller
asked for. The session verifies the report, per the project-audit skill, but the report's verifier
line names a restart and gives the session no sign that the value was wrong. The two other audit
workflows refuse the same mistake before any agent runs, so the three runs of one audit differ in
how they treat it.

`issue@agent-skills@no-test-runs-a-saved-workflow-s-logic` records that no test runs the audit
workflows' logic, which is why nothing caught the missing check.

### What would close it

`agentic-workflow-audit.js` throws before its first step where `args.from` is set and is none of
`verify`, `cluster` and `repairs`, with a message naming the three, as the two other scripts do; the
edit made in the source under `path@agent-skills@content/`, then `cargo klarch install-agent-skills`,
and the parse test of `path@agent-skills@src/workflow_parse.rs` run under `cargo x gates --ci`. A
test of the check itself waits for the shape `issue@agent-skills@no-test-runs-a-saved-workflow-s-logic`
chooses.
