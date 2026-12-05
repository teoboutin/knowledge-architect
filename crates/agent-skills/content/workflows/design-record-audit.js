export const meta = {
  name: 'knowledge-architect-design-record-audit',
  description: 'One pass of the design-record axis of a project audit, from its preflight to a report the session verifies',
  phases: [
    { title: 'preflight' }, { title: 'setup' }, { title: 'drafts' }, { title: 'calibration' },
    { title: 'verify' }, { title: 'check' }, { title: 'cross-check' }, { title: 'report' },
    { title: 'judge' },
  ],
}
// args: {
//   commit      the commit audited
//   scratch     the run's scratch directory; each step and each agent writes under it
//   history     a git range whose commit messages record this audit's earlier passes
//   previous    optional: for a re-check, the commit the previous pass audited
//   kept        optional: the path of the kept list, for a re-check
//   sample      optional: the calibration sample, an array of entries, each { ref } for a design
//               head, a principle or a rejected entry; the preflight chooses one if absent
//   counts      optional: { groupSize, checkersPerGroup }, each missing key taking its default
//   from        optional: 'calibration' or 'verify', to restart from the files a run wrote; or
//               'application', to judge the session's application of a pass instead of auditing
//   applied     with from 'application': the commit that holds the application
// }
const counts = args.counts || {}
const groupSize = counts.groupSize === undefined ? 60 : counts.groupSize
const checkersPerGroup = counts.checkersPerGroup === undefined ? 1 : counts.checkersPerGroup
if (!(groupSize >= 1)) throw new Error('groupSize: at least 1')
if (!(checkersPerGroup >= 1)) throw new Error('checkersPerGroup: at least 1')
if (args.from && args.from !== 'calibration' && args.from !== 'verify' && args.from !== 'application') {
  throw new Error('from: calibration, verify or application')
}
if (args.from === 'application' && !(args.commit && args.applied)) {
  throw new Error('commit and applied: the commit audited and the commit of the application')
}
const at = (...parts) => parts.join('/')
const lines = (xs) => xs.filter(Boolean).join('\n')
const AUDITOR = 'knowledge-architect-design-record-auditor'
const SECTION = 'the section design-record-axis of the skill knowledge-architect-project-audit'
const preflightDir = at(args.scratch, 'preflight')
const groupsFile = at(args.scratch, 'setup', 'groups.json')
const preflightTakeFile = at(preflightDir, 'take.json')
const setupTakeFile = at(args.scratch, 'setup', 'take.json')
const calibrationFile = at(args.scratch, 'calibration', 'calibration.md')
// The home of this line is the bullet of review-invariants, in the skill knowledge-architect-review,
// that names the files a subagent's copy may predate: the definition, the root CLAUDE.md and the
// primer it imports.
const FROM_DISK = 'Your copies of your definition, of the root CLAUDE.md and of the primer it ' +
  'imports may predate this session: read each in the worktree this brief names, and follow the ' +
  'worktree where your copy differs.'
// The slots: each agent that sets up worktrees runs one take of the project's pool, whose JSON, as
// `{{command}} worktree take --json` prints it, the script builds every later prompt from. A
// slot's agent name is the script's own, of ASCII letters, digits and `-`, which take requires and
// a group label need not meet.
const SLOT = {
  type: 'object',
  properties: { agent: { type: 'string' }, path: { type: 'string' }, target: { type: 'string' }, jobs: { type: 'number' } },
  required: ['agent', 'path', 'target', 'jobs'],
}
const TAKE = {
  type: 'object',
  properties: { take: { type: 'string' }, commit: { type: 'string' }, slots: { type: 'array', items: SLOT } },
  required: ['take', 'commit', 'slots'],
}
const takeStep = (commit, names, file) => 'run {{command}} worktree take --at ' + commit + ' ' +
  names.map((n) => '--agent ' + n).join(' ') + ' --json from the project root, its stdout ' +
  'redirected to ' + file + ', and return the JSON that file holds, exactly, as take'
const slotOf = (t, name) => {
  const s = t.slots.find((x) => x.agent === name)
  if (!s) throw new Error('the take ' + t.take + ' holds no slot for ' + name)
  return s
}
const worktreeLine = (s, of) => 'Your worktree, detached at ' + of + ': ' + s.path + '; before a ' +
  'command that builds, run: export CARGO_TARGET_DIR=' + s.target + ' CARGO_BUILD_JOBS=' + s.jobs
