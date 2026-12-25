//! The skills, agents, primer and root CLAUDE.md of the layout of version 0.12, read as
//! definitions.
//!
//! Used only in a tree that serves Claude and has not adopted the handbook. See
//! `design@model@installed-entities-from-the-tree`, and
//! `issue@model@what-still-reads-the-layout-of-0-12` for whether anybody still needs it.

use super::*;

/// Which section home a document is.
///
/// An agent is named by its file, at any depth below .claude/agents/, since Claude scanned that
/// directory recursively. A file there whose frontmatter sets no `name` was documentation to
/// Claude, so it is no section home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SectionHome {
    Skill(String),
    Agent(String),
    Primer,
    Instructions,
}

impl SectionHome {
    /// The section home `rel` is, given its text, or `None`.
    pub(crate) fn of(rel: &Path, text: &str) -> Option<Self> {
        let parts: Vec<&str> = rel.iter().map(|c| c.to_str()).collect::<Option<_>>()?;
        match parts.as_slice() {
            [".claude", "skills", dir, "SKILL.md"] => Some(Self::Skill((*dir).to_string())),
            [".claude", "agents", .., file] if file.ends_with(".md") => {
                if frontmatter_name(text) == NameLine::Absent {
                    return None;
                }
                Some(Self::Agent(
                    file.strip_suffix(".md").unwrap_or(file).to_string(),
                ))
            }
            ["CLAUDE.md"] => Some(Self::Instructions),
            _ if rel == Path::new(PRIMER_PATH) => Some(Self::Primer),
            _ => None,
        }
    }

    fn kind(&self) -> Kind {
        Kind::new(match self {
            Self::Skill(_) => SKILL_KIND,
            Self::Agent(_) => AGENT_KIND,
            Self::Primer => PRIMER_KIND,
            Self::Instructions => INSTRUCTIONS_KIND,
        })
    }
}

/// What the `name:` lines of a frontmatter block say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NameLine {
    /// No block, or a block with no `name:` line.
    Absent,
    One(String),
    /// `name:` written twice: two values for one thing.
    Twice,
}

/// The `name:` line of the frontmatter block that opens `text`.
///
/// This reads the block itself because the checker's frontmatter reader refuses YAML that Claude
/// accepts, such as a list, a description over several lines or a blank line. An indented `name:`
/// belongs to a nested mapping. An unquoted value ends at ` #`, which opens a YAML comment. An
/// empty value is no name, and a block that is never closed is no block.
pub(crate) fn frontmatter_name(text: &str) -> NameLine {
    let Some(end) = frontmatter_end(text) else {
        return NameLine::Absent;
    };
    let mut found: Vec<String> = Vec::new();
    for line in text.lines().take(end as usize).skip(1) {
        let Some(value) = line.trim_end().strip_prefix("name:") else {
            continue;
        };
        let value = value.trim();
        let quoted = ['"', '\''].iter().find_map(|q| {
            value
                .strip_prefix(*q)?
                .split_once(*q)
                .map(|(inner, _)| inner)
        });
        let value = match quoted {
            Some(inner) => inner,
            None => value.split(" #").next().unwrap_or_default().trim_end(),
        };
        if !value.is_empty() {
            found.push(value.to_string());
        }
    }
    match found.len() {
        0 => NameLine::Absent,
        1 => NameLine::One(found.remove(0)),
        _ => NameLine::Twice,
    }
}

/// The line number of the `---` that closes the frontmatter block, or `None` where there is no
/// block or it is never closed.
fn frontmatter_end(text: &str) -> Option<u32> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return None;
    }
    lines
        .position(|line| line.trim_end() == "---")
        .map(|i| i as u32 + 2)
}

impl Entities {
    /// Define every skill and agent, and the sections of each, of the primer and of the root
    /// CLAUDE.md.
    ///
    /// An installed copy defines its entities and reports nothing, because the project cannot
    /// repair our text. See `design@model@section-homes-carry-slugs`. `report_duplicates` leaves
    /// the copies out for the same reason, so a finding added elsewhere has to do so too.
    pub(super) fn harness_definitions(&mut self, model: &Model) {
        for doc in model.documents() {
            let Some(home) = SectionHome::of(&doc.rel, &doc.text) else {
                continue;
            };
            let first = self.findings.len();
            self.section_home(doc, &home, true);
            self.sort_from(first);
        }
        for doc in model.installed() {
            if let Some(home) = SectionHome::of(&doc.rel, &doc.text) {
                self.section_home(doc, &home, false);
            }
        }
    }

