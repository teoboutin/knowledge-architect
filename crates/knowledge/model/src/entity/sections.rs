//! Recognition and registration of section homes.

use super::*;

/// Which section home of the harness a document is, under the `claude` harness.
///
/// A skill is `.claude/skills/<dir>/SKILL.md`, named by its directory. An agent is a Markdown
/// file at any depth under the agents directory, as `.claude/agents/<file>.md`, whose frontmatter
/// sets `name`, named by the file's basename: the harness reads a file there with no `name` as
/// documentation, and scans the directory recursively. The primer is the installed
/// `PRIMER.md`, and the root instructions the root `CLAUDE.md`. Anything else is no section home.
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

/// The `name:` line of the frontmatter block opening `text`, read alone.
///
/// The block is opened by a first line holding only `---` and closed by the next such line, as the
/// harness reads YAML frontmatter: a blank line inside it is part of it. Only a line starting
/// `name:`, unindented, is read: an indented one belongs to a nested mapping. Its value is the
/// rest of the line, a pair of quotes around it removed, and an unquoted value ends at a ` #`,
/// which opens a YAML comment. An empty value is no name. Every other line of the block is left to
/// the harness, which reads YAML the checker's frontmatter subset refuses, such as a list or a
/// multi-line description. A block never closed is no block.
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

/// The line number of the `---` that closes the frontmatter block opening `text`, or `None`
/// where no block opens it or none closes.
pub(crate) fn frontmatter_end(text: &str) -> Option<u32> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return None;
    }
    lines
        .position(|line| line.trim_end() == "---")
        .map(|i| i as u32 + 2)
}

impl Entities {
    /// The entities of the harness kinds: every skill and agent, and the sections of each, of the
    /// primer and of the root instructions.
    ///
    /// Read from the walked documents, for the project's own skills and agents and its root
    /// CLAUDE.md, and from the installed copies the model holds, for the installed ones and the
    /// primer, so each tree is judged against its own installed set. A skill or an agent is
    /// defined at its file's first line, and a section at its slug: every level-two heading of a
    /// section home owes one, and a slug anywhere else in it defines nothing.
    ///
    /// **An installed copy defines and reports nothing.** It is the installer's file, never the
    /// project's to repair, and a commit holding an earlier version's set is judged by a later
    /// checker under `commits`: a finding in it would ask for an edit of an installed file. The
    /// shipped set is held to the section rule where it is written, by a test of the checker over
    /// the shipped text, per `design@model@section-homes-carry-slugs`.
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
        // The misplaced slugs among `findings`, by their index there.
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
                // The harness loads no skill of a name it reserves, per
                // `design@model@installed-entities-from-the-tree`: the check would otherwise pass
                // a skill no session can use. The name is in the id grammar of two segments
                // here, which refuses `synced` in every capitalization, so only the prefix
                // remains to refuse.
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
        // The frontmatter block as the harness reads it, which may hold a blank line the
        // checker's own frontmatter reader refuses: no line of it is a heading or a slug.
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
                    in_plan: false,
                }));
            self.findings.extend(findings);
        }
    }
}