// Every take this run leased or read back, which the session releases once the pass's findings
// have their outcomes; a step that fails names them, since the run then writes no report.
const takes = []
const leased = () => (takes.length ? '; takes leased: ' + takes.join(', ') : '')

const ENTRY = {
  type: 'object',
  properties: { ref: { type: 'string' }, name: { type: 'string' }, file: { type: 'string' }, line: { type: 'number' } },
  required: ['ref'],
}
const ENTRIES = {
  type: 'object',
  properties: {
    components: {
      type: 'array',
      items: { type: 'object', properties: { name: { type: 'string' }, entries: { type: 'array', items: ENTRY } }, required: ['name', 'entries'] },
    },
    sample: { type: 'array', items: ENTRY },
    take: TAKE,
  },
  required: ['components', 'sample'],
}
const GROUPS = {
  type: 'object',
  properties: {
    groups: {
      type: 'array',
      items: {
        type: 'object',
        properties: { label: { type: 'string' }, components: { type: 'array', items: { type: 'string' } }, entries: { type: 'array', items: ENTRY } },
        required: ['label', 'components', 'entries'],
      },
    },
    sample: { type: 'array', items: ENTRY },
  },
  required: ['groups', 'sample'],
}
const RESTORED = {
  type: 'object',
  properties: Object.assign({ preflightTake: TAKE, setupTake: TAKE }, GROUPS.properties),
  required: ['groups', 'sample', 'preflightTake', 'setupTake'],
}
const JUDGED = {
  type: 'object',
  properties: {
    judged: {
      type: 'array',
      items: { type: 'object', properties: { entry: { type: 'string' }, verdict: { type: 'string', enum: ['conforms', 'fails'] } }, required: ['entry', 'verdict'] },
    },
  },
  required: ['judged'],
}
const CALIBRATED = {
  type: 'object',
  properties: { path: { type: 'string' }, proposed: { type: 'number' }, bothReadings: { type: 'number' } },
  required: ['path', 'proposed', 'bothReadings'],
}
const VERDICTS = {
  type: 'object',
  properties: {
    path: { type: 'string' }, verified: { type: 'number' }, refuted: { type: 'number' },
    plausible: { type: 'number' }, bearsOnRuling: { type: 'number' },
    bearsOnTripwire: { type: 'number' }, known: { type: 'number' }, kept: { type: 'number' },
    createdHeads: { type: 'number' },
  },
  required: ['path', 'verified', 'refuted', 'plausible', 'bearsOnRuling', 'bearsOnTripwire', 'known', 'kept', 'createdHeads'],
}
const PATH = { type: 'object', properties: { path: { type: 'string' } }, required: ['path'] }
const REPORT = { type: 'object', properties: { path: { type: 'string' }, text: { type: 'string' } }, required: ['path'] }
%% The fallback below has its home in the head of the audit method on a report step whose write
%% the harness refuses, named in words since this file cites no reference.
const REFUSED = 'Write it with a shell redirect, `cat > <path> <<\'EOF\'`, since the harness can refuse a report ' +
  'file written with its file tool. Where the harness refuses that write too, return the report ' +
  'whole in text, and path empty.'
const DONE = {
  type: 'object',
  properties: { done: { type: 'boolean' }, notes: { type: 'string' }, take: TAKE },
  required: ['done', 'notes'],
}

// An entry is named by its reference, a design head's, a principle's or a rejected entry's.
const id = (e) => e.ref
const show = (e) => e.ref

// The cut: a Component above groupSize is cut alone into groups of consecutive entries whose sizes
// differ by at most one; the others are packed whole, in the manifest's order, each into the first
// packed group it fits in. A packed group holding one Component takes that Component's name.
const cut = (components) => {
  const out = []
  for (const c of components) {
    const n = c.entries.length
    if (n === 0) continue
    if (n > groupSize) {
      const k = Math.ceil(n / groupSize)
      const base = Math.floor(n / k)
      let start = 0
      for (let g = 0; g < k; g++) {
        const size = base + (g < n % k ? 1 : 0)
        out.push({ label: c.name + '-' + (g + 1), components: [c.name], entries: c.entries.slice(start, start + size) })
        start += size
      }
    } else {
      let target = out.find((g) => g.packed && g.entries.length + n <= groupSize)
      if (!target) {
        target = { packed: true, components: [], entries: [] }
        out.push(target)
      }
      target.components.push(c.name)
      target.entries = target.entries.concat(c.entries)
    }
  }
  let p = 0
  for (const g of out) {
    if (!g.packed) continue
    g.label = g.components.length === 1 ? g.components[0] + '-1' : 'packed+' + ++p
    delete g.packed
  }
  return out
}
const total = (components) => components.reduce((t, c) => t + c.entries.length, 0)

