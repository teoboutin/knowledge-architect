//! Incoming references to one entry. See `design@query@reverse-lookup`.
use crate::model::table::{
    append_applications, Anchor, Anchors, Application, Entities, EntryKey, Foundations, Inbound,
    Site,
};
use std::collections::HashSet;

/// What the reader can establish at the target of a reference.
#[derive(Debug)]
pub(crate) struct ReverseLookup<'a> {
    /// Direct dependencies observed in the record, or why the hierarchy
    /// could not establish which passages made them.
    pub(crate) applications: Result<Vec<Application<'a>>, String>,
    /// Remaining citation sites in source order. When classification
    /// failed, this retains every site for manual investigation.
    pub(crate) references: Vec<Site>,
}

/// Both inventories for a reading of the record. Build once to follow
/// several premises without recollecting the declarations at each step.
pub(crate) struct ReverseIndex<'a> {
    index: Inbound,
    anchors: &'a Anchors,
    declarations: Result<Foundations<'a>, String>,
}

impl<'a> ReverseIndex<'a> {
    /// Collect observations of the same model, retaining the citation
    /// inventory even when a hierarchy is incomplete.
    pub(crate) fn build(
        model: &crate::Model,
        anchors: &'a Anchors,
        entities: &'a Entities,
    ) -> Self {
        Self {
            index: Inbound::build(model, anchors),
            anchors,
            declarations: Foundations::read(anchors, entities),
        }
    }

    pub(crate) fn foundations(&self) -> Result<&Foundations<'a>, String> {
        self.declarations.as_ref().map_err(Clone::clone)
    }

    /// Separate direct applications from other sites. A failure to read
    /// declarations matters only for kinds that can serve as premises.
    pub(crate) fn lookup(&self, target: &EntryKey) -> ReverseLookup<'a> {
        let (kind, anchor, id) = target;
        let mut sites = cited_at(&self.index, self.anchors, kind, anchor, id);
        let applications = if self.anchors.registers().permits_reliance_on(kind) {
            self.foundations()
                .map(|readings| readings.applications(target))
        } else {
            Ok(Vec::new())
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

/// Whether a component's path stays in that component. One that reaches into a
/// nested component or location names their file, which `*` counts as theirs.
pub(crate) fn is_own_copy(anchors: &Anchors, a: &Anchor, path: &str) -> bool {
    anchors.owning(&a.path.join(path)).path == a.path
}

/// Every site that cites an entity, as `show` lists them.
///
/// A component's home of a register and its own copy of a path are cited through `*` too. Moving
/// one concerns every such citation, so the list holds them with the named ones.
fn cited_at(
    index: &crate::model::table::Inbound,
    anchors: &Anchors,
    kind: &crate::model::table::Kind,
    anchor: &str,
    id: &str,
) -> Vec<Site> {
    let mut sites = index.of(kind, anchor, id);
    let generic = anchors.by_name(anchor).is_some_and(|a| {
        a.is_component && (kind.is_register() || kind.is_path() && is_own_copy(anchors, a, id))
    });
    if generic {
        sites.extend(index.of(kind, crate::model::table::EVERY_ANCHOR, id));
        sites.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    }
    sites
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::table::Kind;

    #[test]
    fn embedded_source_retains_its_own_identity_and_the_host() {
        let manifest = crate::Manifest::parse(
            std::path::Path::new("/nowhere"),
            r#"
[project]
handbook = 'v1'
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
        let index = ReverseIndex::build(&model, &anchors, &entities);
        let key = |kind, id: &str| (Kind::new(kind), "sample".to_owned(), id.to_owned());
        let target = key("design", "backup-duration");
        let answer = index.lookup(&target);
        assert!(index
            .lookup(&key("design", "backup-recovery"))
            .applications
            .unwrap()
            .is_empty());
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

    #[test]
    fn failed_classification_keeps_the_manual_route_visible() {
        let answer = ReverseLookup {
            applications: Err("Incomplete map".into()),
            references: vec![Site {
                file: "storage.md".into(),
                line: 7,
            }],
        };
        let text = render(&answer);
        assert!(text.contains("Incomplete map"));
        assert!(text.contains("storage.md:7"));
        assert!(!text.contains("referenced by nothing"));
    }

    /// The parent can reach a nested component's file by a longer path. That file is the nested
    /// component's copy, so a citation of the generic path is no use of the parent's.
    #[test]
    fn a_path_in_a_nested_component_is_no_copy_of_its_parent() {
        let manifest = crate::Manifest::parse(
            std::path::Path::new("/nowhere"),
            "[project]\nhandbook = 'v1'\nname = \"sample\"\nchecker-version = \"fixture\"\n\
             components = [{ path = \"parts/one\", description = \"A part\" }]\n\
             [walk]\nskip-dirs = []\nskip-files = []\n",
        )
        .unwrap();
        let anchors = Anchors::of(&manifest, &[] as &[std::path::PathBuf]);
        let root = anchors.by_name("sample").unwrap();
        let one = anchors.by_name("one").unwrap();
        assert!(is_own_copy(&anchors, root, "README.md"));
        assert!(is_own_copy(&anchors, one, "README.md"));
        assert!(!is_own_copy(&anchors, root, "parts/one/README.md"));
    }
}
