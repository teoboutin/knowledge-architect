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
    /// A line a reader takes for a label, which the parse reads as none.
    NearLabel {
        /// The label it reads as.
        label: Label,
        /// The line, trimmed, as the document writes it.
        text: String,
    },
    /// A labelled list outside every entry of every register.
    Outside {
        /// The list's label.
        label: Label,
    },
    /// A labelled list on an entry of a register that carries no such list.
    Elsewhere {
        /// The entry, as a reference spells it: the one nearest above the list.
        entry: String,
        /// The list's label.
        label: Label,
    },
    /// A principle or an assumption with no `**Applies to:**` list.
    NoAppliesTo {
        /// The entry's register, `principle` or `assumption`.
        kind: &'static str,
        /// The entry's id.
        id: String,
    },
    /// A principle's or an assumption's second `**Applies to:**` list.
    SecondAppliesTo {
        /// The entry's register.
        kind: &'static str,
        /// The entry's id.
        id: String,
        /// The line of its first list's label.
        first: u32,
    },
    /// A principle's or an assumption's `**Applies to:**` list with no item.
    EmptyAppliesTo {
        /// The entry's register.
        kind: &'static str,
        /// The entry's id.
        id: String,
    },
    /// An item of an `**Applies to:**` list that names no Component.
    NoComponent {
        /// The entry's register.
        kind: &'static str,
        /// The entry's id.
        id: String,
        /// The item, as the document writes it.
        item: String,
        /// The names of the project's Components.
        components: Vec<String>,
    },
    /// The item `*` of an `**Applies to:**` list beside another item.
    WildcardWithOthers {
        /// The entry's register.
        kind: &'static str,
        /// The entry's id.
        id: String,
    },
    /// The retired label `**Constrains:**`, or a near spelling of it.
    RetiredLabel {
        /// The line, trimmed, as the document writes it.
        text: String,
    },
    /// A `**Relies on:**` list with no item.
    EmptyReliesOn {
        /// The entry, as a reference spells it.
        entry: String,
    },
    /// An item of a `**Relies on:**` list that is not one reference.
    NotAReference {
        /// The entry, as a reference spells it.
        entry: String,
        /// The item, as the document writes it.
        item: String,
    },
    /// An item of a `**Relies on:**` list that names no design head, principle or assumption.
    WrongKind {
        /// The entry, as a reference spells it.
        entry: String,
        /// The item's reference, unquoted.
        named: String,
    },
    /// An item of a `**Relies on:**` list that names the entry itself.
    NamesItself {
        /// The entry, as a reference spells it.
        entry: String,
    },
    /// An item of a `**Relies on:**` list that names an entry the list already names.
    NamedTwice {
        /// The entry, as a reference spells it.
        entry: String,
        /// The item's reference, unquoted.
        named: String,
    },
    /// An item of a `**Relies on:**` list that the entry's body does not cite.
    Uncited {
        /// The entry, as a reference spells it.
        entry: String,
        /// The item's reference, unquoted.
        named: String,
    },
    /// A `**Relies on:**` list that is not its entry's last block.
    NotLast {
        /// The entry, as a reference spells it.
        entry: String,
        /// The line of the block that follows it.
        next: u32,
    },
}

/// The label of a list some entry carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Label {
    /// `**Applies to:**`, a principle's or an assumption's.
    AppliesTo,
    /// `**Relies on:**`, a design head's, a principle's or an assumption's.
    ReliesOn,
}

impl Label {
    /// The label as a document writes it.
    pub fn text(self) -> &'static str {
        match self {
            Label::AppliesTo => table::APPLIES_TO_LABEL,
            Label::ReliesOn => table::RELIES_ON_LABEL,
        }
    }

    /// Which entries carry the list, as the finding on a list elsewhere says it.
    fn carriers(self) -> &'static str {
        match self {
            Label::AppliesTo => "a principle and an assumption carry",
            Label::ReliesOn => "a design head, a principle and an assumption carry",
        }
    }

    /// The repair of a list on an entry that carries no such list.
    fn elsewhere_repair(self) -> &'static str {
        match self {
            Label::AppliesTo => {
                "delete the list: a principle or an assumption names the Components to which it \
                 applies with that list, and no other entry declares such a scope"
            }
            Label::ReliesOn => {
                "delete the list, and keep in the entry's text each citation it names; a design \
                 head, a principle or an assumption marks what it stands on with that list"
            }
        }
    }

    /// The repair of a list outside every entry.
    fn outside_repair(self) -> &'static str {
        match self {
            Label::AppliesTo => {
                "move it into the principle or the assumption whose Components it names, or \
                 delete it: only a principle or an assumption carries an `**Applies to:**` list"
            }
            Label::ReliesOn => {
                "move it to the end of the design head, the principle or the assumption that \
                 stands on its items, or delete it: only a design head, a principle or an \
                 assumption carries a `**Relies on:**` list"
            }
        }
    }
}