    fn section_home(&mut self, doc: &crate::model::Document, home: &SectionHome, report: bool) {
        let kind = home.kind();
        let mut findings = Vec::new();
        // The misplaced slugs, by their index in `findings`. They become indices of `self.findings`
        // at the end.
        let mut misplaced: Vec<(usize, String)> = Vec::new();
        let owner = match home {
            SectionHome::Skill(name) | SectionHome::Agent(name) => {
                let harness = if kind.name() == SKILL_KIND {
                    HarnessKind::Skill
                } else {
                    HarnessKind::Agent
                };
                let in_file =
                    |kind: EntityFinding| ModelFinding::from(Found::in_file(kind, &doc.rel));
                if !is_entry_id(name) {
                    findings.push(in_file(EntityFinding::UnspellableHarnessName {
                        kind: harness,
                        name: name.clone(),
                    }));
                    if report {
                        self.findings.extend(findings);
                    }
                    return;
                }
                // Claude Code's documentation said that it loads no skill with such a name. It
                // reserved `synced` too, which the id grammar has refused above, as a single word.
                if kind.name() == SKILL_KIND && name.starts_with("anthropic-skills") {
                    findings.push(in_file(EntityFinding::ReservedSkillName {
                        name: name.clone(),
                    }));
                }
                match frontmatter_name(&doc.text) {
                    NameLine::Twice => findings.push(in_file(EntityFinding::NameSetTwice {
                        kind: harness,
                        name: name.clone(),
                    })),
                    NameLine::One(set) if set != *name => {
                        findings.push(in_file(EntityFinding::NameMismatch {
                            kind: harness,
                            set,
                            name: name.clone(),
                        }))
                    }
                    _ => {}
                }
                self.defined
                    .entry((kind.clone(), String::new(), name.clone()))
                    .or_default()
                    .push(Site {
                        file: doc.rel.clone(),
                        line: 1,
                    });
                name.as_str()
            }
            SectionHome::Primer | SectionHome::Instructions => "",
        };
        let file = match home {
            SectionHome::Skill(_) => SectionFile::Skill,
            SectionHome::Agent(_) => SectionFile::Agent,
            SectionHome::Primer => SectionFile::Primer,
            SectionHome::Instructions => SectionFile::Instructions,
        };
        // No line of the frontmatter is a heading or a slug. The scanner can take one for a heading
        // where the block holds a blank line, which its own frontmatter reader refuses.
        let block = frontmatter_end(&doc.text).unwrap_or(0);
        let slugged: std::collections::HashSet<u32> = doc
            .observations
            .iter()
            .filter(|l| matches!(l.what, Observation::SlugDef { .. }))
            .map(|l| l.line)
            .collect();
        for l in doc.observations.iter().filter(|l| l.line > block) {
            match &l.what {
                Observation::Heading { level: 2, text } if !slugged.contains(&l.line) => {
                    findings.push(
                        Found::at(
                            EntityFinding::UnsluggedSection {
                                text: text.clone(),
                                file,
                            },
                            &doc.rel,
                            l.line,
                        )
                        .into(),
                    );
                }
                Observation::SlugDef { id, site } => {
                    if *site == SlugSite::Heading(2) {
                        findings.extend(one_segment(&doc.rel, l.line, id));
                        self.defined
                            .entry((kind.clone(), owner.to_string(), id.clone()))
                            .or_default()
                            .push(Site {
                                file: doc.rel.clone(),
                                line: l.line,
                            });
                    } else {
                        misplaced.push((findings.len(), id.clone()));
                        findings.push(
                            Found::at(
                                EntityFinding::MisplacedSection {
                                    id: id.clone(),
                                    file,
                                    forms: Vec::new(),
                                },
                                &doc.rel,
                                l.line,
                            )
                            .into(),
                        );
                    }
                }
                _ => {}
            }
        }
        if report {
            let base = self.findings.len();
            self.misplaced
                .extend(misplaced.into_iter().map(|(index, id)| Misplaced {
                    index: base + index,
                    id,
                    in_work: false,
                }));
            self.findings.extend(findings);
        }
    }
}
