//! What cites an entry. See `design@query@reverse-lookup`.
use crate::model::listing::Outside;
use crate::model::table::{
    append_applications, spelled, Anchor, Anchors, Application, Entities, EntryKey, Foundations,
    Holders, Inbound, Site,
};
use std::collections::HashSet;
use std::path::PathBuf;

/// What cites one entry.
#[derive(Debug)]
pub(crate) struct ReverseLookup<'a> {
    /// The passages that declare their reliance on the entry.
    pub(crate) applications: Vec<Application<'a>>,
    /// The other citations.
    pub(crate) references: Vec<Reference>,
    /// The citations that the walk does not read, such as one in a shell script or in the script of a
    /// CI step. No check resolves them.
    pub(crate) unread: Vec<Site>,
}

/// One citation and the entry it was written in.
#[derive(Debug)]
pub(crate) struct Reference {
    pub(crate) site: Site,
    /// The narrowest entry around the citation. `None` in source code, and in a document or a passage
    /// that belongs to no entry.
    pub(crate) entry: Option<EntryKey>,
}

/// Build this once to look up several entries.
pub(crate) struct ReverseIndex<'a> {
    index: Inbound,
    unread: Inbound,
    holders: Holders,
    anchors: &'a Anchors,
    foundations: Foundations<'a>,
}

impl<'a> ReverseIndex<'a> {
    /// # Errors
    ///
    /// A register of subjects is broken, or two declarations of a principle or an assumption
    /// compete. Phase 3 of the check finds both.
    pub(crate) fn build(
        model: &crate::Model,
        anchors: &'a Anchors,
        entities: &'a Entities,
        outside: &[(PathBuf, Outside)],
    ) -> Result<Self, String> {
        Ok(Self {
            index: Inbound::build(model, anchors),
            unread: Inbound::unread(model, outside, anchors),
            holders: Holders::build(model, anchors, entities),
            anchors,
            foundations: Foundations::read(anchors, entities)?,
        })
    }

    pub(crate) fn foundations(&self) -> &Foundations<'a> {
        &self.foundations
    }

    /// The places that cite a file by its own component, read by the check or not. One that says `*` speaks
    /// of the files of that name in every component, and seldom of what one of them says.
    pub(crate) fn naming_file(&self, (kind, anchor, id): &EntryKey) -> Vec<Site> {
        let mut sites = self.index.of(kind, anchor, id);
        sites.extend(self.unread.of(kind, anchor, id));
        sites
    }

    pub(crate) fn lookup(&self, target: &EntryKey) -> ReverseLookup<'a> {
        let (kind, anchor, id) = target;
        let mut sites = cited_at(&self.index, self.anchors, kind, anchor, id);
        let applications = self.foundations.applications(target);
        // Take out only the declaring line. The same subject may also cite the entry in a
        // comparison.
        let declared: HashSet<_> = applications.iter().map(|u| &u.claim.site).collect();
        sites.retain(|site| !declared.contains(site));
        ReverseLookup {
            applications,
            references: sites
                .into_iter()
                .map(|site| Reference {
                    entry: self.holders.of(&site).cloned(),
                    site,
                })
                .collect(),
            unread: cited_at(&self.unread, self.anchors, kind, anchor, id),
        }
    }
}

pub(crate) fn render(incoming: &ReverseLookup<'_>) -> String {
    let ReverseLookup {
        applications,
        references,
        unread,
    } = incoming;
    let mut out = String::new();
    append_applications(&mut out, applications, true);
    if !references.is_empty() {
        out.push_str(if applications.is_empty() {
            "referenced at:"
        } else {
            "\nOther references"
        });
        append_references(&mut out, references);
    }
    if !unread.is_empty() {
        // A list of applications already ends its last line, and one of references does not.
        out.truncate(out.trim_end().len());
        out.push_str("\n\nIn places that no check reads:");
        for site in unread {
            out.push_str(&format!("\n  {site}"));
        }
    }
    if out.is_empty() {
        // A place that cites it can be outside what was read, per `design@query@reverse-lookup`.
        out.push_str("no reference found in the files that were read");
    }
    out.trim().to_owned()
}

