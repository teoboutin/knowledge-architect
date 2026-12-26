//! Compare words by a common form, so that `removing` finds `removed`.

/// The words of a text in the form that [`form`] gives, in order.
///
/// A name in code gives each of its parts, so `ReverseIndex` and `reverse_index` both hold `reverse`
/// and `index`. A citation gives nothing. Its identifier repeats the title of another entry, and says
/// little about the passage that cites it.
pub(super) fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for token in text.split_whitespace().filter(|t| !t.contains('@')) {
        for part in token.split(|c: char| !c.is_alphanumeric()) {
            out.extend(humps(part).filter(|w| w.chars().count() > 1).map(form));
        }
    }
    out
}

/// The parts of a name in camel case. Several capitals in a row stay together, as in `BM25`.
fn humps(name: &str) -> impl Iterator<Item = &str> {
    let mut starts = vec![0];
    let mut previous: Option<char> = None;
    for (at, c) in name.char_indices() {
        if c.is_uppercase() && previous.is_some_and(char::is_lowercase) {
            starts.push(at);
        }
        previous = Some(c);
    }
    starts.push(name.len());
    (1..starts.len())
        .map(|i| (starts[i - 1], starts[i]))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|(from, to)| &name[from..to])
}

/// A word in lower case without the endings of an English plural, participle or gerund. The result
/// need not be a word. Only equality matters, and two forms that stay apart cost a match and no more.
///
/// See `design@query@search-ranks-by-words` for why this is no library.
fn form(word: &str) -> String {
    let mut word = word.to_lowercase();
    if word.len() <= 3 || !word.bytes().all(|b| b.is_ascii_lowercase()) {
        return word;
    }
    if word.len() > 4 && word.ends_with("ies") {
        word.truncate(word.len() - 3);
        word.push('y');
    } else if word.ends_with("sses") {
        word.truncate(word.len() - 2);
    } else if word.ends_with('s') && !["ss", "us", "is"].iter().any(|e| word.ends_with(e)) {
        word.pop();
    }
    for ending in ["ing", "ed"] {
        let Some(stem) = word.strip_suffix(ending) else {
            continue;
        };
        if stem.len() >= 3 && stem.contains(['a', 'e', 'i', 'o', 'u', 'y']) {
            word.truncate(stem.len());
            let b = word.as_bytes();
            let doubled = b.len() > 3 && b[b.len() - 1] == b[b.len() - 2];
            if doubled && !word.ends_with(['l', 's', 'z']) {
                word.pop();
            }
            break;
        }
    }
    if word.len() > 3 && word.ends_with('e') {
        word.pop();
    }
    if word.len() > 3 && word.ends_with('y') {
        word.pop();
        word.push('i');
    }
    word
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_forms_of_one_word_agree() {
        for forms in [
            &["remove", "removes", "removed", "removing"][..],
            &["copy", "copies", "copied", "copying"],
            &["stop", "stops", "stopped", "stopping"],
            &["pass", "passes", "passed", "passing"],
        ] {
            let found: std::collections::BTreeSet<_> = forms.iter().map(|w| form(w)).collect();
            assert_eq!(found.len(), 1, "{forms:?} gives {found:?}");
        }
    }

    #[test]
    fn words_that_only_look_alike_stay_apart() {
        for (one, other) in [("string", "str"), ("status", "state"), ("need", "ne")] {
            assert_ne!(form(one), form(other));
        }
    }

    #[test]
    fn a_name_in_code_gives_its_parts_and_a_citation_gives_nothing() {
        let index = [form("reverse"), form("index")];
        assert_eq!(words("`ReverseIndex`"), index);
        assert_eq!(words("reverse_index()"), index);
        assert_eq!(words("BM25"), ["bm25"]);
        assert_eq!(words("see `design@parser@reverse-index`."), ["see"]);
        assert_eq!(words("Überprüfung étéÉté"), ["überprüfung", "été", "été"]);
    }
}
