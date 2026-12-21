//! Exercise transport loss and boundary accounting on the actual rendering.
use super::*;

fn document(units: &[&str]) -> Document {
    Document {
        revision: "one".into(),
        summary: "read the whole selection".into(),
        units: units.iter().map(|s| s.to_string()).collect(),
    }
}

/// Neither a missing boundary nor an interior loss is a complete delivery.
/// Mutation caught by comparing only the first line.
#[test]
fn detect_damage() {
    let doc = document(&["first", "middle", "last"]);
    let page = doc.page(None, DeliveryBudget::default()).unwrap();
    assert!(page.matches(&page.text));
    assert!(page.text.contains("COMPLETE"));
    assert!(!page.matches(&page.text[1..]));
    assert!(!page.matches(&page.text[..page.text.len() - 1]));
    let damaged = page.text.replace("middle", "");
    assert!(damaged.contains("unit 2/3"));
    assert!(!page.matches(&damaged));
    assert_eq!(
        doc.page(Some(&page.start), DeliveryBudget::default())
            .unwrap(),
        page
    );
}

/// Prefer whole semantic units and reject a cursor after any source change.
/// Mutation caught by omitting the artifact comparison.
#[test]
fn semantic_pages_bind_the_source() {
    let mut doc = document(&[&"a".repeat(220), &"b".repeat(220)]);
    let budget = DeliveryBudget {
        bytes: 560,
        tokens: 1000,
    };
    let page = doc.page(None, budget).unwrap();
    let next = page.next.unwrap();
    assert_eq!((next.unit, next.offset), (2, 0));
    assert!(page.text.contains("CONTINUE 2@0"));
    let last = doc.page(Some(&next), budget).unwrap();
    assert!(last.next.is_none());
    assert!(last.text.contains("FINAL PART"));
    assert!(!last.text.contains("COMPLETE"));
    doc.units[0].push('x');
    assert!(doc.page(Some(&next), budget).is_err());
    doc.units[0].pop();
    doc.revision.push('x');
    assert!(doc.page(Some(&next), budget).is_err());
}

/// Either limit can force a split. Reassemble exact Unicode ranges and
/// reject a cursor inside a character or an envelope with no room to advance.
/// Mutation caught by ignoring the estimated token budget.
#[test]
fn split_and_resume() {
    let text = "a🚀文".repeat(400);
    let doc = document(&[&text]);
    for budget in [
        DeliveryBudget {
            bytes: 420,
            tokens: 5000,
        },
        DeliveryBudget {
            bytes: 5000,
            tokens: 220,
        },
    ] {
        let mut cursor = None;
        let mut reconstructed = String::new();
        loop {
            let page = doc.page(cursor.as_ref(), budget).unwrap();
            assert!(page.text.len() <= budget.bytes);
            assert!(page.estimated_tokens <= budget.tokens);
            assert_eq!(page.start.offset, reconstructed.len());
            let end = page.next.as_ref().map_or(text.len(), |c| c.offset);
            assert!(end > page.start.offset);
            let section = &text[page.start.offset..end];
            assert!(page.text.contains(section));
            reconstructed.push_str(section);
            cursor = page.next;
            if cursor.is_none() {
                break;
            }
        }
        assert_eq!(reconstructed, text);
    }
    let mut bad = doc.page(None, DeliveryBudget::default()).unwrap().start;
    bad.offset = 2;
    assert!(doc.page(Some(&bad), DeliveryBudget::default()).is_err());
    assert!(doc
        .page(
            None,
            DeliveryBudget {
                bytes: 12,
                tokens: 1000
            }
        )
        .is_err());
}

/// Surviving markers expose loss even when no original is available.
/// Mutation caught by trusting matching boundaries alone.
#[test]
fn detect_loss_without_original() {
    let doc = document(&["first", "last"]);
    let page = doc.page(None, DeliveryBudget::default()).unwrap();
    let (begin, rest) = page.text.split_once('\n').unwrap();
    let (_, end) = rest.rsplit_once('\n').unwrap();
    assert!(begin.contains("1@0..2@4 of 2"));
    assert!(Delivery::intact(&page.text));
    assert!(!Delivery::intact(&page.text.replace(&doc.summary, "")));
    assert!(!Delivery::intact(&format!(
        "{begin}\n{}\n{end}",
        doc.summary
    )));
    assert!(!Delivery::intact(&page.text[1..]));
    assert!(!Delivery::intact(&page.text[..page.text.len() - 1]));
}

/// If a continuation outgrows a tiny budget, preserve its precise location
/// and give the caller a retry size that actually works.
/// Mutation caught by understating the retry byte count.
#[test]
fn retry_budget_advances() {
    let doc = document(&[&"a".repeat(1000)]);
    let mut cursor = doc.page(None, DeliveryBudget::default()).unwrap().start;
    cursor.offset = 100;
    let err = doc
        .page(
            Some(&cursor),
            DeliveryBudget {
                bytes: 240,
                tokens: 1000,
            },
        )
        .unwrap_err();
    assert!(err.contains("1@100"));
    let sizes = err
        .split_once("at least ")
        .unwrap()
        .1
        .split_whitespace()
        .collect::<Vec<_>>();
    let budget = DeliveryBudget {
        bytes: sizes[0].parse().unwrap(),
        tokens: sizes[3].parse().unwrap(),
    };
    assert_eq!(
        doc.page(Some(&cursor), budget)
            .unwrap()
            .next
            .unwrap()
            .offset,
        101
    );
}
