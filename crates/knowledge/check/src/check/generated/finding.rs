//! The findings of the family `generated`: one variant per kind, its bricks as fields, and the texts
//! each renders, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`Finding`](crate::Finding)'s methods, and an extension builds only its `Custom`.

use crate::model::RenderContext;

/// A finding of the family `generated`, one variant per kind: a generated file that differs from
/// what it would be generated as now. Its source is the file.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum GeneratedFinding {
    /// The declaration cannot supply a usable map entry.
    Description {
        /// Whether the declaration describes a component or a location.
        component: bool,
        /// Anchor name.
        name: String,
    },
    /// An obsolete file in the owned handbook.
    Retired,
    /// The project sources did not produce a complete edition.
    Handbook(String),
    /// A declaration or its publication destination needs repair.
    Foundations(String),
    /// The file is absent, git listing it or not.
    Missing {
        /// What writes it.
        repair: GeneratedRepair,
    },
    /// The file was found and could not be read as UTF-8 text.
    Unreadable {
        /// What writes it.
        repair: GeneratedRepair,
    },
    /// A directory stands at the file's path, which no writer replaces.
    Directory {
        /// What writes the file once the directory is gone.
        repair: GeneratedRepair,
    },
    /// The file differs from what it would be generated as, from the line its source names.
    OutOfDate {
        /// What writes it.
        repair: GeneratedRepair,
    },
}

/// What writes a generated file again, by who generates it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum GeneratedRepair {
    /// A file an extension generates: the command that writes it, which depends on the tree judged,
    /// then the action the extension gave in [`Generated::action`](crate::extension::Generated).
    Extension(&'static str),
    /// The generated root introduction or a page of the handbook.
    Handbook,
    /// An assembled changelog the writer can replace.
    Index,
    /// An assembled changelog that the writers refuse to replace, one with no generated header or
    /// not text: the file moved away, then `index`.
    MoveAwayThenIndex,
}

impl GeneratedRepair {
    /// The repair, as the run that judged `context`'s tree prints it.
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

    // See `design@check@index-takes-no-dry-run`. Only an existing output
    // can contain a direct edit. Keep missing-file instructions short.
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
    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints
    /// them.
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