// The judgement of an application: every entry whose text the session's application of a pass
// changed, judged after the owner's ruling, as a run of its own; it ends at its report.
if (args.from === 'application') {
  const dir = at(args.scratch, 'application')
  phase('preflight')
  const pre = await agent(lines([
    'You set up the judgement of the application of one pass of the design-record axis of a ' +
      'project audit. From the project root:',
    '- create ' + at(dir, 'preflight') + ', then ' + takeStep(args.applied, ['application'], at(dir, 'preflight', 'take.json')) + ';',
    '- work in the worktree of its one slot, the path its JSON names, for every step below;',
    '- list every design head, every principle and every rejected entry whose text differs between ' +
      args.commit + ' and ' + args.applied + ', a head the application created included and one it ' +
      'removed left out, and an entry whose only change is the target of a reference left out too, ' +
      'its words unchanged; read git diff ' + args.commit + ' ' + args.applied + ' over every ' +
      'Component\'s design home and rejected home, and the root\'s principles home, whole. Order ' +
      'them as the section take-your-group of the agent definition ' + AUDITOR + ' states, which ' +
      'you read whole, a principle among the root Component\'s entries, each as { ref, file, line }, ' +
      'a head\'s ref design@<component>@<slug>, a principle\'s principle@<slug>, a rejected ' +
      'entry\'s rejected@<component>@<slug>;',
    '- write that list, as JSON, to ' + at(dir, 'entries.json') + ', creating the directory;',
    '- run {{command}} issues and save its output to ' + at(dir, 'issues.txt') + ', and ' +
      '{{command}} tripwires to ' + at(dir, 'tripwires.txt') + '.',
    'Edit nothing else. Return the Components with their entries, the sample as an empty array, ' +
      'and the take; where the take fails, do nothing more, and return no take.',
  ]), { schema: ENTRIES, phase: 'preflight', label: 'preflight' })
  if (!pre || !pre.take) throw new Error('preflight returned ' + (pre ? 'no take' : 'nothing'))
  takes.push(pre.take.take)
  const jgroups = cut(pre.components)
  if (!jgroups.length) {
    log('the application changed no entry')
    return { report: null, groups: [], failing: 0, gaps: [], takes }
  }
  phase('setup')
  const setup = await agent(lines([
    'You set up the groups of the judgement of an application. From the project root:',
    '- write this JSON, exactly, to ' + at(dir, 'groups.json') + ':',
    JSON.stringify({ groups: jgroups, sample: [] }),
    '- ' + takeStep(args.applied, jgroups.map((g, i) => 'group-' + (i + 1)), at(dir, 'take.json')) + '.',
    'Edit nothing else. Return done true only if every command succeeded, with the take.',
  ]), { schema: DONE, phase: 'setup', label: 'setup' })
  if (!setup || !setup.done || !setup.take) throw new Error('setup failed: ' + (setup ? setup.notes : 'no return') + leased())
  takes.push(setup.take.take)
  phase('judge')
  const jfailures = []
  const judged = await parallel(jgroups.map((g, i) => () => agent(lines([
    'Application brief.',
    'Commit audited: ' + args.commit,
    'Commit of the application: ' + args.applied,
    worktreeLine(slotOf(setup.take, 'group-' + (i + 1)), 'the application'),
    'Your entries, ' + g.entries.length + ', each changed by the application:',
    g.entries.map((e, i) => (i + 1) + '. ' + show(e)).join('\n'),
    'Issues listing: ' + at(dir, 'issues.txt'),
    'Tripwires listing: ' + at(dir, 'tripwires.txt'),
    'Your directory: ' + at(dir, g.label),
    'In the return, name each entry by its reference, as listed here.',
    FROM_DISK,
  ]), { agentType: AUDITOR, schema: JUDGED, phase: 'judge', label: 'judge ' + g.label })
    .then((r) => {
      if (!r) jfailures.push('the judge of group ' + g.label + ' returned nothing')
      return { g, r }
    })))
  // An entry a judge leaves out of its return is judged by nobody, so it is named, as the drafts'
  // gaps are, rather than read as conforming.
  const jgaps = []
  for (const x of judged) {
    if (!x || !x.r) {
      jgaps.push((x ? x.g.label : 'a group') + ': no return')
      continue
    }
    const got = new Set(x.r.judged.map((j) => j.entry))
    for (const e of x.g.entries) if (!got.has(id(e))) jgaps.push(x.g.label + ': ' + show(e))
  }
  const failing = judged.filter((x) => x && x.r).reduce((t, x) => t + x.r.judged.filter((j) => j.verdict === 'fails').length, 0)
  log('judge: ' + jgroups.length + ' groups, ' + failing + ' entries failing' +
    (jgaps.length ? '; entries missing from a return: ' + jgaps.join('; ') : ''))
  // The judges' verdicts reach the report as the script holds them: a judge writes a file for a
  // failing entry and returns every verdict, so a report read from the files alone would take each
  // conforming entry for one nobody judged.
  const verdicts = judged.filter((x) => x && x.r).map((x) => ({ group: x.g.label, judged: x.r.judged }))
  const judgedCount = verdicts.reduce((t, v) => t + v.judged.length, 0)
  phase('report')
  const jreport = await agent(lines([
    'You write the report of the judgement of an application of one pass of the design-record ' +
      'axis, for the session that repairs it. Quote; do not summarise evidence. You edit nothing in ' +
      'the project.',
    'Every verdict the judges returned, per group: ' + JSON.stringify(verdicts),
    'Read every file under ' + dir + ' that the judges wrote.',
    'Write ' + at(dir, 'report.md') + ': per failing entry, the rule or the failure mode of an edit ' +
      'it fails, the words quoted, the tripwire or issue it leaves false, and the repair the judge ' +
      'proposes; then these counts, copied as given: ' + total(pre.components) + ' entries listed, ' +
      judgedCount + ' verdicts returned, ' + failing + ' failing; each entry missing from a return, ' +
      'which nobody judged' + (jgaps.length ? ': ' + jgaps.join('; ') : '') + ', and every step that ' +
      'returned nothing' + (jfailures.length ? ', among them: ' + jfailures.join('; ') : '') + '; ' +
      'and the takes of the pool this run leased, which the session releases: ' + takes.join(', ') + '.',
    'Return its path. ' + REFUSED,
  ]), { schema: REPORT, phase: 'report', label: 'report' })
  return {
    report: jreport && jreport.path ? jreport.path : null,
    reportText: jreport && jreport.text ? jreport.text : null,
    groups: jgroups.map((g) => g.label),
    failing,
    gaps: jgaps,
    takes,
  }
}

