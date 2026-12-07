//! `worklist --verify` and `--check`: every report judged against `agents.txt`, `work.txt` and the
//! snapshot, and, where every report passes, the verdict files, the lines and the closing sections
//! written. It reads no model, per `design@query@verify-reads-the-snapshot-and-no-model`.

use super::format::{
    actions, fenced, parse_agents, parse_searched, parse_snapshot, parse_work, verdicts, Agents,
    Listed, Searched, Shown, Work, AGENTS_FILE, CHANGED_MARK, DECIDED, GRADED_ABOVE, MET_OUTSIDE,
    QUOTE_WORDS, REPORT_FILE, SHOWN_FILE, WORK_FILE,
};
use crate::output::outln;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// A passing `--verify` writes one verdict file per subject of the work,
/// `verdicts-<subject>.md`: every verdict but `unrelated` against that subject, each act verdict
/// with its entry's text, then each light verdict as its line.
pub(super) const VERDICTS_PREFIX: &str = "verdicts-";
pub(super) const VERDICTS_SUFFIX: &str = ".md";
/// The two parts of a verdict file, each heading written even where its part is empty: the act
/// verdicts whole, then the light verdicts as their lines.
pub(super) const ACT_PART: &str = "## Act verdicts";
pub(super) const LIGHT_PART: &str = "## Light verdicts";
/// A passing `--verify` writes the lines a commit message owes, one per entry given a verdict
/// other than `unrelated`: its reference, its verdict and its action.
pub(super) const GENERATED_LINES_FILE: &str = "generated-lines.md";
/// At a design audit, in place of the generated lines: every verdict but `constrains` and
/// `unrelated`, with its entry's text, and the line of each entry given a verdict other than
/// `unrelated`, under the citation of the plan document and the subject of the `--since` commit.
pub(super) const GAPS_FILE: &str = "gaps.md";
pub(super) const FIT_LINES_FILE: &str = "fit-lines.md";
/// A passing `--verify` writes, at every occasion, an audit included, the closing sections of
/// every report, `## Decided` and `## Met outside the task`, one agent after another in the order
/// of `agents.txt`, for the session that dispatched the search to carry into its own.
pub(super) const CLOSING_SECTIONS_FILE: &str = "closing-sections.md";
/// The marks of a seed's and of a pull-in's line in `generated-lines.md` and `fit-lines.md`.
pub(super) const SEED_LINE_MARK: &str = "seed";
pub(super) const PULL_IN_LINE_MARK: &str = "pull-in";
/// Check every report of the directory against `agents.txt`, `work.txt` and the snapshot, and,
/// when every report passes, write the verdict files, the generated lines, or at an audit the gaps
/// and the fit lines, and the closing sections of the reports.
///
/// It reads no model: what each agent was given is what `agents.txt` says, the subjects are what
/// `work.txt` lists, and each entry's text is what `--out` wrote into the snapshot, so the check
/// and the outputs hold whatever the tree has become since. Every output of a previous run is
/// removed before anything is judged, so a run that fails, or stops on a file it cannot read,
/// leaves none a session could take for this one's, unless a removal fails, as `worklist` says.
pub(super) fn verify(dir: &Path) -> Result<ExitCode, String> {
    remove_outputs(dir)?;
    let list = read_list(dir)?;
    let Judged {
        findings,
        given,
        closing,
    } = judge_reports(dir, &list, None)?;
    for finding in &findings {
        outln!("{finding}");
    }
    if findings.is_empty() {
        let List {
            agents,
            order,
            work,
            snapshot,
            searched,
        } = &list;
        let out = outputs(order, agents, &given, snapshot, work, searched);
        let (sections, reports) = closing_sections(order, &closing);
        let mut files = out.files;
        files.push((CLOSING_SECTIONS_FILE.to_string(), sections));
        write_all(dir, &files)?;
        for (subject, count, acts) in &out.counts {
            outln!(
                "{count} verdicts against {subject}, {acts} of them act verdicts, in {}",
                dir.join(verdicts_file(subject)).display()
            );
        }
        let lines_file = match out.gaps {
            Some(gaps) => {
                outln!("{gaps} gaps in {}", dir.join(GAPS_FILE).display());
                FIT_LINES_FILE
            }
            None => GENERATED_LINES_FILE,
        };
        outln!("{} lines in {}", out.lines, dir.join(lines_file).display());
        outln!(
            "{reports} reports in {}",
            dir.join(CLOSING_SECTIONS_FILE).display()
        );
        outln!("PASSED: every report gives every entry it was given one verdict");
        Ok(ExitCode::SUCCESS)
    } else {
        outln!("FAILED: {} findings above", findings.len());
        Ok(ExitCode::FAILURE)
    }
}

