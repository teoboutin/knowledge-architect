//! Orientation from declarations alone, even when the record needs repair.
use crate::declared::{Component, Components};
use crate::{slashed, Manifest};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;

/// A component in reading order with its place in the containment tree.
pub struct ComponentLine<'a> {
    /// The original declaration or the implicit project root.
    pub component: &'a Component,
    /// Tree connectors, empty for flat projects.
    pub prefix: String,
}

impl Components {
    /// Visit parents before children, retaining declaration order among siblings.
    pub fn outline(&self) -> Vec<ComponentLine<'_>> {
        let root = &self.all()[0];
        let mut children = BTreeMap::<&Path, Vec<&Component>>::new();
        for c in &self.all()[1..] {
            let Some(dir) = c.path.parent() else { continue };
            children.entry(&self.owning(dir).path).or_default().push(c);
        }
        let nested = children.keys().any(|p| !p.as_os_str().is_empty());
        let mut lines = Vec::new();
        let mut stack = vec![(root, String::new(), true)];
        while let Some((component, mut indent, last)) = stack.pop() {
            let mut prefix = indent.clone();
            if nested && !component.path.as_os_str().is_empty() {
                prefix.push_str(if last { "└─ " } else { "├─ " });
                indent.push_str(if last { "   " } else { "│  " });
            }
            lines.push(ComponentLine { component, prefix });
            if let Some(group) = children.remove(component.path.as_path()) {
                for (i, c) in group.iter().enumerate().rev() {
                    stack.push((*c, indent.clone(), i + 1 == group.len()));
                }
            }
        }
        lines
    }
}

impl Manifest {
    /// The project map of the generated introduction. It leaves out working documents and the
    /// contents of registers, which change independently of how the project is organised.
    pub fn project_map(&self) -> String {
        let mut text = String::new();
        for line in self.components().outline() {
            let c = line.component;
            if c.path.as_os_str().is_empty() {
                writeln!(text, "{}  .", c.name).unwrap();
            } else {
                writeln!(
                    text,
                    "{}{}  {}  — {}",
                    line.prefix,
                    c.name,
                    slashed(&c.path),
                    c.description.trim()
                )
                .unwrap();
            }
        }
        if !self.locations().is_empty() {
            text.push_str("\nLocations and their registers\n");
            for (name, l) in self.locations() {
                writeln!(
                    text,
                    "{name}  {}  [{}]  — {}",
                    slashed(&l.path),
                    l.registers.join(", "),
                    l.description.trim()
                )
                .unwrap();
            }
        }
        text
    }
}