let groups = []
let sample = []
let readingSlot = null
let groupTake = null
// A group's slot, shared by its drafter and then its verifier, and its checkers' own.
const groupName = (g) => 'group-' + (groups.indexOf(g) + 1)
const checkName = (label, k) => 'check-' + (groups.findIndex((g) => g.label === label) + 1) + '-' + k
if (!args.from) {
  phase('preflight')
  const pre = await agent(lines([
    'You set up one pass of the design-record axis of a project audit. From the project root:',
    '- create ' + preflightDir + ', then ' + takeStep(args.commit, ['reading'], preflightTakeFile) + ';',
    '- work in the worktree of its one slot, the path its JSON names, for every step below;',
    '- list the entries of every Component: the Components in the order of the manifest, ' +
      'knowledge-architect.toml, the root Component first, then its components list in order; each ' +
      'Component\'s entries in the order the section take-your-group of the agent definition ' +
      AUDITOR + ' states, which you read whole in the worktree. Run the checker command {{command}} ' +
      'model for the level-three headings that end with a slug, in each Component\'s design home ' +
      'and rejected home, and in the root\'s principles home, a principle among the root ' +
      'Component\'s entries. Give each as { ref, file, line }, a head\'s ref ' +
      'design@<component>@<slug>, a principle\'s principle@<slug>, a rejected entry\'s ' +
      'rejected@<component>@<slug>;',
    '- write that list, as JSON, to ' + at(preflightDir, 'entries.json') + ', creating the directory;',
    args.sample ? '' : '- choose the calibration sample: about five entries, from different ' +
      'Components where there are several, in the same shape;',
    '- run {{command}} issues and save its output to ' + at(preflightDir, 'issues.txt') + ', and ' +
      '{{command}} tripwires to ' + at(preflightDir, 'tripwires.txt') + ';',
    '- save the messages of the commits of the range ' + args.history + ', with git log ' +
      '--format="=== %h %s%n%n%b", to ' + at(preflightDir, 'history.txt') + ';',
    '- save the report file of every earlier pass of this axis, of any audit, found by its path, ' +
      'with git log -p --diff-filter=A --format="=== %h %s" ' + args.commit + ' -- ' +
      '"docs/audit-reports/*-design-record-axis-pass-*.md", to ' + at(preflightDir, 'reports.txt') + '.',
    'Edit nothing else. Return the Components with their entries, the sample' +
      (args.sample ? ' as an empty array' : '') + ', and the take; where the take fails, do ' +
      'nothing more, and return no take.',
  ]), { schema: ENTRIES, phase: 'preflight', label: 'preflight' })
  if (!pre || !pre.take) throw new Error('preflight returned ' + (pre ? 'no take' : 'nothing'))
  takes.push(pre.take.take)
  readingSlot = slotOf(pre.take, 'reading')
  sample = args.sample || pre.sample
  groups = cut(pre.components)
  if (!groups.length) throw new Error('preflight listed no entry')

  phase('setup')
  const checkNames = []
  for (const g of groups) for (let k = 1; k <= checkersPerGroup; k++) checkNames.push(checkName(g.label, k))
  const setup = await agent(lines([
    'You set up the groups of one pass of the design-record axis of a project audit. From the ' +
      'project root:',
    '- write this JSON, exactly, to ' + groupsFile + ', creating the directory:',
    JSON.stringify({ groups, sample }),
    '- ' + takeStep(args.commit, groups.map(groupName).concat(checkNames), setupTakeFile) + ';',
    args.kept ? '- copy the kept list ' + args.kept + ' to kept.md in each of these directories, ' +
      'creating it: ' + groups.map((g) => at(args.scratch, g.label)).join(', ') + '.' : '',
    'Edit nothing else. Return done true only if every command succeeded, with the take.',
  ]), { schema: DONE, phase: 'setup', label: 'setup' })
  if (!setup || !setup.done || !setup.take) throw new Error('setup failed: ' + (setup ? setup.notes : 'no return') + leased())
  takes.push(setup.take.take)
  groupTake = setup.take
} else {
  phase('setup')
  const back = await agent('Read ' + groupsFile + ' and return its groups and its sample exactly as ' +
    'written. Read ' + preflightTakeFile + ' and ' + setupTakeFile + ', each the JSON of a take of the ' +
    'project\'s pool of worktrees, and return each exactly as written, as preflightTake and ' +
    'setupTake.', { schema: RESTORED, phase: 'setup', label: 'groups' })
  if (!back) throw new Error('could not read ' + groupsFile + ', ' + preflightTakeFile + ' or ' + setupTakeFile)
  groups = back.groups
  sample = back.sample
  takes.push(back.preflightTake.take, back.setupTake.take)
  readingSlot = slotOf(back.preflightTake, 'reading')
  groupTake = back.setupTake
}
log('groups: ' + groups.map((g) => g.label + ' (' + g.entries.length + ')').join(', ') + '; sample: ' + sample.length)

