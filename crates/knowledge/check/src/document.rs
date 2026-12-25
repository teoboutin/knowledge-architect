//! The parsed document, for an extension to read.
//!
//! An extension scans the parse of each [`Document`] for its own subject. The checker's model keeps
//! nothing for it, per `design@check@an-extension-builds-its-own-model`.
//!
//! [`Document`]: crate::Document

pub use crate::model::document::{
    md, rs, Frontmatter, Literals, Located, Observation, Parsed, Prose, Scope, ScopeKind, SlugSite,
    Trouble,
};
