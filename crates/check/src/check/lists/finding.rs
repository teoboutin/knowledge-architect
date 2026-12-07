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
    /// A principle with no `**Constrains:**` list.
    NoConstrains {
        /// The principle's id.
        id: String,
    },
    /// A principle's second `**Constrains:**` list.
    SecondConstrains {
        /// The principle's id.
        id: String,
        /// The line of its first list's label.
        first: u32,
    },
    /// A principle's `**Constrains:**` list with no item.
    EmptyConstrains {
        /// The principle's id.
        id: String,
    },
    /// An item of a principle's `**Constrains:**` list that names no Component.
    NoComponent {
        /// The principle's id.
        id: String,
        /// The item, as the document writes it.
        item: String,
        /// The names of the project's Components.
        components: Vec<String>,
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
    /// An item of a `**Relies on:**` list that names neither a design head nor a principle.
    NeitherHeadNorPrinciple {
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
    /// `**Constrains:**`, a principle's.
    Constrains,
    /// `**Relies on:**`, a design head's or a principle's.
    ReliesOn,
}

impl Label {
    /// The label as a document writes it.
    pub fn text(self) -> &'static str {
        match self {
            Label::Constrains => table::CONSTRAINS_LABEL,
            Label::ReliesOn => table::RELIES_ON_LABEL,
        }
    }

    /// Which entries carry the list, as the finding on a list elsewhere says it.
    fn carriers(self) -> &'static str {
        match self {
            Label::Constrains => "a principle carries",
            Label::ReliesOn => "a design head and a principle carry",
        }
    }

    /// The repair of a list on an entry that carries no such list.
    fn elsewhere_repair(self) -> &'static str {
        match self {
            Label::Constrains => {
                "delete the list: a principle names the Components whose design it constrains \
                 with that list, and no other entry constrains a Component's design"
            }
            Label::ReliesOn => {
                "delete the list, and keep in the entry's text each citation it names; a design \
                 head or a principle marks what it stands on with that list"
            }
        }
    }

    /// The repair of a list outside every entry.
    fn outside_repair(self) -> &'static str {
        match self {
            Label::Constrains => {
                "move it into the principle whose Components it names, or delete it: only a \
                 principle carries a `**Constrains:**` list"
            }
            Label::ReliesOn => {
                "move it to the end of the design head or the principle that stands on its items, \
                 or delete it: only a design head or a principle carries a `**Relies on:**` list"
            }
        }
    }
}

/// The repair of every finding on a `**Constrains:**` list: what the list holds.
const CONSTRAINS_REPAIR: &str = "list under a line holding `**Constrains:**` alone, one bullet \
     per Component whose design the principle constrains, each the Component's name in backticks \
     as a reference names it, or the one item `*`, in backticks, for every Component";

/// The repair of a finding on an item of a `**Relies on:**` list: what an item is.
const RELIES_ON_REPAIR: &str = "list under a line holding `**Relies on:**` alone, the last block \
     of a design head or a principle, one bullet per design head or principle the entry stands on, \
     each its reference in backticks and nothing else, and each cited in the entry's body above \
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
            ListsFinding::NoConstrains { id } => (
                format!("the principle `{id}` carries no `**Constrains:**` list"),
                CONSTRAINS_REPAIR.to_string(),
            ),
            ListsFinding::SecondConstrains { id, first } => (
                format!(
                    "the principle `{id}` carries a second `**Constrains:**` list, beside the one at \
                     line {first}"
                ),
                "merge the two into one list: a principle carries one `**Constrains:**` list"
                    .to_string(),
            ),
            ListsFinding::EmptyConstrains { id } => (
                format!("the `**Constrains:**` list of the principle `{id}` holds no item"),
                CONSTRAINS_REPAIR.to_string(),
            ),
            ListsFinding::NoComponent {
                id,
                item,
                components,
            } => (
                format!(
                    "the `**Constrains:**` list of the principle `{id}` holds an item that names \
                     no Component: {item}"
                ),
                format!(
                    "{CONSTRAINS_REPAIR}; this project's Components are {}",
                    components
                        .iter()
                        .map(|c| format!("`{c}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
            ListsFinding::EmptyReliesOn { entry } => (
                format!("the `**Relies on:**` list of `{entry}` holds no item"),
                RELIES_ON_REPAIR.to_string(),
            ),
            ListsFinding::NotAReference { entry, item } => (
                format!(
                    "the `**Relies on:**` list of `{entry}` holds an item that is not one \
                     reference to a design head or a principle: {item}"
                ),
                RELIES_ON_REPAIR.to_string(),
            ),
            ListsFinding::NeitherHeadNorPrinciple { entry, named } => (
                format!(
                    "the `**Relies on:**` list of `{entry}` names `{named}`, which is neither a \
                     design head nor a principle"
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

    /// The claim: the variants no recorded run prints render the texts the check printed before
    /// they were variants: a principle's second `**Constrains:**` list, a `**Constrains:**` list on
    /// another entry, and a `**Relies on:**` list outside every entry, each repair the one its
    /// label gives. The other variants' texts are pinned by the recorded bytes of
    /// `path@testing@tests/`.
    #[test]
    fn the_texts_no_recorded_run_prints() {
        let context = RenderContext::default();
        let second = ListsFinding::SecondConstrains {
            id: "two-lists".into(),
            first: 9,
        };
        let second_what = "the principle `two-lists` carries a second `**Constrains:**` list, \
             beside the one at line 9";
        let second_action =
            "merge the two into one list: a principle carries one `**Constrains:**` list";
        assert_eq!(
            second.texts(&context),
            (second_what.to_string(), second_action.to_string())
        );
        let elsewhere = ListsFinding::Elsewhere {
            entry: "issue@notes@an-issue".into(),
            label: Label::Constrains,
        };
        let elsewhere_what =
            "`issue@notes@an-issue` carries a `**Constrains:**` list, which only a principle carries";
        let elsewhere_action = "delete the list: a principle names the Components whose design it \
             constrains with that list, and no other entry constrains a Component's design";
        assert_eq!(
            elsewhere.texts(&context),
            (elsewhere_what.to_string(), elsewhere_action.to_string())
        );
        let outside = ListsFinding::Outside {
            label: Label::ReliesOn,
        };
        let outside_what = "a `**Relies on:**` list stands outside every entry";
        let outside_action = "move it to the end of the design head or the principle that stands \
             on its items, or delete it: only a design head or a principle carries a \
             `**Relies on:**` list";
        assert_eq!(
            outside.texts(&context),
            (outside_what.to_string(), outside_action.to_string())
        );
    }
}