// A sample entry's draft of record is that of the group whose listed entries hold it.
const ownerOf = (e) => {
  const g = groups.find((x) => x.entries.some((y) => id(y) === id(e)))
  return g ? g.label : 'none'
}
const sampleLines = sample.map((e) => '- ' + show(e) + ' (draft of record: group ' + ownerOf(e) + ')')

// Drafts, all groups in parallel; the calibration waits for every one.
const gaps = []
// Every step that fails or returns nothing, for the report's part 6.
const failures = []
let ofRecord = null
if (!args.from) {
  phase('drafts')
  const draftBrief = (g) => lines([
    'Drafting brief.',
    'Commit audited: ' + args.commit,
    worktreeLine(slotOf(groupTake, groupName(g)), 'that commit'),
    'Your group: ' + g.label + ', ' + g.entries.length + ' entries, in this order:',
    g.entries.map((e, i) => (i + 1) + '. ' + show(e)).join('\n'),
    'The calibration sample, which you judge exactly as your own:',
    sample.filter((e) => !g.entries.some((y) => id(y) === id(e))).map((e) => '- ' + show(e)).join('\n'),
    'Scratch directory: ' + at(args.scratch, g.label) + '. Name each draft <nn>-<slug>.md: nn its ' +
      'position, two digits, the sample following your group in its order; slug the entry\'s slug.',
    args.kept ? 'Kept list, for this re-check: ' + at(args.scratch, g.label, 'kept.md') : '',
    'In the return, name each entry by its reference, as listed here.',
    FROM_DISK,
  ])
  const drafted = await parallel(groups.map((g) => () => agent(draftBrief(g),
    { agentType: AUDITOR, schema: JUDGED, phase: 'drafts', label: 'drafts ' + g.label })
    .then((r) => ({ g, r }))))
  for (const x of drafted) {
    if (!x || !x.r) {
      failures.push('the drafts of group ' + (x ? x.g.label : '(unknown)') + ' returned nothing')
      gaps.push((x ? x.g.label : 'a group') + ': no return')
      continue
    }
    const got = new Set(x.r.judged.map((j) => j.entry))
    for (const e of x.g.entries) if (!got.has(id(e))) gaps.push(x.g.label + ': ' + show(e))
  }
  if (gaps.length) log('entries missing from a return: ' + gaps.join('; '))
  ofRecord = { conforms: 0, fails: 0 }
  for (const x of drafted) {
    if (!x || !x.r) continue
    const own = new Set(x.g.entries.map(id))
    for (const j of x.r.judged) if (own.has(j.entry)) ofRecord[j.verdict]++
  }
}