/// Judge the one report of `agent_dir`, an `agent-<n>` directory of a work list, against the
/// `agents.txt`, `work.txt` and snapshot of the directory that holds it, and print its findings.
///
/// It judges by the same function as `verify`, so a report it passes passes `verify`'s judgement
/// of that report and a report it fails gives the same findings there, per
/// `design@query@worklist-check-judges-one-report`: one judgement, which a searcher runs
/// on its own report before it returns while the other agents of the list still fill theirs. So
/// it writes and removes no file, the outputs of an earlier `verify` included, and judges no
/// other agent's report.
pub(super) fn check(agent_dir: &Path) -> Result<ExitCode, String> {
    let agent = agent_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| {
            format!(
                "{}: not an agent directory `agent-<n>` of a work list",
                agent_dir.display()
            )
        })?;
    let dir = agent_dir.parent().unwrap_or(Path::new(""));
    let list = read_list(dir)?;
    if !list.agents.contains_key(&agent) {
        return Err(format!(
            "{}: {} names no agent `{agent}`: give an agent directory `--out` wrote. Nothing was \
             judged.",
            agent_dir.display(),
            dir.join(AGENTS_FILE).display()
        ));
    }
    let Judged { findings, .. } = judge_reports(dir, &list, Some(&agent))?;
    for finding in &findings {
        outln!("{finding}");
    }
    if findings.is_empty() {
        outln!("PASSED: the report of {agent} gives every entry it was given one verdict");
        Ok(ExitCode::SUCCESS)
    } else {
        outln!("FAILED: {} findings above", findings.len());
        Ok(ExitCode::FAILURE)
    }
}

/// What `--out` wrote into a work list's directory, read back: the entries each agent was given,
/// in the order of `agents.txt`, the work, and the snapshot of every entry's text.
pub(super) struct List {
    pub(super) agents: BTreeMap<String, BTreeMap<String, Listed>>,
    // The order of `agents.txt`, which the outputs keep: the map above sorts `agent-10`
    // before `agent-2`.
    pub(super) order: Vec<(String, String)>,
    pub(super) work: Work,
    pub(super) snapshot: BTreeMap<String, Shown>,
    /// What the snapshot records of the search: its seeds and its pull-ins, which the lines mark.
    pub(super) searched: Searched,
}

/// Read `agents.txt`, `work.txt` and `shown.md` of `dir`, or `Err` naming the first file it cannot
/// read or parse, and a snapshot that lacks an entry `agents.txt` lists.
pub(super) fn read_list(dir: &Path) -> Result<List, String> {
    let list_path = dir.join(AGENTS_FILE);
    let text =
        std::fs::read_to_string(&list_path).map_err(|e| format!("{}: {e}", list_path.display()))?;
    let Agents {
        by_agent: agents,
        order,
    } = parse_agents(&text).map_err(|e| format!("{}{e}", list_path.display()))?;
    let work_path = dir.join(WORK_FILE);
    let work = parse_work(
        &std::fs::read_to_string(&work_path)
            .map_err(|e| format!("{}: {e}", work_path.display()))?,
    )
    .map_err(|e| format!("{}{e}", work_path.display()))?;
    let shown_path = dir.join(SHOWN_FILE);
    let shown = std::fs::read_to_string(&shown_path).map_err(|e| {
        format!(
            "{}: {e}: the snapshot `--out` writes cannot be read: run `--out` again into a new \
             directory. Nothing was judged.",
            shown_path.display()
        )
    })?;
    let searched = parse_searched(&shown).map_err(|e| {
        format!(
            "{}{e}: run `--out` again into a new directory. Nothing was judged.",
            shown_path.display()
        )
    })?;
    let snapshot = parse_snapshot(&shown).map_err(|e| {
        format!(
            "{}: {e}: run `--out` again into a new directory. Nothing was judged.",
            shown_path.display()
        )
    })?;
    let mut missing: Vec<&str> = order
        .iter()
        .map(|(_, r)| r.as_str())
        .filter(|r| !snapshot.contains_key(*r))
        .collect();
    missing.dedup();
    if !missing.is_empty() {
        return Err(format!(
            "{} lacks {}, which {AGENTS_FILE} lists: run `--out` again into a new directory. \
             Nothing was judged.",
            shown_path.display(),
            missing.join(", ")
        ));
    }
    Ok(List {
        agents,
        order,
        work,
        snapshot,
        searched,
    })
}

