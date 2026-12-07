//! The findings of the family `references`: one variant per kind, its bricks as fields, and the texts
//! each renders, per `spec@plans@structured-findings`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`Finding`](crate::Finding)'s methods, and an extension builds only its `Custom`.

use crate::model::RenderContext;

/// A finding of the family `references`, one variant per kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ReferencesFinding {}

impl ReferencesFinding {
    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints
    /// them.
    pub fn texts(&self, _: &RenderContext) -> (String, String) {
        match *self {}
    }
}