/// The repair of every finding on an `**Applies to:**` list: what the list holds.
const APPLIES_TO_REPAIR: &str = "list under a line holding `**Applies to:**` alone, one bullet \
     per Component to which the entry applies, each the Component's name in backticks as a \
     reference names it, or the one item `*`, in backticks, alone, for every Component";

/// The repair of a finding on an item of a `**Relies on:**` list: what an item is.
const RELIES_ON_REPAIR: &str = "list under a line holding `**Relies on:**` alone, the last block \
     of a design head, a principle or an assumption, one bullet per design head, principle or \
     assumption the entry stands on, each its reference in backticks and nothing else, and each cited in the entry's body above \
     the label, where its argument says why the entry stands on it";

impl ListsFinding {
    /// What is wrong, and what to do about it. No context changes them.
    pub fn texts(&self, _: &RenderContext) -> (String, String) {
        match self {
            ListsFinding::NearLabel { label, text } => {
                let label = label.text();
                (
                    format!(
                        "`{text}` reads as the label `{label}` and is none, so no check reads its \
                         list"
                    ),
                    format!("write `{label}` alone on its line, its items as bullets below it"),
                )
            }
            ListsFinding::Outside { label } => (
                format!("a `{}` list stands outside every entry", label.text()),
                label.outside_repair().to_string(),
            ),
            ListsFinding::Elsewhere { entry, label } => (
                format!(
                    "`{entry}` carries a `{}` list, which only {}",
                    label.text(),
                    label.carriers()
                ),
                label.elsewhere_repair().to_string(),
            ),
            ListsFinding::NoAppliesTo { kind, id } => (
                format!("the {kind} `{id}` carries no `**Applies to:**` list"),
                APPLIES_TO_REPAIR.to_string(),
            ),
            ListsFinding::SecondAppliesTo { kind, id, first } => (
                format!(
                    "the {kind} `{id}` carries a second `**Applies to:**` list, beside the one at \
                     line {first}"
                ),
                "merge the two into one list: a principle or an assumption carries one \
                 `**Applies to:**` list"
                    .to_string(),
            ),
            ListsFinding::EmptyAppliesTo { kind, id } => (
                format!("the `**Applies to:**` list of the {kind} `{id}` holds no item"),
                APPLIES_TO_REPAIR.to_string(),
            ),
            ListsFinding::NoComponent {
                kind,
                id,
                item,
                components,
            } => (
                format!(
                    "the `**Applies to:**` list of the {kind} `{id}` holds an item that names \
                     no Component: {item}"
                ),
                format!(
                    "{APPLIES_TO_REPAIR}; this project's Components are {}",
                    components
                        .iter()
                        .map(|c| format!("`{c}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
            ListsFinding::WildcardWithOthers { kind, id } => (
                format!(
                    "the `**Applies to:**` list of the {kind} `{id}` holds `*` beside another item"
                ),
                format!(
                    "keep `*` alone for every Component, or remove it and name each Component: \
                     {APPLIES_TO_REPAIR}"
                ),
            ),
            ListsFinding::RetiredLabel { text } => (
                format!(
                    "`{text}` is the retired label `{}`, which no check reads",
                    table::RETIRED_CONSTRAINS_LABEL
                ),
                format!(
                    "replace the label with `{}` alone on its line, keeping its items, in a \
                     principle or an assumption; delete it elsewhere",
                    table::APPLIES_TO_LABEL
                ),
            ),
            ListsFinding::EmptyReliesOn { entry } => (
                format!("the `**Relies on:**` list of `{entry}` holds no item"),
                RELIES_ON_REPAIR.to_string(),
            ),
            ListsFinding::NotAReference { entry, item } => (
                format!(
                    "the `**Relies on:**` list of `{entry}` holds an item that is not one \
                     reference to a design head, a principle or an assumption: {item}"
                ),
                RELIES_ON_REPAIR.to_string(),
            ),
            ListsFinding::WrongKind { entry, named } => (
                format!(
                    "the `**Relies on:**` list of `{entry}` names `{named}`, which is no design \
                     head, principle or assumption"
                ),
                RELIES_ON_REPAIR.to_string(),
            ),
            ListsFinding::NamesItself { entry } => (
                format!("the `**Relies on:**` list of `{entry}` names the entry itself"),
                "remove the item: an entry stands on other entries, and its own reversal argues \
                 it again whatever its list holds"
                    .to_string(),
            ),
            ListsFinding::NamedTwice { entry, named } => (
                format!("the `**Relies on:**` list of `{entry}` names `{named}` a second time"),
                "remove the second item: a list names each entry it stands on once".to_string(),
            ),
            ListsFinding::Uncited { entry, named } => (
                format!(
                    "the `**Relies on:**` list of `{entry}` names `{named}`, which the entry's \
                     body does not cite"
                ),
                "cite it in the body, above the label, in the sentence of the argument that says \
                 why the entry stands on it, or remove the item: the list only marks which \
                 citations of the body are premises"
                    .to_string(),
            ),
            ListsFinding::NotLast { entry, next } => (
                format!(
                    "the `**Relies on:**` list of `{entry}` is not the last block of the entry: \
                     line {next} follows it"
                ),
                "move the list to the end of the entry, after its body, and merge a second list \
                 into it: an entry carries one `**Relies on:**` list, its last block"
                    .to_string(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim: an assumption's second `**Applies to:**` list, an `**Applies to:**` list on
    /// another entry, and a `**Relies on:**` list outside every entry each name the repair its
    /// label gives, and the subject names the entry's actual kind.
    #[test]
    fn three_misplaced_lists_name_the_repair_their_label_gives() {
        let context = RenderContext::default();
        let second = ListsFinding::SecondAppliesTo {
            kind: "assumption",
            id: "two-lists".into(),
            first: 9,
        };
        let second_what = "the assumption `two-lists` carries a second `**Applies to:**` list, \
             beside the one at line 9";
        let second_action = "merge the two into one list: a principle or an assumption carries \
             one `**Applies to:**` list";
        assert_eq!(
            second.texts(&context),
            (second_what.to_string(), second_action.to_string())
        );
        let elsewhere = ListsFinding::Elsewhere {
            entry: "issue@notes@an-issue".into(),
            label: Label::AppliesTo,
        };
        let elsewhere_what = "`issue@notes@an-issue` carries a `**Applies to:**` list, which only \
             a principle and an assumption carry";
        let elsewhere_action = "delete the list: a principle or an assumption names the \
             Components to which it applies with that list, and no other entry declares such a scope";
        assert_eq!(
            elsewhere.texts(&context),
            (elsewhere_what.to_string(), elsewhere_action.to_string())
        );
        let outside = ListsFinding::Outside {
            label: Label::ReliesOn,
        };
        let outside_what = "a `**Relies on:**` list stands outside every entry";
        let outside_action = "move it to the end of the design head, the principle or the \
             assumption that stands on its items, or delete it: only a design head, a principle \
             or an assumption carries a `**Relies on:**` list";
        assert_eq!(
            outside.texts(&context),
            (outside_what.to_string(), outside_action.to_string())
        );
    }

    /// The claim: the retired label's repair names the migration to the current label, and its
    /// subject quotes the line as written, a near spelling included.
    #[test]
    fn the_retired_label_names_its_migration() {
        let (what, action) = ListsFinding::RetiredLabel {
            text: "**Constrains**:".into(),
        }
        .texts(&RenderContext::default());
        assert_eq!(
            what,
            "`**Constrains**:` is the retired label `**Constrains:**`, which no check reads"
        );
        assert!(
            action.starts_with("replace the label with `**Applies to:**` alone"),
            "{action}"
        );
    }
}
