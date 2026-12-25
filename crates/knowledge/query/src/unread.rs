//! What keeps a register from being called empty.

use crate::model::slashed;
use crate::model::table::{Anchors, RegisterInventory};
use crate::model::Model;

/// Refuse to call `register` empty while it holds a file that cannot be read or an entry without a
/// usable identifier. `under` limits the question to one anchor.
///
/// Call this only when a whole collection comes out empty. It reports every entry it finds as having
/// no usable identifier, sound ones too. An exit code of 0 then says that the collection was read
/// and holds nothing, per `design@cli@exit-code-ladder`.
///
/// # Errors
///
/// The message names each such file and entry, or says that `under` has no such register.
pub(crate) fn confirm_empty(
    model: &Model,
    anchors: &Anchors,
    register: &str,
    under: Option<&str>,
) -> Result<(), String> {
    let holds = |anchor: &str| under.is_none_or(|u| u == anchor);
    let mut homes = 0;
    let mut found = Vec::new();
    for (anchor, r, _) in anchors.instances() {
        if r.name != register || !holds(&anchor.name) {
            continue;
        }
        homes += 1;
        let inventory = RegisterInventory::read(model, anchors, anchor, r);
        let files = inventory.unreadable.iter();
        found.extend(files.map(|f| format!("{} cannot be read", slashed(f))));
        let entries = inventory.entries.iter();
        found.extend(entries.map(|e| format!("{} has no usable identifier", e.site)));
    }
    if let Some(under) = under.filter(|_| homes == 0) {
        return Err(format!(
            "no entry of {register} under {under}, which has no such register. `anchors` lists what each \
             holds."
        ));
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
