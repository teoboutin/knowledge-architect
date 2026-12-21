//! Incoming references to one entry. See `design@query@reverse-lookup`.
use crate::model::table::{
    append_applications, Anchors, Application, EntryKey, Foundations, Inbound, Site,
};
use std::collections::HashSet;

/// What the reader can establish at the target of a reference.
#[derive(Debug)]
pub struct ReverseLookup<'a> {
    /// Direct dependencies observed in the record, or why the hierarchy
    /// could not establish which passages made them.
    pub applications: Result<Vec<Application<'a>>, String>,
    /// Remaining citation sites in source order. When classification
    /// failed, this retains every site for manual investigation.
    pub references: Vec<Site>,
}

/// Look up one target in the citation inventory and the declarations.
/// Use an empty collection only for kinds that cannot serve as premises. Preserve
/// a failed reading so the caller can distinguish it from zero applications.
pub fn reverse_lookup<'a>(
    index: &Inbound,
    anchors: &Anchors,
    target: &EntryKey,
    declarations: &Result<Foundations<'a>, String>,
) -> ReverseLookup<'a> {
    let (kind, anchor, id) = target;
    let mut sites = cited_at(index, anchors, kind, anchor, id);
    let applications = match declarations {
        Ok(readings) => Ok(readings.applications(target)),
        Err(reason) => Err(reason.clone()),
    };
    // Only the exact bullet is accounted for. A comparison or example
    // in the same subject can still be useful.
    if let Ok(uses) = &applications {
        let declared: HashSet<_> = uses.iter().map(|usage| &usage.claim.site).collect();
        sites.retain(|site| !declared.contains(site));
    }
    ReverseLookup {
        applications,
        references: sites,
    }
}

pub(crate) fn render(incoming: &ReverseLookup<'_>) -> String {
    let sites = &incoming.references;
    match &incoming.applications {
        Err(reason) => format!(
            "Cannot distinguish declared applications. {reason}\n\n{}",
            inbound_text(sites)
        ),
        Ok(uses) if uses.is_empty() => inbound_text(sites),
        Ok(uses) => {
            let mut out = String::new();
            append_applications(&mut out, uses, true);
            if !sites.is_empty() {
                out.push_str("\nOther references");
                for site in sites {
                    out.push_str(&format!("\n  {site}"));
                }
            }
            out.trim().to_owned()
        }
    }
}

/// What points at an entity, as `show` prints it: `referenced by nothing`, or `referenced at:`
/// with one indented site per line.
fn inbound_text(sites: &[Site]) -> String {
    if sites.is_empty() {
        return "referenced by nothing".to_string();
    }
    let mut out = "referenced at:".to_string();
    for site in sites {
        out.push_str(&format!("\n  {site}"));
    }
    out
}

/// Every site that cites an entity, as `show` lists them.
///
/// A component's home of a register is cited through `*` too, and a change of that home's shape
/// concerns every such citation, so the list holds them with the named ones.
fn cited_at(
    index: &crate::model::table::Inbound,
    anchors: &Anchors,
    kind: &crate::model::table::Kind,
    anchor: &str,
    id: &str,
) -> Vec<Site> {
    let mut sites = index.of(kind, anchor, id);
    if kind.is_register() && anchors.by_name(anchor).is_some_and(|a| a.is_component) {
        sites.extend(index.of(kind, crate::model::table::EVERY_ANCHOR, id));
        sites.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    }
    sites
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::table::{Entities, Kind};

    #[test]
    fn embedded_source_retains_its_own_identity_and_the_host() {
        let manifest = crate::Manifest::parse(
            std::path::Path::new("/nowhere"),
            r#"
[project]
name = "sample"
checker-version = "fixture"
components = []
[walk]
skip-dirs = []
skip-files = []
"#,
        )
        .unwrap();
        let model = crate::Model::from_documents(vec![
            (
                "docs/design/README.md".into(),
                "# Order\n- `design-area@sample@storage`".into(),
            ),
            (
                "docs/design/storage.md".into(),
                "# Storage
## Backups `subject:backup-duration`
### Duration
A week.
## Recovery `subject:backup-recovery`
### Restore promptly `principle:restore-promptly`
Compare `design@sample@backup-duration`.

- `relies-on` `design@sample@backup-duration`
  Older copies expire.
"
                .into(),
            ),
        ]);
        let anchors = Anchors::of(&manifest, model.listing());
        let entities = Entities::build(&model, &anchors);
        let index = Inbound::build(&model, &anchors);
        let readings = Foundations::read(&anchors, &entities).unwrap();
        let key = |kind, id: &str| (Kind::new(kind), "sample".to_owned(), id.to_owned());
        let target = key("design", "backup-duration");
        let answer = reverse_lookup(&index, &anchors, &target, &Ok(readings));
        let uses = answer.applications.unwrap();
        let [usage] = uses.as_slice() else {
            panic!("{uses:?}")
        };
        assert_eq!(usage.claim.source, key("principle", "restore-promptly"));
        assert_eq!(usage.title, "Restore promptly");
        assert_eq!(usage.claim.target, target);
        assert_eq!(usage.claim.site.line, 9);
        assert_eq!(
            usage.claim.explanation.as_deref(),
            Some("Older copies expire.")
        );
        let host = usage.host.as_ref().unwrap();
        assert_eq!(host.key, key("design", "backup-recovery"));
        assert_eq!(host.title, "Recovery");
        assert_eq!(answer.references.len(), 1);
        assert_eq!(answer.references[0].line, 7);
    }
}
