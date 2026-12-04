export const meta = {
  name: 'knowledge-architect-record-search',
  description: 'The record search, from the title listing and the seed review to a passing check of every report; the session edits nothing in the tree until it returns',
  phases: [
    { title: 'titles' }, { title: 'seed review' }, { title: 'worklist' }, { title: 'search' },
    { title: 'verify' },
  ],
}
// args: {
//   scratch     a new directory, outside the project: `worklist --titles` writes into its
//               titles/, the seed reviewers into seed-review-<n>/, and `worklist --out` into its
//               search/
//   work        the files of the work, each one --work
//   subjects    optional: the subjects of the work, each one --subject; none gives the one subject
//               whole-work
//   seeds       optional: the seeds, each one --seed
//   planned     optional: the files of the project the work will change or create, each one
//               --planned
//   components  optional, at an intake, which plans no file: the Components the received findings
//               name, each one --component
//   since       optional, at a design audit: the commit, --since
//   seedsFrom   optional, at a design audit: the plan document's README.md, --seeds-from
//   bound       optional: --bound
//   maxRounds   optional: the runs of `worklist --verify`, at least 1; 3 where absent
// }
const isList = (x) => Array.isArray(x) && x.every((v) => typeof v === 'string' && v !== '')
if (!(typeof args.scratch === 'string' && args.scratch !== '')) throw new Error('scratch: the directory the search writes into')
if (!(isList(args.work) && args.work.length)) throw new Error('work: at least one file of the work')
if (args.subjects !== undefined && !isList(args.subjects)) throw new Error('subjects: a list of ids')
if (args.seeds !== undefined && !isList(args.seeds)) throw new Error('seeds: a list of references')
if (args.planned !== undefined && !isList(args.planned)) throw new Error('planned: a list of paths')
if (args.components !== undefined && !isList(args.components)) throw new Error('components: a list of Component names')
if (args.since !== undefined && !(typeof args.since === 'string' && args.since !== '')) throw new Error('since: a commit')
if (args.seedsFrom !== undefined && typeof args.seedsFrom !== 'string') throw new Error('seedsFrom: a path')
if (args.bound !== undefined && !Number.isInteger(args.bound)) throw new Error('bound: an integer')
const maxRounds = args.maxRounds === undefined ? 3 : args.maxRounds
if (!(Number.isInteger(maxRounds) && maxRounds >= 1)) throw new Error('maxRounds: an integer, at least 1')

const SEARCHER = 'knowledge-architect-record-searcher'
const SEED_REVIEWER = 'knowledge-architect-seed-reviewer'
const at = (...parts) => parts.join('/')
const lines = (xs) => xs.filter(Boolean).join('\n')
const titlesDir = at(args.scratch, 'titles')
const searchDir = at(args.scratch, 'search')

%% The eight functions below are pure, and the tests of the agent-skills crate's `workflow_parse`
%% module read each from its `function <name>(` line to the next line that is a lone `}` and run it
%% under `node`: `the_record_search_s_flag_builders_map_every_argument` runs `titlesCommand` and
%% `worklistCommand` with `quoted`, `the_seed_review_s_lists_are_merged_once_each` runs
%% `reviewedEntries` with `bare`, `a_refused_entry_only_a_seed_reviewer_chose_is_dropped` runs
%% `dropRefused` with `bare`, and `the_record_search_s_failing_reports_merge_the_check_s_output`
%% runs `failingReports` with `agentName`. Keep each in that form, and keep each calling nothing
%% outside the eight. The flag builders and the merges are functions of their own because their
%% failure is silent: a dropped or misquoted seed or pull-in weakens the search, a report the merge
%% leaves out is sent back by nobody, and nothing reports either.
%% `agentName`: the last name agent-<n> in a directory or a file path an agent returns, or null
%% where it holds none.
function agentName(s) {
  const all = [...String(s).matchAll(/(?:^|\/)(agent-[0-9]+)(?=\/|$)/g)]
  return all.length ? all[all.length - 1][1] : null
}

