//! Find a phrase wherever a line breaks and whatever marks stand in it. See
//! `design@query@search-finds-a-phrase`.

use std::collections::BTreeSet;
use std::ops::Range;

/// The words of a text in lower case, with one space between two.
struct Plain {
    text: String,
    /// For each byte of `text`, where its character begins in the source.
    origins: Vec<usize>,
}

impl Plain {
    /// `targets` tells whether the target of a Markdown link belongs to the text. It stands between
    /// two words of the sentence, and somebody can also look for the target itself.
    fn of(source: &str, targets: bool) -> Self {
        let mut plain = Self {
            text: String::with_capacity(source.len()),
            origins: Vec::with_capacity(source.len()),
        };
        let mut previous = None;
        let mut chars = source.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            let next = chars.peek().map(|&(_, c)| c);
            let named = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            match c {
                // A reader sees one word in `show`s and in un**changed**.
                '`' | '*' => continue,
                // Markdown writes foo\_bar for a name outside backticks.
                '\\' if matches!(next, Some('_' | '*')) => continue,
                // The end of a line in a string literal, `\n` as well as a lone backslash.
                '\\' => {
                    chars.next_if(|(_, c)| matches!(c, 'n' | 'r' | 't'));
                    plain.space(at);
                }
                // Both [a link](page.md) and [a link][name].
                '(' | '[' if previous == Some(']') && !targets => {
                    let line = source[at..].lines().next().unwrap_or_default();
                    if let Some(end) = line.find(if c == '(' { ')' } else { ']' }) {
                        while chars.next_if(|&(i, _)| i <= at + end).is_some() {}
                    }
                    plain.space(at);
                }
                // One inside a name belongs to it, and one around a word is emphasis.
                '_' if named(previous) && named(next) => plain.push(c, at),
                c if c.is_alphanumeric() => {
                    for lower in c.to_lowercase() {
                        plain.push(lower, at);
                    }
                }
                _ => plain.space(at),
            }
            previous = Some(c);
        }
        plain
    }

    fn space(&mut self, at: usize) {
        if !self.text.is_empty() && !self.text.ends_with(' ') {
            self.push(' ', at);
        }
    }

    fn push(&mut self, c: char, at: usize) {
        self.text.push(c);
        self.origins.resize(self.text.len(), at);
    }
}

/// A phrase, ready to be looked for in many texts.
pub(super) struct Phrase(String);

impl Phrase {
    /// `None` without a word.
    pub(super) fn new(phrase: &str) -> Option<Self> {
        let text = Plain::of(phrase, true).text.trim().to_string();
        (!text.is_empty()).then_some(Self(text))
    }

    /// From the first character of each place to its last, as bytes of `source`, in order.
    pub(super) fn places(&self, source: &str) -> Vec<Range<usize>> {
        Self::places_of(&[self], source).remove(0)
    }

    /// As [`Phrase::places`], for several phrases. It reads the text once for all of them.
    pub(super) fn places_of(phrases: &[&Self], source: &str) -> Vec<Vec<Range<usize>>> {
        let mut found = vec![BTreeSet::new(); phrases.len()];
        if phrases.is_empty() {
            return Vec::new();
        }
        for targets in [false, true] {
            let plain = Plain::of(source, targets);
            for (phrase, found) in phrases.iter().zip(&mut found) {
                for (at, _) in plain.text.match_indices(&phrase.0) {
                    found.insert((plain.origins[at], plain.origins[at + phrase.0.len() - 1]));
                }
            }
        }
        let ranges = |places: BTreeSet<(usize, usize)>| places.into_iter().map(|(a, b)| a..b);
        found.into_iter().map(|p| ranges(p).collect()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first and the last line of each place.
    fn places(phrase: &str, source: &str) -> Vec<(usize, usize)> {
        let line = |at: usize| source[..at].matches('\n').count() + 1;
        let places = Phrase::new(phrase).unwrap().places(source);
        places
            .iter()
            .map(|r| (line(r.start), line(r.end)))
            .collect()
    }

    /// The case that a `grep` missed. The rule was thought gone, and stood across two lines.
    #[test]
    fn a_line_break_and_marks_do_not_hide_a_phrase() {
        for source in [
            "It is never an issue here.",
            "It is never\nan issue here.",
            "It is never\r\nan issue here.",
            "It is **never an**\n   _issue_ here.",
            "It is __never__ ~~an~~ issue here.",
            "/// It is `never`\n/// an issue here.",
            "//! > It is never\n//! > an issue here.",
            "> > It is never\n> > an issue here.",
            "# It is never\n# an issue here.",
            "-- It is never\n-- an issue here.",
            " * It is never\n * an issue here.",
            "\"It is Never \\\n   an issue here.\"",
            "\"It is never\\n\\\n   an issue here.\"",
            "It is [never an](../a/page.md#part) issue here.",
            "It is [never an](a.md) issue (here).",
            "It is [never an][a-page] issue here.",
            "It is `never` an `issue`s here.",
            "It is n**ever** an is*sue* here.",
        ] {
            assert_eq!(places("never an issue", source).len(), 1, "{source}");
        }
    }

    /// A path or a sign can begin a wrapped line. It must not be taken for the sign of a comment on
    /// one side alone.
    #[test]
    fn a_line_can_begin_with_any_sign() {
        for (phrase, source) in [
            (
                "it in /proc/PID also",
                "Looking for it in\n/proc/PID also works.",
            ),
            (
                "of #stage-one in prose",
                "the significance of\n#stage-one in prose",
            ),
            ("are the pool’s “slots”", "are the\npool's \"slots\""),
            ("are the pool's \"slots\"", "are the pool’s\n“slots”"),
        ] {
            assert_eq!(places(phrase, source), [(1, 2)], "{phrase}");
        }
    }

    #[test]
    fn each_place_gives_its_lines() {
        let source = "one\nnever an\nissue\n\nnever an issue, never an issue\n";
        assert_eq!(places("Never  an\nissue", source), [(2, 3), (5, 5), (5, 5)]);
    }

    #[test]
    fn a_name_keeps_its_underscores() {
        assert_eq!(places("reverse_index", "a `reverse_index` b"), [(1, 1)]);
        assert_eq!(places("reverse_index", "a reverse\\_index b"), [(1, 1)]);
        assert!(places("reverse index", "a `reverse_index` b").is_empty());
    }

    /// The target is no part of the sentence, and can be what somebody renames.
    #[test]
    fn the_target_of_a_link_is_found_too() {
        assert_eq!(
            places("page.md#part", "It is [so](../a/page.md#part)."),
            [(1, 1)]
        );
        assert_eq!(places("row 3 column 4", "row[3][column][4]"), [(1, 1)]);
    }

    /// `İ` is longer in lower case, so an offset must not be taken over from the source.
    #[test]
    fn a_letter_that_grows_in_lower_case_keeps_the_place_right() {
        assert_eq!(places("issue", "İİİİ\nan issue"), [(2, 2)]);
    }

    #[test]
    fn a_phrase_without_a_word_is_none() {
        assert!(Phrase::new(" ** ` ").is_none());
        assert!(Phrase::new("").is_none());
    }
}
