---
kind: todo
---
# Which audit counts need tests beyond assignment planning?

## Summary

Rust plan tests cover job dependencies. Verify calculation and reporting of audit counts that moved out of scripts.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The three audit workflows compute the counts their report copies as exact, and no test runs that
logic: it sits in each script's top-level body, beside the harness's `agent`, `phase` and `log`
calls, so nothing can call it apart from a real run. The parse of each installed saved workflow is
tested, by file “src/workflow_parse.rs”, and so is the record search's builder of the
searchers' prompts; what the audit scripts compute is not. The rest of the record search's script,
the checks of its `args` and the split of the searchers' returns into `reports` and `silent`, no
test runs either.

## Details

### What

The commit "[agent-skills] The audit workflows find earlier passes by path, compute their counts,
fall back to a text report, and the pin move offers its audits" adds the computation of the numbers
each report copies "as given". The comment at each site says why the script computes them: "The
counts the report copies: the script holds each exactly, so no agent takes one by reading". The
sites, by name:

- file “content/workflows/design-record-audit.js”: `judgedCount`, the sum of the
  judges' verdicts in the judgement of an application; `ofRecord`, the drafts of record, which
  counts in each group only the entries of that group's own list, so a calibration-sample entry
  drafted by every group counts once; `perComponent` and `countLines`, which split the entries by
  kind on `e.ref.startsWith('design@')` and `e.ref.startsWith('rejected@')`, and per Component on
  `e.ref.split('@')[1]`;
- file “content/workflows/tripwire-audit.js”: `judgedCount`; `ofRecord`, per outcome,
  with the same own-entries filter; `perAnchor` and `countLines`;
- file “content/workflows/agentic-workflow-audit.js”: `countLines`, whose verifier line
  branches on `args.from && args.from !== 'verify'`.

Each is computed inline in the script's top-level body, which also makes the harness's `agent`,
`phase` and `log` calls, so no test can call the count logic without the harness. The only check
the commit names is "Each edited script parses". No mutation was run on it. An example of a
mutation nothing would catch: replacing `own.has(j.entry)` by `true` in either `ofRecord` loop
counts each sample entry once per group.

The scripts' earlier logic, such as `cut` and the lists of entries missing from a return, is
untested in the same way. That is a lead of the same work, not established as a defect.

The slots of the pool add logic of the same kind to each of the three scripts, by name: `takeStep`,
which builds the `worktree take` command an agent runs from the agents' names; the names the
script gives each slot, `groupName` and `checkName` in the design-record script, `groupName` in the
tripwire script, `checkName` in the agentic-workflow script; `slotOf`, which picks an agent's slot
from a take's JSON, throws where the take holds none, and feeds every later prompt; the read-back
of each take's JSON on a restart with `from`, the agentic-workflow script's taking an earlier run's
check-step take into its list where one exists; and `takes`, the take ids the report and the result
name for the session to release. An example of a mutation nothing would catch: deleting the line
that pushes the read-back takes into `takes` drops them from a restarted run's report and result, so
the session is never told to release them. A stub harness that ran each script whole, its agents
answering a take from its `--agent` names, was run once by the session that added the slots, over
each script's run, its restarts and its application run; it is kept in no tree.

Each of the three scripts also refuses an unknown value of `from` before any step, by one
condition at the head of its body: `design-record-audit.js` and `tripwire-audit.js` accept
`calibration`, `verify` and `application`, and `agentic-workflow-audit.js` accepts `verify`,
`cluster` and `repairs`. Their steps branch on that value, so a condition that lets an unknown value
through runs a restart the caller did not ask for. An example of a mutation nothing would catch:
deleting `args.from !== 'cluster' &&` from the agentic-workflow script's condition refuses a
restart at the cluster step. The agentic-workflow script's condition was run once under `node`, with
stubs of `phase` and `agent`, by the session that added it; that run is kept in no tree.

The record search's script checks its `args` at the head of its body, refusing a run with no
`search`, no `agents`, an agent named twice or a `findings` key that names no agent, and splits the
searchers' returns into `reports` and `silent` after its one step; `briefs` alone is a function a
test calls. Two mutations nothing catches, each run with `node` installed over the whole
`knowledge-architect-agent-skills` package by the adversarial reviewer of the review before the
merge of the branch that gave the search its one step: deleting the line that refuses an agent named
twice, and making each searcher's `label` its agent's name alone, which drops `again` from a
searcher sent back.

Source: finding 1 of the code-shape axis of the review before the merge of the intake of forty
received retrospective files, and finding 2 of the code-shape axis of the review before the merge of
the branch that gave the record search its one step.

### Leads for the shape of the test

- **The official documentation offers no test of a saved workflow.** Read on the Claude Code
  documentation's pages on workflows, on plugin evals and the plugin reference: a syntax error is
  reported "when you run the workflow"; `claude plugin eval` "loads the target plugin's skills,
  hooks, and agents", workflows not among them, and its runs are real model calls; `claude plugin
  validate` checks "a plugin's files for syntax and schema errors rather than its behavior" and the
  paths under each component key, and no page says it parses a workflow's script. A plugin can ship
  saved workflows, in a `workflows/` directory at its root.
- **A sandbox that runs a script whole**, with stubs of `agent()`, `parallel()`, `pipeline()`,
  `phase()` and `log()` returning fixed results, would check the counts in what the script returns
  with no change to the scripts. A community project, `vannifr/workflow-script-harness` on GitHub,
  states that it runs workflow scripts unmodified under Node's test runner, in Node's `vm` module,
  with scripted agent responses; not established: it was not read, only its description in a search
  result, and it says it is no project of Anthropic. Its cost: the stubs are a second statement of
  the harness's API, which a change of the harness leaves stale until a real run shows it.
- **Pure functions the script's body calls**, which a test calls with fixed returns, the shape the
  code-shape finding above named, change each script and need no stub of the harness. The record
  search's saved workflow has one: its builder of the searchers' prompts, `briefs`, top-level in
  file “content/workflows/record-search.js”, which
  `the_record_search_s_briefs_carry_each_agent_s_findings` in
  file “src/workflow_parse.rs” takes from the installed text and runs under `node` on
  fixed inputs.
- Either runs on `node`, which the parse test already requires where `cargo x gates --ci` runs
  and skips without elsewhere, per `design@gates@ci-flag-for-ci-only-requirements`.

### Why it matters

The counts a report states as exact are checked by nobody, against
`goal@tasks-a-tool-does-better-are-the-tool-s`, which the commit that added them cites:
a wrong count reaches the owner's list as a fact the session copied, not one it took.

### What would close it

A test, run by `cargo x gates` with `node`, that runs the count logic of the three audit workflows
over fixed agent returns, and their refusal of an unknown `from`, and the record search's checks of
its `args` and its split of the returns into `reports` and `silent`, and fails on a planted mutation
such as those above, by one of the two shapes of the leads, chosen under
skill “knowledge-architect-design”.