/// What the reports judged hold.
pub(super) struct Judged {
    /// Every finding on them.
    pub(super) findings: Vec<String>,
    /// Each verdict, by its agent and its entry's reference.
    pub(super) given: BTreeMap<(String, String), Verdict>,
    /// Each agent's closing text, by its agent, as [`closing_text`] cuts it.
    pub(super) closing: BTreeMap<String, String>,
}

/// Judge the report of every agent of `list`, or of `only` alone, or `Err` for a report it cannot
/// read or a line it cannot parse.
pub(super) fn judge_reports(dir: &Path, list: &List, only: Option<&str>) -> Result<Judged, String> {
    let List {
        agents,
        work,
        snapshot,
        ..
    } = list;
    let mut findings: Vec<String> = Vec::new();
    let mut given: BTreeMap<(String, String), Verdict> = BTreeMap::new();
    let mut closing: BTreeMap<String, String> = BTreeMap::new();
    for (agent, listed) in agents {
        if only.is_some_and(|o| o != agent) {
            continue;
        }
        let rel = PathBuf::from(agent).join(REPORT_FILE);
        let path = dir.join(&rel);
        let report =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (found, verdicts) = judge_report(
            &rel.display().to_string(),
            agent,
            &report,
            listed,
            &work.subjects,
            snapshot,
        )
        .map_err(|at| {
            format!(
                "{}/{at}: not a line `- <reference> | verdict: <verdict> | against: <subjects, \
                 or -> | action: <action> | owner-question: <text, or nothing> | quote: <text> \
                 | reason: <text>`, its fields in this order, with ` | quote:` once before the \
                 reason and ` | reason:` once",
                dir.display()
            )
        })?;
        findings.extend(found);
        for (reference, verdict) in verdicts {
            given.insert((agent.clone(), reference), verdict);
        }
        closing.insert(agent.clone(), closing_text(&report).to_string());
    }
    Ok(Judged {
        findings,
        given,
        closing,
    })
}

/// The closing section whose heading `line` is, its trailing spaces trimmed, or `None` where it is
/// none: the line at which a report's verdict lines end, and its closing text starts, and the test
/// of each section a report owes.
pub(super) fn closing_heading(line: &str) -> Option<&'static str> {
    [DECIDED, MET_OUTSIDE]
        .into_iter()
        .find(|heading| line.trim_end() == *heading)
}

/// The closing text of `report`: from its first closing section's heading, whichever comes first,
/// to its end, trailing whitespace trimmed; empty where it holds neither heading, which
/// `judge_report` reports.
pub(super) fn closing_text(report: &str) -> &str {
    let mut at = 0;
    for line in report.split_inclusive('\n') {
        if closing_heading(line).is_some() {
            return report[at..].trim_end();
        }
        at += line.len();
    }
    ""
}

