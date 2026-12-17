//! Evidence checks establish attribution and declared coverage. The main
//! session must still judge whether a conclusion follows from its sources.
use super::Step;
use std::collections::BTreeSet;

pub(super) const CONTRACT: &str = "Return a report string in this exact format.
First line: copy the value after 'Assignment key: ' in the scope file. Omit the label.
Then ## Coverage on its own line, then '- SUBJECT' exactly once per listed subject.
Then ## Checks with the complete assessment, reproductions and supporting locations.
Then ## Outside with what you examined beyond the supplied material and any limits unrelated to the assigned checks.
Then ## Findings with '- location | claim | evidence' per independent concern, including outside concerns, or the single line none.
Then ## Gaps with one '- ' line per required check you could not complete, or the single line none. A gap suspends this assignment for a new independent attempt. Include missing evidence that could change your verdict. A document describing the intended use of a tool does not by itself require a runtime trial.
Finish with ## End review. Each bullet occupies one line. Keep private details out of the report.";

pub(super) struct Assessment {
    pub findings: Vec<String>,
    pub gaps: Vec<String>,
}

fn bullets(section: &str) -> Result<Vec<&str>, String> {
    let section = section.trim();
    if section == "none" {
        return Ok(vec![]);
    }
    if section.is_empty() {
        return Err("missing bullets or explicit none".into());
    }
    section
        .lines()
        .map(|line| {
            line.strip_prefix("- ")
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "expected a nonempty bullet".into())
        })
        .collect()
}

pub(super) fn check(job: &Step, key: &str, raw: &str) -> Result<Assessment, String> {
    let text = raw.replace("\r\n", "\n");
    let mut lines = text.trim().lines();
    if lines.next() != Some(key) {
        return Err("report belongs to a different assignment or scope".into());
    }
    let mut parts = [
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    ];
    let headings = [
        "## Coverage",
        "## Checks",
        "## Outside",
        "## Findings",
        "## Gaps",
        "## End review",
    ];
    let mut section = 0usize;
    for line in lines {
        if headings.get(section) == Some(&line) {
            section += 1;
            continue;
        }
        if section == 0 || section > parts.len() || headings.contains(&line.trim()) {
            return Err("unexpected or repeated report section".into());
        }
        parts[section - 1].push_str(line);
        parts[section - 1].push('\n');
    }
    if section != headings.len() || parts.iter().any(|s| s.trim().is_empty()) {
        return Err("incomplete report".into());
    }
    let coverage = bullets(&parts[0])?;
    if coverage.len() != job.subjects.len()
        || coverage.into_iter().collect::<BTreeSet<_>>()
            != job.subjects.iter().map(String::as_str).collect()
    {
        return Err("missing, duplicate or unassigned review subject".into());
    }
    let mut findings = Vec::new();
    for line in bullets(&parts[3])? {
        let fields: Vec<_> = line.splitn(3, " | ").collect();
        if fields.len() != 3 || fields.iter().any(|s| s.trim().is_empty()) {
            return Err("finding needs location, claim and evidence".into());
        }
        findings.push(format!("{}: {line}", job.id));
    }
    let gaps = bullets(&parts[4])?.into_iter().map(str::to_owned).collect();
    Ok(Assessment { findings, gaps })
}