/// One line for each entry with the places in it that cite, and one for each other place. The
/// citation lets a reader open the entry, and tells which explanations to look at.
fn append_references(out: &mut String, references: &[Reference]) {
    // References come in order of file and line, and an entry is in one file.
    for group in references.chunk_by(|a, b| a.entry.is_some() && a.entry == b.entry) {
        out.push_str("\n  ");
        if let Some((kind, anchor, id)) = &group[0].entry {
            out.push_str(&spelled(kind.name(), anchor, id));
            out.push_str("  ");
        }
        out.push_str(&group[0].site.to_string());
        for reference in &group[1..] {
            out.push_str(&format!(", :{}", reference.site.line));
        }
    }
}

/// Whether `path` stays in the component `a`. A file in a nested component or location belongs
/// there, and is no copy of `a`.
pub(crate) fn is_own_copy(anchors: &Anchors, a: &Anchor, path: &str) -> bool {
    anchors.owning(&a.path.join(path)).path == a.path
}

/// Every place that cites an entry, through `*` too if `*` covers it. Whoever moves a README.md or
/// the home of a register has to see the citations that speak of every component's.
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
        let index = ReverseIndex::build(&model, &anchors, &entities, &[]).unwrap();
        let key = |kind, id: &str| (Kind::new(kind), "sample".to_owned(), id.to_owned());
        let target = key("design", "backup-duration");
        let answer = index.lookup(&target);
        assert!(index
            .lookup(&key("design", "backup-recovery"))
            .applications
            .is_empty());
        let uses = answer.applications;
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
        assert_eq!(answer.references[0].site.line, 7);
        // The narrowest entry, as for a declared use.
        assert_eq!(
            answer.references[0].entry,
            Some(key("principle", "restore-promptly"))
        );
    }

    /// A maintainer changing an entry sees which explanations cite it before opening any file. The
    /// Rust comment and the note are in no entry and keep their bare place.
    #[test]
    fn references_name_the_entry_that_holds_them() {
        let manifest = crate::Manifest::parse(
            std::path::Path::new("/nowhere"),
            "[project]\nhandbook = 'v1'\nname = \"sample\"\nchecker-version = \"fixture\"\n\
             components = []\n[walk]\nskip-dirs = []\nskip-files = []\n",
        )
        .unwrap();
        let cite = "`design@sample@backup-duration`";
        let model = crate::Model::from_documents(vec![
            (
                "docs/design/README.md".into(),
                "# Order\n- `design-area@sample@storage`".into(),
            ),
            (
                "docs/design/storage.md".into(),
                format!(
                    "# Storage\n{cite}\n## Backups `subject:backup-duration`\n### Duration\n\
                     ## Recovery `subject:backup-recovery`\n### Window\n{cite}\n### Cost\n{cite}\n"
                ),
            ),
            (
                "docs/open-issues/slow-backups.md".into(),
                format!("---\nkind: defect\n---\n# Slow\n{cite}\n"),
            ),
            ("notes.md".into(), format!("# Notes\n{cite}\n{cite}\n")),
            ("src/lib.rs".into(), format!("// See {cite}.\n")),
        ]);
        let anchors = Anchors::of(&manifest, model.documents().iter().map(|d| &d.rel));
        let entities = Entities::build(&model, &anchors);
        let index = ReverseIndex::build(&model, &anchors, &entities, &[]).unwrap();
        let target = (
            Kind::new("design"),
            "sample".to_owned(),
            "backup-duration".to_owned(),
        );
        assert_eq!(
            render(&index.lookup(&target)),
            "referenced at:\n  \
             design-area@sample@storage  docs/design/storage.md:2\n  \
             design@sample@backup-recovery  docs/design/storage.md:7, :9\n  \
             issue@sample@slow-backups  docs/open-issues/slow-backups.md:5\n  \
             notes.md:2\n  \
             notes.md:3\n  \
             src/lib.rs:1"
        );
    }

    /// The parent can reach a file of a nested component by a longer path. A citation of that path
    /// through `*` does not mean the parent.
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