/// Judge one agent's report, `report`, the agent named `agent` and its file `rel`, against the
/// entries `listed` gives it: every finding, and each verdict by its entry's reference, or `Err`
/// with the `<rel>:<line>` of the first line it cannot parse.
///
/// The verdict lines end at the first of the two closing sections, whatever their order, since a
/// section's own lines may be list items; both sections are owed. A `graded above` line names an
/// entry graded under an earlier cluster of the same agent. Each entry the agent was given owes
/// exactly one verdict.
pub(super) fn judge_report(
    rel: &str,
    agent: &str,
    report: &str,
    listed: &BTreeMap<String, Listed>,
    subjects: &[String],
    snapshot: &BTreeMap<String, Shown>,
) -> Result<(Vec<String>, BTreeMap<String, Verdict>), String> {
    let mut findings: Vec<String> = Vec::new();
    let mut verdicts: BTreeMap<String, Verdict> = BTreeMap::new();
    let mut graded: BTreeMap<String, usize> = BTreeMap::new();
    for (n, line) in report.lines().enumerate() {
        let at = format!("{rel}:{}", n + 1);
        if closing_heading(line).is_some() {
            break;
        }
        let Some(rest) = line.strip_prefix("- ") else {
            continue;
        };
        let (reference, fields) = rest.split_once(" | ").unwrap_or((rest, ""));
        if fields == GRADED_ABOVE {
            if !listed.contains_key(reference) {
                findings.push(format!("{at}  {reference} is not an entry of {agent}"));
            }
            continue;
        }
        let Some(parsed) = parse_fields(fields) else {
            return Err(at);
        };
        *graded.entry(reference.to_string()).or_default() += 1;
        let Some(entry) = listed.get(reference) else {
            findings.push(format!("{at}  {reference} is not an entry of {agent}"));
            continue;
        };
        let body = snapshot.get(reference).map_or("", |s| own_body(&s.own));
        findings.extend(judge(&at, reference, entry, &parsed, subjects, body));
        verdicts.insert(reference.to_string(), parsed);
    }
    for section in [DECIDED, MET_OUTSIDE] {
        if !report.lines().any(|l| closing_heading(l) == Some(section)) {
            findings.push(format!(
                "{rel}  no section `{section}`: close the report with `{DECIDED}` then \
                 `{MET_OUTSIDE}`, each empty where there is nothing"
            ));
        }
    }
    for reference in listed.keys() {
        match graded.get(reference) {
            None => findings.push(format!(
                "{rel}  {reference} is given to {agent} and has no verdict"
            )),
            Some(&count) if count > 1 => {
                findings.push(format!("{rel}  {reference} is given {count} verdicts"))
            }
            _ => {}
        }
    }
    Ok((findings, verdicts))
}

/// The name of the verdict file of `subject`.
pub(super) fn verdicts_file(subject: &str) -> String {
    format!("{VERDICTS_PREFIX}{subject}{VERDICTS_SUFFIX}")
}