// Calibration: one auditor compares the sample's verdicts across the groups.
if (!args.from || args.from === 'calibration') {
  phase('calibration')
  const cal = await agent(lines([
    'Calibration brief.',
    'Commit audited: ' + args.commit,
    worktreeLine(readingSlot, 'that commit'),
    'The drafters\' scratch directories: ' + groups.map((g) => at(args.scratch, g.label)).join(', '),
    'The sample:',
    sampleLines.join('\n'),
    'Your directory: ' + at(args.scratch, 'calibration') + '; write calibration.md there.',
    FROM_DISK,
  ]), { agentType: AUDITOR, schema: CALIBRATED, phase: 'calibration', label: 'calibration' })
  if (!cal) {
    failures.push('the calibration returned nothing, so the verifiers had no calibration file')
    log('calibration returned nothing')
  }
}

// Verify: one auditor per group, each given the calibration.
phase('verify')
const verifyBrief = (g) => lines([
  'Verify brief.',
  'Commit audited: ' + args.commit,
  worktreeLine(slotOf(groupTake, groupName(g)), 'that commit'),
  'The drafts to verify: the group ' + g.label + ', in ' + at(args.scratch, g.label) + ', its ' +
    'entries ' + show(g.entries[0]) + ' to ' + show(g.entries[g.entries.length - 1]) + '.',
  'The sample, each entry with the group whose draft is of record:',
  sampleLines.join('\n'),
  'The calibration file: ' + calibrationFile,
  'Your directory: ' + at(args.scratch, 'verify', g.label),
  args.kept ? 'Kept list: ' + at(args.scratch, g.label, 'kept.md') : '',
  'Issues listing: ' + at(preflightDir, 'issues.txt'),
  'Tripwires listing: ' + at(preflightDir, 'tripwires.txt'),
  'The commit messages of the audit\'s earlier passes: ' + at(preflightDir, 'history.txt') +
    '; the report file of every earlier pass of this axis, of any audit, with the owner\'s ' +
    'rulings: ' + at(preflightDir, 'reports.txt'),
  args.previous ? 'For this re-check, the commit the previous pass audited: ' + args.previous : '',
  FROM_DISK,
])
const checkBrief = (label, k) => lines([
  'Check brief.',
  'Commit audited: ' + args.commit,
  worktreeLine(slotOf(groupTake, checkName(label, k)), 'that commit'),
  'The group ' + label + ': its drafts in ' + at(args.scratch, label) + ', its verdicts in ' +
    at(args.scratch, 'verify', label, 'verdicts.md'),
  'Your directory: ' + at(args.scratch, 'check', label) + '; write check-' + k + '.md there.',
  checkersPerGroup > 1 ? 'Other checkers judge the same heads; your check is one alternative.' : '',
  FROM_DISK,
])
// Each group's verifier hands to its checkers as soon as it returns: for a group with a verified
// finding that creates a head, checkersPerGroup auditors, whose checks are alternatives.
const ks = Array.from({ length: checkersPerGroup }, (_, i) => i + 1)
const results = (await pipeline(groups,
  (g) => agent(verifyBrief(g), { agentType: AUDITOR, schema: VERDICTS, phase: 'verify', label: 'verify ' + g.label })
    .then((v) => {
    if (!v) failures.push('the verifier of group ' + g.label + ' returned nothing')
    return v ? Object.assign({ label: g.label }, v) : null
  }),
  (v, g) => (v && v.createdHeads > 0
    ? parallel(ks.map((k) => () => agent(checkBrief(g.label, k),
      { agentType: AUDITOR, schema: PATH, phase: 'check', label: 'check ' + g.label + '-' + k })))
      .then((cs) => {
        if (cs.some((c) => !c)) failures.push('a checker of group ' + g.label + ' returned nothing')
        return Object.assign({ checks: cs.filter(Boolean).length }, v)
      })
    : (v ? Object.assign({ checks: 0 }, v) : null)),
)).filter(Boolean)
const verdicts = results
const sum = (k) => verdicts.reduce((t, v) => t + v[k], 0)
log('verify: ' + verdicts.length + ' of ' + groups.length + ' groups verified; ' + sum('verified') +
  ' verified, ' + sum('refuted') + ' refuted, ' + sum('plausible') + ' plausible, ' +
  sum('bearsOnRuling') + ' bearing on a ruling, ' + sum('bearsOnTripwire') + ' bearing on a tripwire, ' +
  sum('known') + ' known, ' + sum('kept') + ' kept, ' + sum('createdHeads') + ' creating heads; ' +
  sum('checks') + ' checks')

