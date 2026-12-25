//! The findings of the family `lists` and their texts, per
//! `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! The variants can change in any release. Outside this project, read a finding through the methods
//! of [`Finding`](crate::Finding).

use crate::model::table;
use crate::model::RenderContext;

/// A finding of the family `lists`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ListsFinding {
    /// The label of a retired list, or a similar spelling that introduces a list.
    RetiredLabel {
        /// The label it stands for.
        label: Label,
        /// The line as written, trimmed.
        text: String,
    },
}

/// The label of a list that earlier formats read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Label {
    /// `**Constrains:**`, once the scope of a principle or an assumption.
    Constrains,
    /// `**Relies on:**`, once the list of premises that ended an entry.
    ReliesOn,
}

impl Label {
    /// The label as a document writes it.
    pub fn text(self) -> &'static str {
        match self {
            Label::Constrains => table::RETIRED_CONSTRAINS_LABEL,
            Label::ReliesOn => table::RELIES_ON_LABEL,
        }
    }

    fn repair(self) -> &'static str {
        match self {
            Label::Constrains => {
                "explain where the principle or assumption applies, and its limits, in its own \
                 text, then remove the label and its list"
            }
            Label::ReliesOn => {
                "declare each premise beside the argument that uses it, inside a design or \
                 grounding subject or an embedded principle or assumption, as a bullet \
                 - `relies-on` `<kind>@<anchor>@<id>`, with any explanation on following lines \
                 indented by two spaces. Then remove the label and its list"
            }
        }
    }
}

impl ListsFinding {
    /// What is wrong and what to do about it. The context changes nothing here.
    pub fn texts(&self, _: &RenderContext) -> (String, String) {
        let ListsFinding::RetiredLabel { label, text } = self;
        (
            format!("`{text}` is a retired label, so its list declares nothing"),
            label.repair().to_string(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each label has its own replacement, and following the other one's would lose what the list
    /// said.
    #[test]
    fn each_retired_label_names_its_replacement() {
        for (label, replacement) in [
            (Label::Constrains, "in its own text"),
            (Label::ReliesOn, "- `relies-on` `<kind>@<anchor>@<id>`"),
        ] {
            let text = "**As written**:".to_string();
            let (what, action) =
                ListsFinding::RetiredLabel { label, text }.texts(&RenderContext::default());
            assert!(what.starts_with("`**As written**:`"), "{what}");
            assert!(action.contains(replacement), "{action}");
        }
    }
}
