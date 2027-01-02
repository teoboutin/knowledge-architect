//! The findings of the family `generated` and their texts, per
//! `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! The variants can change in any release. Outside this project, read a finding through the methods
//! of [`Finding`](crate::Finding).

use crate::model::RenderContext;

/// A finding of the family `generated`, about a generated file or about the sources it is made
/// from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum GeneratedFinding {
    /// A component or a location has no usable description for the project map.
    Description {
        /// Whether it is a component. Otherwise it is a location.
        component: bool,
        /// The name of its anchor.
        name: String,
    },
    /// A file in a directory that the handbook owns belongs to no page of the edition.
    Retired,
    /// The handbook is incomplete, or cannot be assembled from the project's sources, for the
    /// reason given.
    Handbook(String),
    /// The reading copies of the principles and assumptions cannot be generated, for the reason
    /// given.
    Foundations(String),
    /// The file is absent, even if Git still lists it.
    Missing {
        /// What writes it.
        repair: GeneratedRepair,
    },
    /// The file was found and could not be read as UTF-8 text.
    Unreadable {
        /// What writes it.
        repair: GeneratedRepair,
    },
    /// A directory stands at the file's path. No writer replaces a directory.
    Directory {
        /// What writes the file once the directory is gone.
        repair: GeneratedRepair,
    },
    /// The file differs from what would be generated now, first at the line of the finding.
    OutOfDate {
        /// What writes it.
        repair: GeneratedRepair,
    },
}

/// How to write a generated file again.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum GeneratedRepair {
    /// A file of an extension. The text is the extension's own
    /// [`Generated::action`](crate::extension::Generated), printed after the command that writes
    /// the file.
    Extension(&'static str),
    /// The root introduction, a page of the handbook or an agent definition.
    Handbook,
    /// A reading copy, or an assembled changelog that the writers may replace.
    Index,
    /// An assembled changelog that the writers refuse to replace, because it has no generated
    /// header or is not text. Somebody has to move it first.
    MoveAwayThenIndex,
}

impl GeneratedRepair {
    fn text(&self, context: &RenderContext) -> String {
        match self {
            GeneratedRepair::Extension(action) => {
                format!("{}. {action}", super::index_repair(context))
            }
            GeneratedRepair::Index | GeneratedRepair::Handbook => super::index_repair(context),
            GeneratedRepair::MoveAwayThenIndex => format!(
                "move the file away, or set `[changelog] assembled` to another path, then {}: \
                 a file without the generated header is not this tool's to replace",
                super::index_repair(context)
            ),
        }
    }

    // The repair of a file that exists and may hold a direct edit, which regeneration would
    // discard. The handbook's warns about that, per `design@check@regeneration-discards-hand-edits`.
    fn replacing(&self, context: &RenderContext) -> String {
        let action = self.text(context);
        if !matches!(self, Self::Handbook) {
            return action;
        }
        let stage = if matches!(context.judged, super::Judged::Index) {
            " and stage the source changes"
        } else {
            ""
        };
        format!(
            "regeneration discards direct edits. Transfer any you want to keep to `{}/`{stage}, then {action}",
            crate::model::handbook::SOURCE
        )
    }
}

impl GeneratedFinding {
    /// What is wrong and what to do about it, for a run over the tree that `context` describes.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
        match self {
            GeneratedFinding::Description { component, name } => (
                format!(
                    "{} `{name}` needs a nonempty, single-line description",
                    if *component { "component" } else { "location" }
                ),
                if *component {
                    "write the component as `{ path = \"...\", description = \"...\" }` in [project].components and explain what belongs there".into()
                } else {
                    "add `description` beside `path` in this location’s table explaining what belongs there".into()
                },
            ),
            GeneratedFinding::Foundations(reason) => (
                reason.clone(),
                format!(
                    "repair the sources or destinations, then {}",
                    super::index_repair(context)
                ),
            ),
            GeneratedFinding::Retired => (
                "this file no longer belongs to the handbook edition".into(),
                format!(
                    "regeneration deletes it. Move a file of your own out of this directory. {}",
                    capitalized(&GeneratedRepair::Handbook.replacing(context))
                ),
            ),
            GeneratedFinding::Handbook(reason) => {
                ("cannot assemble the handbook".into(), reason.clone())
            }
            GeneratedFinding::Missing { repair } => (
                "the generated file is missing".to_string(),
                repair.text(context),
            ),
            GeneratedFinding::Unreadable { repair } => (
                "the generated file cannot be read as UTF-8 text".to_string(),
                repair.replacing(context),
            ),
            GeneratedFinding::Directory { repair } => (
                "a directory stands where the generated file belongs".to_string(),
                super::directory_action(&repair.text(context)),
            ),
            GeneratedFinding::OutOfDate { repair } => (
                "the generated file is out of date".to_string(),
                repair.replacing(context),
            ),
        }
    }
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
