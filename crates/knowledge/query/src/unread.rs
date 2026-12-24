//! What stands in the way of calling a register empty.

use crate::model::slashed;
use crate::model::table::{Anchors, RegisterInventory};
use crate::model::Model;

/// Refuse to call `register` empty in the whole project while it holds a file that cannot be read,
/// or an entry without a usable identifier. `show` marks the same ones in its listing. Call it when a
/// selection over the whole register came out empty: an exit code of 0 then says that the register
/// was read and holds nothing, per `design@cli@exit-code-ladder`.
///
/// # Errors
///
/// An `Err` naming each such file and entry.
pub(crate) fn confirm_empty(
    model: &Model,
    anchors: &Anchors,
    register: &str,
) -> Result<(), String> {
    let mut found = Vec::new();
    for (anchor, r, _) in anchors.instances() {
        if r.name != register {
            continue;
        }
        let inventory = RegisterInventory::read(model, anchors, anchor, r);
        let files = inventory.unreadable.iter();
        found.extend(files.map(|f| format!("{} cannot be read", slashed(f))));
        let entries = inventory.entries.iter();
        found.extend(entries.map(|e| format!("{} has no usable identifier", e.site)));
    }
    if found.is_empty() {
        return Ok(());
    }
    Err(format!(
        "no entry of {register} could be listed, and the register is not empty. `check` says what to \
         repair.\n{}",
        found.join("\n")
    ))
}
