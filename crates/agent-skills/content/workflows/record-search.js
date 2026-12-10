export const meta = {
  name: 'knowledge-architect-record-search',
  description: 'The searchers of a record search, one per agent directory that `worklist --out` wrote, run in parallel; the session edits nothing in the tree until `worklist --verify` passes',
  phases: [{ title: 'search' }],
}
%% One step: the session runs the commands of `worklist` itself and dispatches the seed reviewer by
%% hand, per `design@agent-skills@the-session-runs-the-worklist-commands` and
%% `design@agent-skills@seed-review`; this script dispatches the searchers alone, per
%% `design@agent-skills@search-runs-a-saved-workflow`.
// args: {
//   search    the directory `{{command}} worklist --out` wrote
//   agents    the agent directories to search, each agent-<n>: every one `--out` wrote, or, on a
//             run after a failing `{{command}} worklist --verify`, those whose reports failed it
//   findings  optional, on such a run: for each agent sent back, the lines of the check that name
//             its report, verbatim, as one text
// }
%% These checks of `args`, and the split of the returns into `reports` and `silent` after the
%% step, no test runs: `issue@agent-skills@no-test-runs-a-saved-workflow-s-logic`.
const isName = (x) => typeof x === 'string' && /^agent-[0-9]+$/.test(x)
if (!(typeof args.search === 'string' && args.search !== '')) throw new Error('search: the directory `worklist --out` wrote')
if (!(Array.isArray(args.agents) && args.agents.length && args.agents.every(isName))) {
  throw new Error('agents: at least one agent directory, each agent-<n>')
}
if (new Set(args.agents).size !== args.agents.length) throw new Error('agents: each agent once')
const findings = args.findings === undefined ? {} : args.findings
if (typeof findings !== 'object' || findings === null || Array.isArray(findings)) {
  throw new Error('findings: an object, each key an agent of agents and each value the lines of the check')
}
for (const [name, text] of Object.entries(findings)) {
  if (!args.agents.includes(name) || typeof text !== 'string') {
    throw new Error('findings: ' + name + ' is no agent of agents, or its findings are no text')
  }
}

%% `briefs` is pure, and the test `the_record_search_s_briefs_carry_each_agent_s_findings` of the
%% agent-skills crate's `workflow_parse` module reads it from its `function briefs(` line to the next
%% lone `}` and runs it under `node`: keep it in that form, calling nothing outside it. A session
%% that cannot run the workflow dispatches each searcher with the prompt it builds. Its failure is
%% silent: a finding left out of a brief is repaired by nobody, and the check fails again.
// The prompt of each searcher: its agent directory, which is its scratch directory, the work list,
// and, on a run after a failing check, the check's lines on its report.
function briefs(a) {
  const found = a.findings || {}
  return a.agents.map((name) => ({
    agent: name,
    prompt: [
      'Your agent directory, which is your scratch directory: ' + a.search + '/' + name,
      'The work list: ' + a.search + '/work.txt',
      found[name] ? 'Your report failed the check of every report, {{command}} worklist --verify, ' +
        'with these findings. Repair each, and run the check of your own report again before you ' +
        'return:\n' + found[name] : '',
      'Return written true once your report.md is filled and its check passes; or written false, ' +
        'with the whole filled report as reportText, where the harness refused every write of it.',
    ].filter(Boolean).join('\n'),
  }))
}

const REPORT = {
  type: 'object',
  properties: { written: { type: 'boolean' }, reportText: { type: 'string' } },
  required: ['written'],
}
phase('search')
const sent = briefs({ search: args.search, agents: args.agents, findings })
const returned = await parallel(sent.map((b) => () => agent(b.prompt, {
  agentType: 'knowledge-architect-record-searcher',
  schema: REPORT,
  phase: 'search',
  label: b.agent + (findings[b.agent] ? ' again' : ''),
})))
// A searcher that returns nothing is named, so the session sends it again: its report stays
// unfilled, which the check fails.
const reports = []
const silent = []
returned.forEach((r, i) => {
  if (r) reports.push({ agent: sent[i].agent, written: r.written, reportText: r.reportText || '' })
  else silent.push(sent[i].agent)
})
log(reports.filter((r) => r.written).length + ' reports written, ' +
  reports.filter((r) => !r.written).length + ' returned as text, ' + silent.length + ' silent')
return { search: args.search, reports, silent }