/// Remove every output a previous `--verify` wrote into `dir`: each verdict file, the generated
/// lines, the gaps file, the fit lines and the closing sections.
pub(super) fn remove_outputs(dir: &Path) -> Result<(), String> {
    let listing = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in listing {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let output = [
            GENERATED_LINES_FILE,
            GAPS_FILE,
            FIT_LINES_FILE,
            CLOSING_SECTIONS_FILE,
        ]
        .contains(&name.as_str())
            || (name.starts_with(VERDICTS_PREFIX) && name.ends_with(VERDICTS_SUFFIX));
        if output {
            let path = entry.path();
            // The removal stops at the first file it cannot remove.
            std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// What keeps a quotation's words from being a run of the body's, for the message that refuses it:
/// the first word that is no whole word of the body, with a body word holding it where one does,
/// as a word cut from its punctuation is; or, every word being one of the body's, that they do not
/// stand there in this order.
pub(super) fn quotation_miss(quote: &[&str], body: &[&str]) -> String {
    let Some(word) = quote.iter().find(|w| !body.contains(w)) else {
        return "each of its words is in the text, but not in this order".to_string();
    };
    match body.iter().find(|b| b.contains(word)) {
        Some(whole) => format!("its word `{word}` is part of the word `{whole}` there"),
        None => format!("its word `{word}` is not in the text"),
    }
}

/// An entry's own body: its own text in the snapshot without its first line, the
/// `<reference>  <site>` line `show` prints above the body.
pub(super) fn own_body(own: &str) -> &str {
    own.split_once('\n').map(|(_, body)| body).unwrap_or("")
}

/// What a passing `--verify` writes from the verdicts, before any write: each file's name and
/// text, the count of verdicts in each subject's verdict file and of the act verdicts among them,
/// in the order of `work.txt`, the count of generated lines, or of fit lines at an audit, and at an
/// audit the count of gaps. `verify` adds `closing-sections.md`, from [`closing_sections`], to the
/// files, so that `write_all` writes every output or none.
pub(super) struct Outputs {
    pub(super) files: Vec<(String, String)>,
    pub(super) counts: Vec<(String, usize, usize)>,
    pub(super) lines: usize,
    pub(super) gaps: Option<usize>,
}

/// One subject's verdict file as `outputs` builds it: its act part and its light part, each
/// without its heading, the count of its verdicts and that of its act verdicts.
pub(super) struct VerdictFile {
    pub(super) subject: String,
    pub(super) act: String,
    pub(super) light: String,
    pub(super) count: usize,
    pub(super) acts: usize,
}

/// Whether a verdict other than `unrelated` is an act verdict, which a verdict file gives whole,
/// rather than a light one, which it gives as its line: every verdict but `constrains` and
/// `touches`, every action but `respect` and `none`, and any verdict with an owner-question, since
/// putting the question to the owner is an act of the session. The rest, `constrains` or `touches`
/// with `respect` or `none` and no owner-question, ask the work only to keep within the sentence
/// quoted, which the line carries with its reason, per `design@query@verdicts-split-by-action`.
pub(super) fn is_act(verdict: &Verdict) -> bool {
    !(matches!(verdict.verdict.as_str(), "constrains" | "touches")
        && matches!(verdict.action.as_str(), "respect" | "none")
        && verdict.owner_question.is_empty())
}

/// The outputs of passing reports.
///
/// Each subject's verdict file, `verdicts-<subject>.md`, holds every verdict but `unrelated` whose
/// `against` names the subject, once where it names the subject twice, in two parts, each under
/// its heading, `## Act verdicts` then `## Light verdicts`, and each in the order of `agents.txt`.
/// Every verdict starts with its entry's `===` line, carrying the changed-since mark where
/// `agents.txt` gives it, then the agent's verdict line, which holds the quotation and the reason.
/// An act verdict, as [`is_act`] tells it, adds the entry's own text and its inbound list from the
/// snapshot, each fenced, so that a heading of the text reads as no section of the file; a light
/// verdict adds nothing. A verdict `against: -` is in no verdict file. A subject no verdict names
/// still gets its file, which then holds its heading and the two part headings alone, so a session
/// tells a subject nothing bears on from one whose file is missing. The two parts are
/// `design@query@verdicts-split-by-action`'s.
///
/// `generated-lines.md` holds one line per entry given a verdict other than `unrelated`, in the
/// same order, `` - `<reference>`: <verdict>, <action>. ``, or, for a seed or a pull-in that
/// `searched` lists, `` - `<reference>` (seed): <verdict>, <action>. `` or
/// `` - `<reference>` (pull-in): <verdict>, <action>. ``, a seed that is also a pull-in marked as a
/// seed, so that a reader of the lines tells what the search was given from what it reached. Its
/// reference is backticked so that `cargo klarch commits` judges it in the message it is pasted
/// into; it carries no quotation and no reason, per `design@query@occasion-shaped-output`.
///
/// At a design audit, where `work` names a plan document, `gaps.md` and `fit-lines.md` take the
/// place of `generated-lines.md`. `gaps.md` holds every verdict but `constrains` and `unrelated`,
/// whatever subjects its `against` names, each whole, as a verdict file gives an act verdict, a
/// light `touches` verdict included, since the audit reads every gap, whatever subject it names:
/// each is sorted by the plan-execution skill's four sorts. `fit-lines.md` holds the
/// generated lines under one line citing the plan document whole and naming the `--since` commit
/// by its subject, where `work` gives one, so the audit's message carries them as written.
///
/// Every reference of `order` with a verdict in `given` is in `snapshot`, as `verify` checks
/// before judging.
pub(super) fn outputs(
    order: &[(String, String)],
    agents: &BTreeMap<String, BTreeMap<String, Listed>>,
    given: &BTreeMap<(String, String), Verdict>,
    snapshot: &BTreeMap<String, Shown>,
    work: &Work,
    searched: &Searched,
) -> Outputs {
    let mut gaps = String::from("# The gaps: every verdict but `constrains` and `unrelated`\n");
    let mut gap_count = 0;
    let mut files: Vec<VerdictFile> = work
        .subjects
        .iter()
        .map(|s| VerdictFile {
            subject: s.clone(),
            act: String::new(),
            light: String::new(),
            count: 0,
            acts: 0,
        })
        .collect();
    let mut lines: Vec<String> = Vec::new();
    for (agent, reference) in order {
        let Some(verdict) = given.get(&(agent.clone(), reference.clone())) else {
            continue;
        };
        if verdict.verdict == "unrelated" {
            continue;
        }
        let mark = if searched.seeds.contains(reference) {
            format!(" ({SEED_LINE_MARK})")
        } else if searched.pull_ins.contains(reference) {
            format!(" ({PULL_IN_LINE_MARK})")
        } else {
            String::new()
        };
        let line = format!(
            "- `{reference}`{mark}: {}, {}.",
            verdict.verdict, verdict.action
        );
        lines.push(line);
        let changed = agents
            .get(agent)
            .and_then(|l| l.get(reference))
            .is_some_and(|l| l.changed);
        let shown = &snapshot[reference];
        let mark = if changed {
            format!("  {CHANGED_MARK}")
        } else {
            String::new()
        };
        let light = format!("\n=== {reference}{mark}\n{agent}: {}\n", verdict.line());
        let block = format!(
            "{light}\n{}\n{}",
            fenced("text", &shown.own),
            fenced("text", &shown.inbound)
        );
        let act = is_act(verdict);
        if verdict.verdict != "constrains" {
            gaps.push_str(&block);
            gap_count += 1;
        }
        let mut named: Vec<&str> = Vec::new();
        for subject in verdict.against.iter().flatten() {
            if named.contains(&subject.as_str()) {
                continue;
            }
            named.push(subject);
            if let Some(file) = files.iter_mut().find(|f| &f.subject == subject) {
                if act {
                    file.act.push_str(&block);
                    file.acts += 1;
                } else {
                    file.light.push_str(&light);
                }
                file.count += 1;
            }
        }
    }
    let mut written: Vec<(String, String)> = files
        .iter()
        .map(|f| {
            (
                verdicts_file(&f.subject),
                format!(
                    "# The verdicts against `{}`\n\n{ACT_PART}\n{}\n{LIGHT_PART}\n{}",
                    f.subject, f.act, f.light
                ),
            )
        })
        .collect();
    let generated: String = lines.iter().map(|l| format!("{l}\n")).collect();
    match &work.spec {
        Some(citation) => {
            let since = match &work.since {
                Some(subject) => format!(", since the commit \"{subject}\""),
                None => String::new(),
            };
            written.push((GAPS_FILE.to_string(), gaps));
            written.push((
                FIT_LINES_FILE.to_string(),
                format!("The fit of `{citation}` to the record{since}:\n\n{generated}"),
            ));
        }
        None => written.push((GENERATED_LINES_FILE.to_string(), generated)),
    }
    Outputs {
        files: written,
        counts: files
            .into_iter()
            .map(|f| (f.subject, f.count, f.acts))
            .collect(),
        lines: lines.len(),
        gaps: work.spec.is_some().then_some(gap_count),
    }
}

/// The text of `closing-sections.md`, written at every occasion, and the count of reports it holds:
/// under its title, for each agent of `order`, the lines of `agents.txt`, in its order, each at its
/// first line there, a line `=== <agent>` and the agent's closing text from `closing`, fenced as an
/// entry's text is, so that a heading of the report reads as no section of the file. An agent whose
/// sections are empty, or that `closing` does not hold, is listed with them empty, so a session
/// tells a report with nothing to carry from one missing. The file is
/// `design@query@closing-sections-file`'s.
pub(super) fn closing_sections(
    order: &[(String, String)],
    closing: &BTreeMap<String, String>,
) -> (String, usize) {
    let mut sections = String::from("# The closing sections of the searchers' reports\n");
    let mut reports: Vec<&str> = Vec::new();
    for (agent, _) in order {
        if reports.contains(&agent.as_str()) {
            continue;
        }
        reports.push(agent);
        let text = closing.get(agent).map_or("", String::as_str);
        sections.push_str(&format!("\n=== {agent}\n\n{}", fenced("text", text)));
    }
    (sections, reports.len())
}

/// Write each of `files`, by name under `dir`, or none of them: a write that fails removes every
/// file written before it, and the one it failed on, which a write that fails part way, as on a
/// full disk, leaves holding part of its text; so a session never reads part of the outputs as the
/// whole. No test fails a write part way, so the removal of the failing file stands on this
/// comment and on `std::fs::write` creating the file before it writes.
pub(super) fn write_all(dir: &Path, files: &[(String, String)]) -> Result<(), String> {
    for (n, (name, text)) in files.iter().enumerate() {
        let path = dir.join(name);
        if let Err(e) = std::fs::write(&path, text) {
            for (written, _) in &files[..=n] {
                // A failed removal of a file this run wrote is not reported: the error returned
                // is the write's.
                let _ = std::fs::remove_file(dir.join(written));
            }
            return Err(format!(
                "{}: {e}. Every output this run wrote was removed, except any whose removal failed.",
                path.display()
            ));
        }
    }
    Ok(())
}

/// The fields of a verdict line, after its reference and its seed field.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Verdict {
    pub(super) verdict: String,
    /// The subjects the verdict is against, as written, or `None` for `-`.
    pub(super) against: Option<Vec<String>>,
    pub(super) action: String,
    pub(super) owner_question: String,
    pub(super) quote: String,
    pub(super) reason: String,
}

impl Verdict {
    /// The line's fields, as the report writes them, an empty field as its name and a colon.
    pub(super) fn line(&self) -> String {
        let against = match &self.against {
            None => "-".to_string(),
            Some(subjects) => subjects.join(", "),
        };
        [
            ("verdict", self.verdict.as_str()),
            ("against", &against),
            ("action", &self.action),
            ("owner-question", &self.owner_question),
            ("quote", &self.quote),
            ("reason", &self.reason),
        ]
        .iter()
        .map(|(name, value)| {
            if value.is_empty() {
                format!("{name}:")
            } else {
                format!("{name}: {value}")
            }
        })
        .collect::<Vec<_>>()
        .join(" | ")
    }
}

/// The fields after a line's reference: an optional seed field, then `verdict:`, `against:`,
/// `action:`, `owner-question:`, `quote:` and `reason:`, in that order, or `None`.
///
/// The first three hold no ` | `. The reason runs from the last ` | reason:` of the line to its
/// end, and the quotation from the last ` | quote:` before it, so both may hold ` | `, as a
/// quoted table row does. A line holding ` | quote:` twice after its owner-question's name, or
/// ` | reason:` twice after its quotation's, is `None`, wherever the second stands, in the
/// owner-question, the quotation or the reason: where either field ends could not be told. So is a
/// reason holding ` | quote:`, which the searcher's instructions say no field holds: read as a
/// field mark, it would put the quotation after the reason.
pub(super) fn parse_fields(fields: &str) -> Option<Verdict> {
    let mut rest = fields;
    if rest.starts_with("cites seed: ") || rest.starts_with("is a seed") {
        rest = rest.split_once(" | ")?.1;
    }
    let (verdict, rest) = rest.strip_prefix("verdict:")?.split_once(" | ")?;
    let (against, rest) = rest.strip_prefix("against:")?.split_once(" | ")?;
    let (action, rest) = rest.strip_prefix("action:")?.split_once(" | ")?;
    let rest = rest.strip_prefix("owner-question:")?;
    let (rest, reason) = rest.rsplit_once(" | reason:")?;
    let (owner_question, quote) = rest.rsplit_once(" | quote:")?;
    if owner_question.contains(" | quote:")
        || quote.contains(" | reason:")
        || reason.contains(" | quote:")
    {
        return None;
    }
    let against = match against.trim() {
        "-" => None,
        list => Some(
            list.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect(),
        ),
    };
    Some(Verdict {
        verdict: verdict.trim().to_string(),
        against,
        action: action.trim().to_string(),
        owner_question: owner_question.trim().to_string(),
        quote: quote.trim().to_string(),
        reason: reason.trim().to_string(),
    })
}

/// Every finding on one verdict line of an entry whose own body is `body`, the subjects of the
/// work being `subjects`.
///
/// The verdict and the action are judged by the tables of [`verdicts`] and [`actions`]; `against`
/// names subjects of `work.txt`, or is `-` on `unrelated` and on `constrains` with the action
/// `none`; the quotation's whitespace-separated words are a run of the body's words, each copied
/// verbatim, markdown marks included, so any whitespace may separate them, and they are at least
/// eight, or all of a body's where it holds fewer, since no quotation of a shorter body could hold
/// eight; the reason is not empty; and a seed or an entry citing one is never
/// `unrelated`, its verdict where nothing in the work meets it being `constrains`, `none`, `-`.
pub(super) fn judge(
    at: &str,
    reference: &str,
    entry: &Listed,
    fields: &Verdict,
    subjects: &[String],
    body: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    let allowed = verdicts(entry.role);
    let verdict = fields.verdict.as_str();
    if verdict.is_empty() {
        out.push(format!(
            "{at}  {reference} has no verdict: give one of {}",
            allowed.join(", ")
        ));
    } else if !allowed.contains(&verdict) {
        out.push(format!(
            "{at}  {reference}: `{verdict}` is no verdict for the role `{}`: give one of {}",
            entry.role.word(),
            allowed.join(", ")
        ));
    } else {
        let admitted = actions(entry.role, verdict);
        if !admitted.contains(&fields.action.as_str()) {
            out.push(format!(
                "{at}  {reference}: `{}` is no action for the verdict `{verdict}`: give one of {}",
                fields.action,
                admitted.join(", ")
            ));
        }
    }
    match &fields.against {
        None => {
            if !(verdict == "unrelated" || (verdict == "constrains" && fields.action == "none")) {
                out.push(format!(
                    "{at}  {reference}: `against: -` goes with `unrelated`, or with `constrains` \
                     and the action `none`: name the subjects the verdict is against, of {}",
                    subjects.join(", ")
                ));
            }
        }
        Some(named) if named.is_empty() => out.push(format!(
            "{at}  {reference} names no subject after `against:`: give one or more of {}, or `-`",
            subjects.join(", ")
        )),
        Some(named) => {
            for subject in named.iter().filter(|s| !subjects.contains(s)) {
                out.push(format!(
                    "{at}  {reference}: `{subject}` is no subject of the work: give one of {}",
                    subjects.join(", ")
                ));
            }
        }
    }
    // Whole words, so a quotation that starts or ends inside a word is not found; and owed is at
    // most the body's length, so a run as long as a shorter body is that whole body.
    let quote: Vec<&str> = fields.quote.split_whitespace().collect();
    let body: Vec<&str> = body.split_whitespace().collect();
    let words = quote.len();
    let owed = QUOTE_WORDS.min(body.len());
    if words == 0 {
        out.push(format!(
            "{at}  {reference} has no quotation: copy at least {QUOTE_WORDS} words verbatim from \
             the entry's own text"
        ));
    } else if !body.windows(words).any(|run| run == quote.as_slice()) {
        out.push(format!(
            "{at}  {reference}: the quotation is not in the entry's own text: {}; copy it \
             verbatim from the entry's text, its heading included, never from the line naming \
             the entry and its site above it, nor from the sites that cite it",
            quotation_miss(&quote, &body)
        ));
    } else if words < owed {
        out.push(format!(
            "{at}  {reference}: the quotation holds {words} words: quote at least {QUOTE_WORDS} \
             words of the entry's own text, or the whole of a shorter one"
        ));
    }
    if fields.reason.is_empty() {
        out.push(format!("{at}  {reference} has no reason"));
    }
    if verdict == "unrelated" && (entry.seed || entry.cites_seed) {
        let what = if entry.seed {
            "is a seed"
        } else {
            "cites a seed"
        };
        out.push(format!(
            "{at}  {reference} {what}, so it is never `unrelated`: where nothing in the work \
             meets it, give `constrains`, the action `none` and `against: -`"
        ));
    }
    out
}
