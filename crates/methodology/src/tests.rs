//! Exercise the same project sources used for activation and delivery.
use super::*;

const SOURCE: &str = r#"
version = 1

[fragments]
location = "Check the listed register titles."
shared = """%% ignored
{{fragment:location}}
Check its dates."""

[[addition]]
id = "date-check"
activity = "ground"
role = "seed-reviewer"
when = ["input-changed", "decision-pending"]
text = """%% maintained here
{{fragment:shared}}
Check its citations."""

[[addition]]
id = "review-notes"
activity = "ground"
role = "seed-reviewer"
text = "List missing dates."
"#;

/// Invalid definitions fail before selection even if the target role is
/// never requested. No replacement can displace an existing requirement.
/// Mutation caught by accepting an obsolete target version.
#[test]
fn validate_before_activation() {
    for invalid in [
        SOURCE.replace("version = 1", "version = 0"),
        SOURCE.replace("seed-reviewer", "stale-role"),
        SOURCE.replace("ground", "stale-target"),
        SOURCE.replace("input-changed", "stale-condition"),
        SOURCE.replace("date-check", "knowledge-architect-reserved"),
        SOURCE.replace("date-check", "review-notes"),
        SOURCE.replace("{{fragment:location}}", "{{fragment:absent}}"),
        SOURCE.replace("{{fragment:location}}", "{{fragment:shared}}"),
        SOURCE.replace("{{fragment:shared}}", "prefix {{fragment:shared}}"),
        format!("{SOURCE}\nreplace=true"),
        "version=1\n[fragments]\na='{{fragment:b}}'\nb='{{fragment:a}}'".into(),
    ] {
        let error = Project::parse(&invalid).err().expect("bad source");
        assert!(error.contains(".knowledge-architect/methodology.toml"));
    }
}

/// Both cached and uncached chains must respect the same nesting limit.
/// Mutation caught by trusting a cached expansion irrespective of depth.
#[test]
fn depth_is_independent_of_sort_order() {
    for reverse in [false, true] {
        let name = |i: usize| format!("f{:03}", if reverse { 100 - i } else { i });
        let mut source = format!("version=1\n[fragments]\n{}='leaf'\n", name(0));
        for n in 1..=64 {
            source.push_str(&format!("{}='{{{{fragment:{}}}}}'\n", name(n), name(n - 1)));
            if n == 63 {
                assert!(Project::parse(&source).is_ok());
            }
        }
        assert!(Project::parse(&source).is_err());
    }
}

/// A misplaced comment cannot leak into a prompt or remove an example.
/// Mutation caught by discarding comments inside fences.
#[test]
fn ambiguous_comment_fails() {
    for bad in [
        "  %% leaked",
        "~~~\n%% literal\n~~~",
        "```text\n%% literal\n```",
    ] {
        assert!(Project::parse(&SOURCE.replace("%% maintained here", bad)).is_err());
    }
    assert!(
        Project::parse(&SOURCE.replace("%% maintained here", "~~~\nsample\n~~~\n%% after")).is_ok()
    );
}