%% The reason below has its home in the head of the audit method on every count a run holds being
%% computed by its saved workflow, named in words since this file cites no reference.
// The counts the report copies: the script holds each exactly, so no agent takes one by reading.
const all = groups.reduce((t, g) => t.concat(g.entries), [])
const perComponent = {}
// A principle's reference names no anchor: it is counted under the principles home.
for (const e of all) {
  const c = e.ref.startsWith('principle@') ? 'principles home' : e.ref.split('@')[1]
  perComponent[c] = (perComponent[c] || 0) + 1
}
const countLines = [
  'entries: ' + all.length + ', of which ' + all.filter((e) => e.ref.startsWith('design@')).length +
    ' design heads, ' + all.filter((e) => e.ref.startsWith('principle@')).length + ' principles and ' +
    all.filter((e) => e.ref.startsWith('rejected@')).length + ' rejected ' +
    'entries; per Component: ' + Object.keys(perComponent).map((c) => c + ' ' + perComponent[c]).join(', '),
  ofRecord
    ? 'drafts of record: ' + ofRecord.conforms + ' conforming, ' + ofRecord.fails + ' failing'
    : 'drafts of record: not held, since this run restarted from its files; count them from the drafts',
  'verifiers: ' + verdicts.length + ' of ' + groups.length + ' groups returned; ' + sum('verified') +
    ' verified, ' + sum('refuted') + ' refuted, ' + sum('plausible') + ' plausible, ' +
    sum('bearsOnRuling') + ' bearing on a ruling, ' + sum('bearsOnTripwire') + ' bearing on a ' +
    'tripwire, ' + sum('known') + ' known, ' + sum('kept') + ' kept, ' + sum('createdHeads') +
    ' creating heads; ' + sum('checks') + ' checks',
]

