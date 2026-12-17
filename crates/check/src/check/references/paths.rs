use super::*;

/// The path `path` names read from the directory `base`, a `.` passed over and a `..` climbing
/// from it, a leading `/` read from the root; `None` where a `..` climbs past the root.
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

/// Whether an unanchored path-shaped span names a file or a directory of this tree.
///
/// Only its first segment is asked: a pointer whose first segment is here and whose rest is
/// not is a dangling pointer, which the anchored form would report, so it is a finding.
///
/// **The places it is read from are the root, every anchor that is a directory, and the
/// document's own directory**: a path written in a component's README is often relative to that
/// component, and one written beside a file relative to it. **A plan document's directory, a
/// spec's or a milestone's, and every directory under it, is no place**: a plan anchor carries no
/// `path` kind, so the finding would name a form the resolver refuses, and the names of its
/// layout, `search/discussion-1.txt` or `harvested/`, are written in every text that describes the
/// layout; a `README.md` reaches the files beside it by a relative link, which the link check
/// judges. A `.` segment is passed over and a `..` climbs from the place; one that climbs
/// past the root names nothing from there. A leading slash is read from the root alone. The
/// suffix, a line number or a fragment, is no part of the path.
///
/// **The listing alone answers, and the ignore rules are not asked.** A pointer into an ignored
/// directory is silent: asking git would cost one spelling per span and place, would make every
/// root name a pointer under a whitelist `.gitignore`, and fails outright on a spelling through
/// a symlink.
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
    let plans: Vec<&Path> = anchors
        .all()
        .iter()
        .filter(|a| a.is_plan())
        .map(|a| a.path.as_path())
        .collect();
    bases.retain(|base| !plans.iter().any(|plan| base.starts_with(plan)));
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

#[allow(clippy::too_many_arguments)]
pub(super) fn link(
    out: &mut Vec<Finding>,
    counts: &mut Counts,
    doc: &crate::model::Document,
    line: u32,
    target: &str,
    nav: bool,
    in_goals_home: bool,
    anchors: &Anchors,
    inputs: &Inputs,
) {
    // A bare fragment stays on the page; on a file target a fragment rides along and is
    // dropped before resolution. A scheme leaves the project and is not this check's to
    // resolve; an absolute path is NOT passed over — it reaches `refused` below, under the
    // same leading-slash arm an anchored path meets.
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
    if let Some(why) = refused(file_part) {
        // A link reaches a target under its file's directory alone, per
        // `primer@where-knowledge-goes`, so the repair depends on where the refused spelling
        // lands: under that directory, the same target written plain; anywhere else, or past the
        // root, no link can name it.
        let beside = followed(dir, file_part)
            .and_then(|t| t.strip_prefix(dir).ok().map(Path::to_path_buf))
            .filter(|t| !t.as_os_str().is_empty());
        // A target ending in `.` or `..` names a directory as surely as one ending in `/`, and
        // the plain spelling keeps that claim, or it is the finding a directory claimed as a file
        // raises.
        let names_a_directory =
            file_part.ends_with('/') || matches!(file_part.rsplit('/').next(), Some("." | ".."));
        let repair = match beside {
            Some(plain) => LinkRepair::Beside {
                plain,
                directory: names_a_directory,
            },
            None if in_goals_home => LinkRepair::GoalsHome,
            None => LinkRepair::Outside,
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
    let resolved = dir.join(file_part.trim_end_matches('/'));
    // A harvested slice is cited from inside its milestone's directory only, by a link as by a
    // reference: from anywhere else the link is refused as the reference is, its repair naming
    // the milestone, which resolves from anywhere. So is any other target into `harvested/`, and
    // `harvested/` itself, which name no slice. A directory is placed by the head it holds, its
    // `README.md`: a slice's directory has three components under milestones/, as a file directly
    // under `harvested/` has, and only its head places it in its slice.
    let as_directory = file_part.ends_with('/') || inputs.directories.contains(&resolved);
    let placed = if as_directory {
        resolved.join("README.md")
    } else {
        resolved.clone()
    };
    let harvested = crate::model::listing::Frozen::of(&placed).filter(|f| {
        anchors
            .by_name(&f.milestone)
            .is_some_and(|a| a.is_milestone())
            && !doc.rel.starts_with(&f.milestone_dir)
    });
    if let Some(frozen) = harvested {
        let cause = resolve::Cause::Harvested {
            form: format!(
                "milestone@{}@{}",
                anchors
                    .all()
                    .iter()
                    .find(|a| a.constructed == Some(table::Constructed::Plans))
                    .map_or("plans", |a| a.name.as_str()),
                frozen.milestone
            ),
            milestone: frozen.milestone,
            id: frozen.slice,
        };
        out.push(reported(&cause, &doc.rel, line, target));
        return;
    }
    if let Err(cause) = assert_target(&resolved, file_part.ends_with('/'), &inputs.tree()) {
        out.push(reported(&cause, &doc.rel, line, target));
    }
}
