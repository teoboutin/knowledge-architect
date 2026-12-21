//! The findings of the family `lists`: one variant per kind, its bricks as fields, and the texts
//! each renders, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`Finding`](crate::Finding)'s methods, and an extension builds only its `Custom`.

use crate::model::table;
use crate::model::RenderContext;

/// A finding of the family `lists`, one variant per kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ListsFinding {
    /// A label of a retired list, or a near spelling of one that introduces a list.
    RetiredLabel {
        /// The label it reads as.
        label: Label,
        /// The line, trimmed, as the document writes it.
        text: String,
    },
}

/// The label of a list that earlier formats read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Label {
    /// `**Applies to:**`, the former scope of a principle or an assumption.
    AppliesTo,
    /// `**Constrains:**`, the spelling before `**Applies to:**`.
    Constrains,
    /// `**Relies on:**`, the former final list of premises.
    ReliesOn,
}

impl Label {
    /// The label as a document writes it.
    pub fn text(self) -> &'static str {
        match self {
            Label::AppliesTo => table::APPLIES_TO_LABEL,
            Label::Constrains => table::RETIRED_CONSTRAINS_LABEL,
            Label::ReliesOn => table::RELIES_ON_LABEL,
        }
    }

    /// What replaces the list.
    fn repair(self) -> &'static str {
        match self {
            Label::AppliesTo | Label::Constrains => {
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
    /// What is wrong, and what to do about it. No context changes them.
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

    /// The claim: the statement quotes the line as written, and each label's repair names what
    /// replaces its own list.
    #[test]
    fn each_retired_label_names_its_replacement() {
        for (label, replacement) in [
            (Label::AppliesTo, "in its own text"),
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
