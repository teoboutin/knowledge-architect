//! What a program says about a project that pins another version of the checker, per
//! `design@check@installed-binary-version-check`.

use super::is_plain_version;

/// Why a program of version `program` does not run over a project that pins `pinned`, and what to
/// do. `command` is how the project runs the checker.
pub fn another_version(program: &str, pinned: &str, command: &str) -> String {
    let side = match (triple(program), triple(pinned)) {
        (Some(program), Some(pinned)) if program < pinned => "older than",
        (Some(_), Some(_)) => "newer than",
        _ => "another version than",
    };
    // Moving the pin to the program's version is a repair only where that version is three
    // integers, which the manifest accepts, and later than the pin, which the changelog
    // can be read up to. A pin no release carries, a typo among them, is told by no
    // comparison, so its repair is named beside the one that runs the pin.
    let fix = if side == "newer than" {
        // The order of the pin move, setup guidance. Why the fetch comes before the command is
        // `design@query@changelog-runs-cargo-locked-and-offline`.
        format!(
            "run knowledge-architect {pinned}, the version the manifest pins, or move the \
             pin from {pinned} to {program}: set [project] checker-version = \
             \"{program}\" and the versions of the checker's crates the maintenance \
             crate depends on, run `cargo fetch`, then run \
             `{command} changelog knowledge-architect --from {pinned}` and read what it \
             prints, each version's Migration entries above all"
        )
    } else {
        format!(
            "run or build knowledge-architect {pinned}, the version the manifest pins; \
             where no release carries {pinned}, set [project] checker-version to the \
             version the project runs"
        )
    };
    format!(
        "this binary runs knowledge-architect {program}, {side} the {pinned} the manifest \
         pins\n       {fix}"
    )
}

/// The refusal of [`another_version`] for a manifest this version cannot read, where its text still
/// says that it pins another one. A key added later is an unknown field here, and that message
/// alone would send the reader to the manifest when the program is what is out of date.
pub(super) fn unread_manifest_of_another_version(text: &str, program: &str) -> Option<String> {
    let table: toml::Table = text.parse().ok()?;
    let project = table.get("project")?;
    let pinned = project.get("checker-version")?.as_str()?;
    if !is_plain_version(pinned) || pinned == program {
        return None;
    }
    let command = project
        .get("command")
        .and_then(toml::Value::as_str)
        .unwrap_or(super::DEFAULT_COMMAND);
    Some(another_version(program, pinned, command))
}

/// A version's three integers, or `None` for a version that is not three integers that fit in
/// a `u64`, which only a program's own version can be: the manifest's is refused at parse.
fn triple(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version.split('.').map(|p| p.parse::<u64>().ok());
    let triple = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(triple)
}

#[cfg(test)]
mod tests {
    use super::unread_manifest_of_another_version;

    #[test]
    fn only_a_pin_of_another_version_explains_a_manifest_that_cannot_be_read() {
        let of = |line: &str| {
            let text = format!("[project]\n{line}\nfrom-the-future = true\n");
            unread_manifest_of_another_version(&text, "0.12.0")
        };
        let older = of("checker-version = \"0.13.0\"").expect("another version");
        assert!(older.contains("0.12.0, older than the 0.13.0"), "{older}");
        let newer = of("checker-version = \"0.9.0\"\ncommand = \"cargo klarch\"").expect("another");
        assert!(newer.contains("0.12.0, newer than the 0.9.0"), "{newer}");
        assert!(newer.contains("`cargo klarch changelog"), "{newer}");
        for silent in [
            "checker-version = \"0.12.0\"",
            "checker-version = \"self\"",
            "checker-version = \"soon\"",
            "checker-version = 13",
            "name = \"p\"",
        ] {
            assert_eq!(of(silent), None, "{silent}");
        }
        assert_eq!(
            unread_manifest_of_another_version("[project", "0.12.0"),
            None
        );
    }
}