// A value single-quoted for the shell, an inner ' written '\'', so that a backticked seed or a path
// holding a space or a quote reaches the command as one word, and runs no substitution.
function quoted(value) {
  return "'" + String(value).replace(/'/g, "'\\''") + "'"
}

// The command that writes the title listing the seed reviewers read, into dir; the work's words come
// out of its bound, since each reviewer reads the work beside its listing.
function titlesCommand(a, dir) {
  const line = ['{{command}} worklist --titles', quoted(dir)]
  for (const w of a.work) line.push('--work', quoted(w))
  for (const p of a.planned || []) line.push('--planned', quoted(p))
  for (const c of a.components || []) line.push('--component', quoted(c))
  if (a.bound !== undefined) line.push('--bound', quoted(a.bound))
  return line.join(' ')
}

// The command that writes the work list into dir, with the seeds and the pull-ins that
// reviewedEntries returned.
function worklistCommand(a, dir, chosen) {
  const line = ['{{command}} worklist --out', quoted(dir)]
  for (const w of a.work) line.push('--work', quoted(w))
  for (const s of a.subjects || []) line.push('--subject', quoted(s))
  for (const s of chosen.seeds) line.push('--seed', quoted(s))
  for (const p of chosen.pullIns) line.push('--pull-in', quoted(p))
  for (const p of a.planned || []) line.push('--planned', quoted(p))
  for (const c of a.components || []) line.push('--component', quoted(c))
  if (a.since !== undefined) line.push('--since', quoted(a.since))
  if (a.seedsFrom !== undefined) line.push('--seeds-from', quoted(a.seedsFrom))
  if (a.bound !== undefined) line.push('--bound', quoted(a.bound))
  return line.join(' ')
}

// A reference without its backticks and the whitespace around it, so that one entry written two
// ways counts once.
function bare(reference) {
  return String(reference).trim().replace(/^`+|`+$/g, '')
}

// The seeds and the pull-ins of the search, each bare: the session's seeds, then each seed a seed
// reviewer adds, then each pull-in, each entry once, and an entry that is a seed never a pull-in,
// since a seed is read whole already.
function reviewedEntries(given, reviews) {
  const seen = new Set()
  const seeds = []
  const pullIns = []
  const take = (list, into) => {
    for (const r of list) {
      const key = bare(r)
      if (key && !seen.has(key)) {
        seen.add(key)
        into.push(key)
      }
    }
  }
  take(given, seeds)
  for (const r of reviews) take(r.seeds.map((x) => x.reference), seeds)
  for (const r of reviews) take(r.pullIns.map((x) => x.reference), pullIns)
  return { seeds, pullIns }
}

// Where `--out` refused a seed or a pull-in that a seed reviewer chose and the session did not give,
// the seeds and the pull-ins without it, and the notice that says so; null for any other refusal,
// which names an argument of the session's own, so the session repairs its `args`. A reviewer's
// reference that names no entry is the reviewer's slip, which no argument of the session reaches.
function dropRefused(refusal, given, chosen) {
  const m = /the (seed|pull-in) (\S+) names no entry of the record/.exec(String(refusal))
  if (!m) return null
  const reference = bare(m[2])
  if (given.some((g) => bare(g) === reference)) return null
  if (!chosen.seeds.includes(reference) && !chosen.pullIns.includes(reference)) return null
  const keep = (list) => list.filter((r) => r !== reference)
  return {
    chosen: { seeds: keep(chosen.seeds), pullIns: keep(chosen.pullIns) },
    notice: 'the seed review chose the ' + m[1] + ' ' + reference +
      ', which names no entry of the record: dropped, and --out run again',
  }
}

// The reports a failing check sends back, each agent once with all its findings: those the check's
// agent returned, and each line of the output that names its report, so that a line the agent left
// out, such as the error of a line the check cannot read, still sends the report back. An agent the
// worklist step did not return is kept, since its directory holds a report nobody filled. `failing`
// is what the workflow returns once it sends nothing more back: the reports it would send back, or
// the agent's own list where neither names a report.
function failingReports(checked) {
  const byAgent = new Map()
  const add = (name, text) => {
    if (!name) return
    if (!byAgent.has(name)) byAgent.set(name, [])
    for (const l of String(text).split('\n')) if (l && !byAgent.get(name).includes(l)) byAgent.get(name).push(l)
  }
  for (const f of checked.failing) add(agentName(f.agent), f.findings)
  for (const l of String(checked.output).split('\n')) {
    const m = /(agent-[0-9]+)\/report\.md/.exec(l)
    if (m) add(m[1], l)
  }
  const sendBack = [...byAgent].map(([agent, found]) => ({ agent, findings: found.join('\n') }))
  return { sendBack, failing: sendBack.length ? sendBack : checked.failing }
}

// A step that runs one command, since a script runs no command: its agent returns what the command
// wrote or printed, or its refusal.
const runBrief = (purpose, command, onSuccess, listed) => lines([
  'You run ' + purpose + '. From the project root, run this command once, exactly as written:',
  command,
  'Where it exits 0: ' + onSuccess,
  'Where it exits with any other code: return refusal, every line it printed on stderr, ' +
    'verbatim, then a line exit: <code>.',
  'Edit nothing, and run no other command but a listing of ' + listed + '.',
])

// The title listing: one listing, titles.md, or, where the whole listing exceeds the bound, one per
// search unit that holds an entry.
phase('titles')
const TITLED = {
  type: 'object',
  properties: { listings: { type: 'array', items: { type: 'string' } }, refusal: { type: 'string' } },
}
const titled = await agent(runBrief('the command that writes the title listing of a record search',
  titlesCommand(args, titlesDir),
  'return listings, the path of each file titles.md or titles-<unit>.md it wrote under ' + titlesDir + '.',
  titlesDir), { effort: 'low', schema: TITLED, phase: 'titles', label: 'titles' })
if (!titled) throw new Error('the titles step returned nothing')
if (titled.refusal) return { refusal: titled.refusal }
const listings = titled.listings || []
if (!listings.length) throw new Error('the titles step returned no listing')
log(listings.length + ' title listings')

// The seed review: one reviewer per listing, each given the whole work. A reviewer that returns
// nothing stops the search, since the entries it would have added would be missed with no report.
phase('seed review')
const ITEMS = {
  type: 'array',
  items: {
    type: 'object',
    properties: { reference: { type: 'string' }, reason: { type: 'string' } },
    required: ['reference', 'reason'],
  },
}
const REVIEWED = {
  type: 'object',
  properties: { seeds: ITEMS, pullIns: ITEMS, metOutside: { type: 'string' } },
  required: ['seeds', 'pullIns'],
}
const reviewBrief = (listing, n) => lines([
  'The files of the work, each to read whole:',
  args.work.map((w) => '- ' + w).join('\n'),
  'The seeds the session gave: ' + ((args.seeds || []).join(', ') || 'none') + '.',
  args.seedsFrom !== undefined
    ? 'The work list also takes as seeds the design entries and the entries of declared registers ' +
      'that the section "What is already decided" of ' + args.seedsFrom + ' cites.'
    : '',
  args.components && args.components.length
    ? 'The Components the received findings name: ' + args.components.join(', ') + '.'
    : 'The planned files: ' + ((args.planned || []).join(', ') || 'none') + '.',
  'Your listing: ' + listing,
  listings.length > 1 ? 'Another seed reviewer reads each other listing of ' + titlesDir + ', with the same work.' : '',
  'Your scratch directory: ' + at(args.scratch, 'seed-review-' + n),
  'Return seeds, the seeds to add, and pullIns, the entries to pull in, each item a reference copied ' +
    'from the listing and a one-line reason; and metOutside, what you met outside your scope.',
])
const reviewed = await parallel(listings.map((listing, i) => () => agent(reviewBrief(listing, i + 1),
  { agentType: SEED_REVIEWER, schema: REVIEWED, phase: 'seed review', label: 'seed review ' + (i + 1) })))
const missing = listings.filter((_, i) => !reviewed[i])
if (missing.length) throw new Error('no seed review returned for ' + missing.join(', '))
const fromReview = reviewedEntries(args.seeds || [], reviewed)
const metOutside = reviewed.map((r) => r.metOutside).filter(Boolean).join('\n')
log(fromReview.seeds.length + ' seeds, ' + fromReview.pullIns.length + ' pull-ins')

// The work list: `worklist --out` returns the agent directories it wrote and the notices it printed
// on stdout, which it writes into no file, the selection's size among them. A refusal of a reference
// only a seed reviewer chose drops it and runs `--out` again, which a refused run leaves possible,
// since it writes nothing; each run drops one reference of a finite list, so the loop ends. Any
// other refusal names an argument of the session's own, and is returned.
phase('worklist')
const LISTED = {
  type: 'object',
  properties: {
    agents: { type: 'array', items: { type: 'string' } },
    notices: { type: 'string' },
    refusal: { type: 'string' },
  },
}
let chosen = fromReview
const dropped = []
let listed
for (;;) {
  listed = await agent(runBrief('the command that writes the work list of a record search',
    worklistCommand(args, searchDir, chosen),
    'return agents, the name of each directory agent-<n> it wrote under ' + searchDir +
      ', and notices, every line it printed on stdout, verbatim.',
    searchDir), { effort: 'low', schema: LISTED, phase: 'worklist', label: 'worklist ' + (dropped.length + 1) })
  if (!listed) throw new Error('the worklist step returned nothing')
  if (!listed.refusal) break
  const drop = dropRefused(listed.refusal, args.seeds || [], chosen)
  if (!drop) return { refusal: listed.refusal, seeds: chosen.seeds, pullIns: chosen.pullIns }
  chosen = drop.chosen
  dropped.push(drop.notice)
  log(drop.notice)
}
const names = (listed.agents || []).map(agentName)
if (!names.length || names.some((n) => !n)) {
  throw new Error('the worklist step returned no agent directory agent-<n>: ' + JSON.stringify(listed.agents))
}
const notices = lines([...dropped, listed.notices || ''])
log(names.length + ' agent directories')

const REPORT = {
  type: 'object',
  properties: { written: { type: 'boolean' }, reportText: { type: 'string' } },
  required: ['written'],
}
const DONE = { type: 'object', properties: { done: { type: 'boolean' } }, required: ['done'] }
const searcherBrief = (name, findings) => lines([
  'Your agent directory, which is your scratch directory: ' + at(searchDir, name),
  'The work list: ' + at(searchDir, 'work.txt'),
  findings ? 'Your report failed the check of every report, {{command}} worklist --verify, with ' +
    'these findings. Repair each, and run the check of your own report again before you return:\n' +
    findings : '',
  'Return written true once your report.md is filled and its check passes; or written false, with ' +
    'the whole filled report as reportText, where the harness refused every write of it.',
])
const search = (name, findings, label) => agent(searcherBrief(name, findings),
  { agentType: SEARCHER, schema: REPORT, phase: findings ? 'verify' : 'search', label })

// A report returned as text is written into its report.md by an agent of its own, so that no one
// prompt holds every text report, through a shell redirect, since the harness can refuse a
// subagent's file tool on a file named report.md. The delimiter is a line the text does not hold.
const delimiter = (text) => {
  let d = 'END_OF_REPORT'
  while (text.split('\n').includes(d)) d += '_'
  return d
}
const writeText = (name, r) => {
  if (!r || r.written || !r.reportText) return r
  const d = delimiter(r.reportText)
  return agent(lines([
    'You write one report file, verbatim. From the project root, run this command once, exactly as ' +
      'written, in one shell call, then edit nothing else:',
    'cat > ' + quoted(at(searchDir, name, 'report.md')) + " <<'" + d + "'\n" + r.reportText + '\n' + d,
    'Return done true once the command succeeded.',
  ]), { effort: 'low', schema: DONE, phase: 'verify', label: 'write ' + name })
}
// A searcher that returns nothing leaves its report unfilled, which the check fails, so it is sent
// again with the others.
phase('search')
await pipeline(names, (name) => search(name, null, name), (r, name) => writeText(name, r))

// No step repairs a report: choosing a verdict or an action is the searcher's grading.
phase('verify')
const VERIFIED = {
  type: 'object',
  properties: {
    passed: { type: 'boolean' },
    output: { type: 'string' },
    failing: {
      type: 'array',
      items: {
        type: 'object',
        properties: { agent: { type: 'string' }, findings: { type: 'string' } },
        required: ['agent', 'findings'],
      },
    },
  },
  required: ['passed', 'output', 'failing'],
}
for (let round = 1; ; round++) {
  const checked = await agent(lines([
    'You run the check of every report of a record search. From the project root, run this command ' +
      'once, exactly as written:',
    '{{command}} worklist --verify ' + quoted(searchDir),
    'Return passed, true where it exits 0 and false otherwise; output, every line it printed on ' +
      'stdout and on stderr, verbatim; and failing, one item per agent whose report a line of that ' +
      'output names, by a path that holds agent-<n>/report.md, whatever comes before it: agent, its ' +
      'name agent-<n>, and findings, each such line, verbatim, one per line.',
    'Repair no report, and edit nothing.',
  ]), { effort: 'low', schema: VERIFIED, phase: 'verify', label: 'verify ' + round })
  if (!checked) throw new Error('the check of the reports returned nothing, at its run ' + round)
  if (checked.passed) break
  const { sendBack, failing } = failingReports(checked)
  // A failing check that names no report to send back, such as one whose work list it could not
  // read, ends the loop.
  if (!sendBack.length || round >= maxRounds) {
    log(sendBack.length
      ? 'the check still fails after ' + round + ' runs'
      : 'the check fails at its run ' + round + ' and names no report to send back')
    return { failing, verifyOutput: checked.output, notices, search: searchDir, seedReviewMetOutside: metOutside }
  }
  log('run ' + round + ': ' + sendBack.length + ' reports fail, sent back')
  await pipeline(sendBack,
    (f) => search(f.agent, f.findings, f.agent + ' again ' + round),
    (r, f) => writeText(f.agent, r))
}

const subjects = args.subjects && args.subjects.length ? [...new Set(args.subjects)] : ['whole-work']
const outputs = {
  notices,
  search: searchDir,
  seeds: chosen.seeds,
  pullIns: chosen.pullIns,
  seedReviewMetOutside: metOutside,
  verdictFiles: subjects.map((s) => at(searchDir, 'verdicts-' + s + '.md')),
}
if (args.seedsFrom !== undefined) {
  outputs.gaps = at(searchDir, 'gaps.md')
  outputs.fitLines = at(searchDir, 'fit-lines.md')
} else {
  outputs.generatedLines = at(searchDir, 'generated-lines.md')
}
outputs.closingSections = at(searchDir, 'closing-sections.md')
outputs.statement = 'The searchers read the tree as it stood when each read it: the session edits ' +
  'nothing in the tree until the workflow returns, since an edit made meanwhile is read by some ' +
  'verdicts and missed by others.'
return outputs
