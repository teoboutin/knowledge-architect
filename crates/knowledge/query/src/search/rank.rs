//! Rank passages by the words they share with a question. This is BM25, the usual formula of full
//! text search. See `design@query@search-ranks-by-words`.

use std::collections::{HashMap, HashSet};

use super::words::words;

/// How quickly more occurrences of one word stop counting, and how much a long passage is held back.
/// These are the values that the comparison in `grounding@query@ways-to-search-a-record` used. Its
/// results hardly changed around them.
const REPETITION: f64 = 1.2;
const LENGTH: f64 = 0.6;

/// The words of each passage.
#[derive(Default)]
pub(super) struct Index {
    passages: Vec<Counted>,
    /// How many passages have each word.
    holding: HashMap<String, usize>,
}

struct Counted {
    words: HashMap<String, f64>,
    length: f64,
}

/// What somebody looks for.
pub(super) struct Question {
    text: String,
    /// Each word with its weight, in order, so that the sums below come out the same in every run.
    words: Vec<(String, f64)>,
}

impl Question {
    /// In a long question, such as a draft, a word that comes four times counts twice.
    pub(super) fn new(text: &str) -> Self {
        let mut count = std::collections::BTreeMap::<String, f64>::new();
        for word in words(text) {
            *count.entry(word).or_default() += 1.0;
        }
        Self {
            text: text.to_string(),
            words: count.into_iter().map(|(w, n)| (w, n.sqrt())).collect(),
        }
    }

    /// As it was written.
    pub(super) fn text(&self) -> &str {
        &self.text
    }

    pub(super) fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

impl Index {
    /// Add a passage. Each part comes with its weight, so that a word of the title can count more.
    pub(super) fn add(&mut self, parts: &[(&str, f64)]) {
        let mut counted = Counted {
            words: HashMap::new(),
            length: 0.0,
        };
        for (text, weight) in parts {
            for word in words(text) {
                counted.length += weight;
                *counted.words.entry(word).or_default() += weight;
            }
        }
        for word in counted.words.keys() {
            *self.holding.entry(word.clone()).or_default() += 1;
        }
        self.passages.push(counted);
    }

    /// How much finding the word tells. A word that is everywhere tells almost nothing, so no list of
    /// words to ignore is needed.
    fn weight(&self, word: &str) -> f64 {
        let holding = *self.holding.get(word).unwrap_or(&0) as f64;
        (1.0 + (self.passages.len() as f64 - holding + 0.5) / (holding + 0.5)).ln()
    }

    /// The score of each passage, in the order they were added. Zero without any of the words.
    pub(super) fn scores(&self, question: &Question) -> Vec<f64> {
        let total: f64 = self.passages.iter().map(|p| p.length).sum();
        let average = (total / self.passages.len().max(1) as f64).max(1.0);
        let weights: Vec<(&String, f64)> = question
            .words
            .iter()
            .map(|(word, asked)| (word, asked * self.weight(word)))
            .collect();
        self.passages
            .iter()
            .map(|passage| {
                let long = 1.0 - LENGTH + LENGTH * passage.length / average;
                weights
                    .iter()
                    .filter_map(|(word, weight)| Some((passage.words.get(*word)?, weight)))
                    .map(|(n, weight)| weight * n * (REPETITION + 1.0) / (n + REPETITION * long))
                    .sum()
            })
            .collect()
    }

    /// Which of several texts tells most about why their passage was found, by its position. The first of
    /// equals, so the opening of the passage if none has a word.
    pub(super) fn best<'t>(
        &self,
        question: &Question,
        texts: impl Iterator<Item = &'t str>,
    ) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for (at, text) in texts.enumerate() {
            let held: HashSet<String> = words(text).into_iter().collect();
            let score = question
                .words
                .iter()
                .filter(|(word, _)| held.contains(word))
                .map(|(word, _)| self.weight(word))
                .sum();
            if best.is_none_or(|(_, b)| score > b) {
                best = Some((at, score));
            }
        }
        best.map(|(at, _)| at)
    }

    /// The words of `asked` that no passage has, as they were written.
    pub(super) fn missing<'a>(&self, asked: &'a str) -> Vec<&'a str> {
        let mut seen = HashSet::new();
        asked
            .split_whitespace()
            .filter(|token| {
                let parts = words(token);
                !parts.is_empty() && parts.iter().all(|w| !self.holding.contains_key(w))
            })
            .filter(|token| seen.insert(*token))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(passages: &[&str]) -> Index {
        let mut index = Index::default();
        for passage in passages {
            index.add(&[(passage, 1.0)]);
        }
        index
    }

    fn order(passages: &[&str], asked: &str) -> Vec<usize> {
        let scores = index(passages).scores(&Question::new(asked));
        let mut order: Vec<usize> = (0..passages.len()).filter(|&i| scores[i] > 0.0).collect();
        order.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));
        order
    }

    /// Two passages have one word of the question each. The rarer word decides.
    #[test]
    fn a_rare_word_counts_more_than_a_common_one() {
        let passages = [
            "the file of the import",
            "the file is stale",
            "the file of the export",
            "the file of the report",
        ];
        assert_eq!(order(&passages, "stale file")[0], 1);
    }

    #[test]
    fn a_passage_with_one_of_the_words_is_found_and_one_with_none_is_not() {
        let passages = ["remove an outdated line", "keep the samples"];
        assert_eq!(order(&passages, "stale obsolete outdated"), [0]);
        assert!(order(&passages, "network").is_empty());
    }

    /// Otherwise a long chapter that mentions everything would always win.
    #[test]
    fn of_two_with_the_same_words_the_shorter_comes_first() {
        let long = format!("stale {}", "other words here ".repeat(30));
        assert_eq!(order(&[&long, "a stale line"], "stale"), [1, 0]);
    }

    #[test]
    fn a_word_of_the_title_counts_more() {
        let mut index = Index::default();
        index.add(&[("a line about nothing", 2.0), ("stale words here", 1.0)]);
        index.add(&[("stale words here", 2.0), ("a line about nothing", 1.0)]);
        let scores = index.scores(&Question::new("stale"));
        assert!(scores[1] > scores[0], "{scores:?}");
    }

    #[test]
    fn a_word_that_nothing_has_is_reported_as_it_was_written() {
        let index = index(&["removing a stale line"]);
        assert_eq!(
            index.missing("Removed CRLF stale autocrlf CRLF"),
            ["CRLF", "autocrlf"]
        );
    }
}
