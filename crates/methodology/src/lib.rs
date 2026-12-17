//! Shared methodology assembled from explicit facts and project additions.
#![warn(unreachable_pub)]

const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod delivery;
pub use delivery::{Cursor, Delivery, DeliveryBudget, Document};

mod guidance;
mod project;
pub use guidance::{
    Activity, Condition, Guidance, GuidanceRequest, Purpose, Reason, Role, Selection,
};
pub use project::Project;

#[cfg(test)]
mod tests;