// Cross-check.
phase('cross-check')
const cross = at(args.scratch, 'cross-check', 'cross-check.md')
await agent(lines([
  'You cross-check the verified findings of one pass of the design-record axis of a project audit, ' +
    'at commit ' + args.commit + ', in the worktree ' + readingSlot.path + '. You edit nothing in the ' +
    'project, and write only ' + cross + '.',
  'Read every verdicts.md under ' + at(args.scratch, 'verify') + ' and the drafts they name, every ' +
    'check under ' + at(args.scratch, 'check') + ', the calibration file ' + calibrationFile + ', and ' +
    'the outcome table of ' + SECTION + '. A sample entry\'s finding is its draft of record only:',
  sampleLines.join('\n'),
  'Write ' + cross + ' in three parts:',
  '1. the overlap map: every pair of verified findings that edit one paragraph or one slug, every ' +
    'rename whose citing sites another finding edits, and every split, merge or move whose ' +
    'rejected entry or citing head another group drafted;',
  '2. the stale entries: each tripwire and each issue that cites a head some verified finding ' +
    'edits, read whole with the checker command {{command}} show, and whether the edit leaves it ' +
    'false;',
  '3. for each verified or plausible finding, the outcome you propose under the outcome table, ' +
    'with its reason, for the session to decide.',
  'Return its path.',
]), { schema: PATH, phase: 'cross-check', label: 'cross-check' })
  .then((c) => {
    if (!c) failures.push('the cross-check returned nothing')
    return c
  })

// Report.
phase('report')
const report = await agent(lines([
  'You write the report of one pass of the design-record axis of a project audit, for the session ' +
    'that verifies it and discusses it with the owner. Quote; do not summarise evidence. You edit ' +
    'nothing in the project.',
  'Read: every return.md under ' + args.scratch + ', the calibration file ' + calibrationFile +
    ', every verdicts.md under ' + at(args.scratch, 'verify') + ' and the drafts they name, every ' +
    'check under ' + at(args.scratch, 'check') + ', and the cross-check ' + cross + '.',
  'The groups: ' + groups.map((g) => g.label + ', ' + show(g.entries[0]) + ' to ' +
    show(g.entries[g.entries.length - 1]) + ', ' + g.entries.length + ' entries').join('; ') + '.',
  'The sample, each entry with the group whose draft is of record:',
  sampleLines.join('\n'),
  gaps.length ? 'Entries missing from a return: ' + gaps.join('; ') + '.' : '',
  'The run\'s counts, which the script computed:',
  countLines.map((l) => '- ' + l).join('\n'),
  'Write ' + at(args.scratch, 'report', 'report.md') + ' in six parts:',
  '1. the header: the commit audited, ' + args.commit + '; the takes of the pool of worktrees ' +
    'this run leased or read back, which the session releases, ' + takes.join(', ') + '; the agents of each step; each group ' +
    'with its first and last entry; the run\'s counts above, copied as given; for a re-check, the ' +
    'counts the section record-of-an-audit of the skill knowledge-architect-project-audit asks of ' +
    'a pass, the owner-list one as the cross-check proposes it; each entry missing from a return; each refuted draft with its reason;',
  '2. the calibration: per sample entry, each group\'s verdict, the proposed reading and the ' +
    'sentence of the rule it rests on, quoted, or the two readings the rule admits; and the drafts ' +
    'the verifiers judged again under a proposed reading;',
  '3. the findings, grouped by the outcome the cross-check proposes, those applied in the branch by ' +
    'Component and file: per finding, the entry, the rule failed, the quoted evidence, the edit ' +
    'before and after, the verifier verdict and note, old or new text for a re-check, and the ' +
    'checks beside each head it creates;',
  '4. the overlap map and the stale entries;',
  '5. the draft of the owner list, grouped by kind, its labels left for the session to number;',
  '6. what the run did not decide: the plausible verdicts, the notes the drafts give of a head ' +
    'false of the code, the "Met outside the task" notes of the returns, and every step that ' +
    'failed or returned nothing' + (failures.length ? ', among them: ' + failures.join('; ') : '') + '.',
  'Return its path. ' + REFUSED,
]), { schema: REPORT, phase: 'report', label: 'report' })

return {
  report: report && report.path ? report.path : null,
  reportText: report && report.text ? report.text : null,
  groups: groups.map((g) => g.label),
  groupsVerified: verdicts.length,
  checks: sum('checks'),
  gaps,
  takes,
}
