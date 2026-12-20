//! A subject, its group and its area have separate citation kinds. Only
//! the last two compete for the same name within their component.
use super::{
    is_entity_id, Anchors, Entities, EntityFinding, Found, Kind, Model, Site, AREA, GROUP,
};
use crate::design::{DesignRegister, DesignTag};
use std::collections::BTreeMap;

impl Entities {
    pub(super) fn design_collections(&mut self, model: &Model, anchors: &Anchors) {
        for anchor in anchors.all() {
            let Some(register) = DesignRegister::read(model, anchors, anchor) else {
                continue;
            };
            for (site, marker) in &register.misplaced {
                self.design_problem(
                    site,
                    EntityFinding::MisplacedDesignMarker {
                        marker: marker.clone(),
                    },
                );
            }
            let mut areas = BTreeMap::new();
            for area in &register.areas {
                for site in &area.unexpected_titles {
                    self.design_problem(site, EntityFinding::UnexpectedAreaTitle);
                }
                if let Some(id) = &area.id {
                    areas.insert(id.as_str(), &area.site);
                    self.collection(AREA, &anchor.name, id, &area.site);
                }
            }
            for group in register.areas.iter().flat_map(|area| &area.groups) {
                if let Some(id) = &group.id {
                    if let Some(&area) = areas.get(id.as_str()) {
                        self.design_problem(
                            &group.site,
                            EntityFinding::SharedDesignName {
                                id: id.clone(),
                                area: area.clone(),
                            },
                        );
                    }
                    self.collection(GROUP, &anchor.name, id, &group.site);
                }
            }
            for heading in register.subjects().flat_map(|s| &s.headings) {
                for (i, tag) in heading.tags.iter().enumerate() {
                    let name = match tag {
                        DesignTag::Warning => "warning",
                        DesignTag::Alternative => "alternative",
                        DesignTag::Unknown(tag) => {
                            self.design_problem(
                                &heading.site,
                                EntityFinding::UnknownTag { tag: tag.clone() },
                            );
                            continue;
                        }
                    };
                    if heading.tags[..i].contains(tag) {
                        self.design_problem(
                            &heading.site,
                            EntityFinding::RepeatedTag {
                                tag: name.to_owned(),
                            },
                        );
                    }
                }
            }
        }
    }

    fn design_problem(&mut self, site: &Site, problem: EntityFinding) {
        self.findings
            .push(Found::at(problem, &site.file, site.line).into());
    }

    fn collection(&mut self, kind: &str, component: &str, id: &str, site: &Site) {
        let area = kind == AREA;
        let valid = if area {
            id.split('/').all(is_entity_id)
        } else {
            is_entity_id(id)
        };
        if !valid {
            self.design_problem(
                site,
                EntityFinding::InvalidDesignName {
                    id: id.to_owned(),
                    area,
                },
            );
            return;
        }
        self.defined
            .entry((Kind::new(kind), component.to_owned(), id.to_owned()))
            .or_default()
            .push(site.clone());
    }
}
