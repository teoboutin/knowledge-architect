use super::*;

/// Follow `path` from the directory `base`, or from the root if it starts with `/`. `None` if it
/// climbs above the root.
pub(super) fn followed(base: &Path, path: &str) -> Option<std::path::PathBuf> {
    let mut at = if path.starts_with('/') {
        std::path::PathBuf::new()
    } else {
        base.to_path_buf()
    };
    for segment in path.split('/').filter(|s| !s.is_empty()) {
        match segment {
            "." => {}
            ".." => {
                if !at.pop() {
                    return None;
                }
            }
            name => at.push(name),
        }
    }
    Some(at)
}

/// Whether a path without an anchor points into this tree, per
/// `design@check@unanchored-path-first-segment-here`. Only its first segment has to exist. If the
/// rest does not, the path is a stale pointer, which is worth reporting too.
///
/// The path is read from the root, from each anchor's directory and from the document's own. A
/// working document's directory is left out, because no path form can cite what lies in it, and the
/// finding would propose one.
///
/// Git's ignore rules are not asked, so a pointer into an ignored directory stays silent. To ask
/// would take one question for each span and place. Where a `.gitignore` lists only what it keeps,
/// every name would count as ignored and so as a pointer.
pub(super) fn names_this_tree(span: &str, rel: &Path, anchors: &Anchors, inputs: &Inputs) -> bool {
    let path = span.split([':', '#']).next().unwrap_or(span);
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let mut bases: Vec<&Path> = vec![Path::new("")];
    if !path.starts_with('/') {
        bases.extend(
            anchors
                .all()
                .iter()
                .map(|a| a.path.as_path())
                .filter(|p| inputs.directories.contains(*p)),
        );
        bases.push(rel.parent().unwrap_or(Path::new("")));
    }
    let documents: Vec<&Path> = anchors
        .all()
        .iter()
        .filter(|a| a.is_working_document)
        .map(|a| a.path.as_path())
        .collect();
    bases.retain(|base| !documents.iter().any(|dir| base.starts_with(dir)));
    bases.into_iter().any(|base| {
        let mut at = base.to_path_buf();
        for segment in &segments {
            match *segment {
                "." => {}
                ".." => {
                    if !at.pop() {
                        return false;
                    }
                }
                name => {
                    at.push(name);
                    return inputs.present.contains(&at);
                }
            }
        }
        false
    })
}

/// Judge one relative link of a Markdown document.
#[allow(clippy::too_many_arguments)]
pub(super) fn link(
    out: &mut Vec<Finding>,
    counts: &mut Counts,
    doc: &crate::model::Document,
    line: u32,
    target: &str,
    nav: bool,
    in_goals_home: bool,
    inputs: &Inputs,
) {
    // A link within the page, or one with a scheme, is not ours to judge. One with a leading slash
    // is, and `link_target` refuses it below.
    if target.starts_with('#') {
        return;
    }
    let file_part = target.split('#').next().unwrap_or(target);
    if resolve::has_scheme(file_part) {
        return;
    }
    counts.links += 1;
    if !nav {
        out.push(at(
            ReferencesFinding::LinkOutsideNavigation {
                target: target.to_string(),
                goals_home: in_goals_home,
                level: Default::default(),
            },
            &doc.rel,
            line,
        ));
        return;
    }
    let dir = doc.rel.parent().unwrap_or(Path::new(""));
    let judge = |file_part: &str| {
        resolve::link_target(&doc.rel, file_part).and_then(|resolved| {
            // A climb could lead to a design, which a goal may not cite.
            if in_goals_home && !resolved.starts_with(dir) {
                return Err("among the goals, a link reaches only what lies below its file");
            }
            Ok(resolved)
        })
    };
    let resolved = match judge(file_part) {
        Ok(resolved) => resolved,
        Err(why) => {
            let named = followed(dir, file_part);
            let plain = named
                .as_deref()
                .map(|t| rel_from(dir, t))
                .filter(|plain| !plain.as_os_str().is_empty() && judge(&slashed(plain)).is_ok());
            let repair = match plain {
                Some(plain) => LinkRepair::Relative {
                    // A target that ends in `.` or `..` is a directory too. The new spelling has
                    // to say so with a slash, or it would be the next finding.
                    directory: file_part.ends_with('/')
                        || matches!(file_part.rsplit('/').next(), Some("." | ".."))
                        || plain.ends_with(".."),
                    plain,
                },
                None if in_goals_home => LinkRepair::GoalsHome,
                None => named
                    .and_then(|t| resolve::document_form(&t))
                    .map_or(LinkRepair::PathCitation, LinkRepair::WorkingDocument),
            };
            out.push(at(
                ReferencesFinding::LinkRefused {
                    target: target.to_string(),
                    why,
                    repair,
                    level: Default::default(),
                },
                &doc.rel,
                line,
            ));
            return;
        }
    };
    // The `material/` of a working document leaves the walk but stays in the tree, so a link into
    // it is judged like any other.
    if let Err(cause) = assert_target(&resolved, file_part.ends_with('/'), &inputs.tree()) {
        out.push(reported(&cause, &doc.rel, line, target));
    }
}
