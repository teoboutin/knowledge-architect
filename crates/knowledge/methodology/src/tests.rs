//! Tests of the expansion that every handbook source goes through.
use crate::expand::Expander;
use std::collections::BTreeMap;

fn fragments(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    entries
        .iter()
        .map(|(key, text)| ((*key).into(), (*text).into()))
        .collect()
}

/// No document uses any of these fragments.
#[test]
fn fragments_are_validated_before_use() {
    for invalid in [
        fragments(&[("knowledge-architect-reserved", "text")]),
        fragments(&[("a", "{{fragment:absent}}")]),
        fragments(&[("a", "{{fragment:a}}")]),
        fragments(&[("a", "{{fragment:b}}"), ("b", "{{fragment:a}}")]),
        fragments(&[("a", "prefix {{fragment:b}}"), ("b", "text")]),
        fragments(&[("a", "")]),
        // An indented comment could be left out or published by accident.
        fragments(&[("a", "text\n  %% leaked")]),
    ] {
        assert!(Expander::new(&invalid).is_err(), "{invalid:?}");
    }
    assert!(Expander::new(&fragments(&[("a", "{{fragment:b}}"), ("b", "text")])).is_ok());
}

/// Which fragments are already in the cache depends on the order of their names. A cached one has
/// to count with its depth, or the order would decide whether a deep chain passes.
#[test]
fn depth_is_independent_of_sort_order() {
    for reverse in [false, true] {
        let name = |i: usize| format!("f{:03}", if reverse { 100 - i } else { i });
        let mut chain = BTreeMap::from([(name(0), "leaf".to_string())]);
        for n in 1..=64 {
            chain.insert(name(n), format!("{{{{fragment:{}}}}}", name(n - 1)));
            if n == 63 {
                assert!(Expander::new(&chain).is_ok());
            }
        }
        assert!(Expander::new(&chain).is_err());
    }
}
