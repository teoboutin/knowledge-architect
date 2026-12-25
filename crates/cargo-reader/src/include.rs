//! Decides whether the `include` and `exclude` patterns of a package keep a file, as
//! `cargo package` does.
//!
//! What Cargo does is in `grounding@cargo-reader@file-patterns`. It also lists the patterns we are
//! known to match differently. Read `design@cargo-reader@package-patterns-matched-here` before you
//! extend the grammar.

use std::fmt;

/// Whether a package whose `include` holds `patterns` packages the file `rel`. The path starts at
/// the package's root and has `/` between its segments.
///
/// The answer is about the patterns alone. Cargo packages some files whatever they say, such as the
/// `Cargo.toml` and the files that `readme` and `license-file` name.
///
/// An empty list means no `include`, as for Cargo. The answer is then `true`, and
/// [`exclude_matches`] says the rest. A list of nothing but comments packages nothing.
///
/// The last pattern that matches the file decides, and it leaves the file out if it opens with `!`.
/// If none matches the file, the directory that holds it is asked in the same way, then the one
/// above, up to the root, which counts as a directory with an empty name.
///
/// - `#` opens a comment. `!` negates a pattern. `\!` and `\#` stand for the character.
/// - White space at the end is dropped, unless a `\` escapes the last space.
/// - A pattern that ends with `/` matches only directories. One with no other `/` matches a name at
///   any depth. Any other starts at the root, with or without a leading `/`.
/// - `*` matches any run of characters but `/`, and `?` one character but `/`.
/// - `[...]` matches one character of a set or a range, and `[!...]` or `[^...]` one outside it,
///   which can be `/`. An unclosed `[` is the character itself.
/// - `{a,b}` matches either alternative. Outside brackets `\` takes the next character literally.
/// - `**` matches any number of whole segments if it is a segment of its own, and is a `*`
///   otherwise. `/**` at the end matches what is inside a directory, and never the directory.
/// - Upper and lower case differ.
///
/// A few odd patterns get another answer than from Cargo, such as one that opens with `**/**/` or
/// holds an empty `{}`. `grounding@cargo-reader@file-patterns` lists those we know.
///
/// # Errors
///
/// Returns a [`PatternError`] that names the first pattern Cargo refuses. `cargo package` then
/// fails and lists no file. Refused are an unclosed `{`, a `}` that closes nothing, a range whose
/// end is below its start and a `\` at the end. Cargo also refuses such a range in an unclosed
/// bracket, as in `[a-*`, which is accepted here.
pub fn include_matches(patterns: &[String], rel: &str) -> Result<bool, PatternError> {
    if patterns.is_empty() {
        return Ok(true);
    }
    let set = Set::parse(patterns)?;
    Ok(set.decides(rel, false) == Some(Verdict::Matched))
}

/// Whether a package whose `exclude` holds `patterns` leaves out the file `rel`, a path as for
/// [`include_matches`]. Ask only for a package whose `include` is unset or empty, since Cargo
/// ignores `exclude` otherwise.
///
/// The grammar is that of [`include_matches`], and the answer is about the patterns alone here too.
/// A `!` pattern brings back a file that a pattern matched by its name. It cannot bring back a file
/// inside a directory that is left out. The package's root is never left out as a directory.
///
/// # Errors
///
/// Returns a [`PatternError`] for a pattern Cargo refuses, as [`include_matches`] does.
pub fn exclude_matches(patterns: &[String], rel: &str) -> Result<bool, PatternError> {
    let set = Set::parse(patterns)?;
    let names: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
    for k in 1..names.len() {
        if set.decides(&names[..k].join("/"), true) == Some(Verdict::Matched) {
            return Ok(true);
        }
    }
    Ok(set.decides(rel, false) == Some(Verdict::Matched))
}

/// A pattern Cargo refuses, so that `cargo package` lists no file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternError {
    pattern: String,
    reason: &'static str,
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the pattern `{}` {}", self.pattern, self.reason)
    }
}

impl std::error::Error for PatternError {}

/// What the patterns that match a path say of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    /// The last of them opens with no `!`.
    Matched,
    /// The last of them opens with `!`.
    Negated,
}

/// The patterns of one list in order, without comments and empty patterns.
struct Set(Vec<Pattern>);

impl Set {
    fn parse(patterns: &[String]) -> Result<Set, PatternError> {
        let mut out = Vec::new();
        for pattern in patterns {
            if let Some(p) = Pattern::parse(pattern).map_err(|reason| PatternError {
                pattern: pattern.clone(),
                reason,
            })? {
                out.push(p);
            }
        }
        Ok(Set(out))
    }

    /// What the patterns say of `path`, a file or, with `is_dir`, a directory. A pattern that
    /// matches the path itself always wins over one that matches a directory above it, wherever the
    /// two stand in the list.
    fn decides(&self, path: &str, is_dir: bool) -> Option<Verdict> {
        let names: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        if let Some(v) = self.last_match(&names.join("/"), is_dir) {
            return Some(v);
        }
        (0..names.len())
            .rev()
            .find_map(|k| self.last_match(&names[..k].join("/"), true))
    }

    fn last_match(&self, path: &str, is_dir: bool) -> Option<Verdict> {
        let chars: Vec<char> = path.chars().collect();
        self.0
            .iter()
            .rev()
            .find(|p| (!p.directory || is_dir) && p.matches(&chars))
            .map(|p| {
                if p.negated {
                    Verdict::Negated
                } else {
                    Verdict::Matched
                }
            })
    }
}

/// One pattern as a glob over the whole path, as Cargo's gitignore reader translates it.
struct Pattern {
    /// Whether it opens with `!`.
    negated: bool,
    /// Whether it ends with `/`, so it matches a directory alone.
    directory: bool,
    /// One glob for each way to choose among the `{a,b}` alternatives. The pattern matches if one
    /// of them does.
    globs: Vec<Vec<Token>>,
}

impl Pattern {
    /// `None` for a comment or an empty pattern. An `Err` is the reason Cargo refuses it.
    fn parse(line: &str) -> Result<Option<Pattern>, &'static str> {
        if line.starts_with('#') {
            return Ok(None);
        }
        let mut line = if line.ends_with("\\ ") {
            line
        } else {
            line.trim_end()
        };
        if line.is_empty() {
            return Ok(None);
        }
        let mut negated = false;
        let mut anchored = false;
        // `\!` and `\#` at the start need no rule here, since `tokens` reads any `\` as an escape.
        if let Some(rest) = line.strip_prefix('!') {
            negated = true;
            line = rest;
        }
        if let Some(rest) = line.strip_prefix('/') {
            line = rest;
            anchored = true;
        }
        let mut directory = false;
        if let Some(rest) = line.strip_suffix('/') {
            directory = true;
            line = rest.strip_suffix('\\').unwrap_or(rest);
        }
        let mut glob = line.to_string();
        // A pattern with no `/` matches a name at any depth.
        if !anchored && !line.contains('/') && !(glob.starts_with("**/") || glob == "**") {
            glob = format!("**/{glob}");
        }
        // Without this the pattern would also match the directory itself.
        if glob.ends_with("/**") {
            glob.push_str("/*");
        }
        let chars: Vec<char> = glob.chars().collect();
        let globs = expand(&chars)?
            .iter()
            .map(|alternative| tokens(alternative))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(Pattern {
            negated,
            directory,
            globs,
        }))
    }

    fn matches(&self, path: &[char]) -> bool {
        self.globs.iter().any(|glob| match glob.as_slice() {
            // `**` alone matches every path. Read as a prefix it would match only the root.
            [Token::RecursivePrefix] => true,
            tokens => glob_match(tokens, path),
        })
    }
}

/// Expands the `{a,b}` groups, nested ones too, into one glob for each choice. An empty alternative
/// is dropped, as Cargo does. Braces in brackets or after a `\` stay, for `tokens` to read.
fn expand(p: &[char]) -> Result<Vec<Vec<char>>, &'static str> {
    let mut i = 0;
    let out = expand_seq(p, &mut i, false)?;
    if i < p.len() {
        return Err("closes with `}` a group it never opened");
    }
    Ok(out)
}

/// Expands `p` from `i` to its end. `inside` a group it stops at the `,` or `}` that ends the
/// alternative, and leaves `i` there.
fn expand_seq(p: &[char], i: &mut usize, inside: bool) -> Result<Vec<Vec<char>>, &'static str> {
    let mut out: Vec<Vec<char>> = vec![Vec::new()];
    let push = |out: &mut Vec<Vec<char>>, c: &[char]| {
        for o in out.iter_mut() {
            o.extend_from_slice(c);
        }
    };
    while *i < p.len() {
        match p[*i] {
            '\\' => {
                let end = (*i + 2).min(p.len());
                push(&mut out, &p[*i..end]);
                *i = end;
            }
            '[' => {
                let end = class_end(p, *i).map_or(*i + 1, |e| e + 1);
                push(&mut out, &p[*i..end]);
                *i = end;
            }
            '{' => {
                *i += 1;
                let mut alternatives: Vec<Vec<char>> = Vec::new();
                loop {
                    let alternative = expand_seq(p, i, true)?;
                    alternatives.extend(alternative.into_iter().filter(|a| !a.is_empty()));
                    match p.get(*i) {
                        Some(',') => *i += 1,
                        Some('}') => {
                            *i += 1;
                            break;
                        }
                        _ => return Err("opens with `{` a group it never closes"),
                    }
                }
                out = out
                    .iter()
                    .flat_map(|prefix| {
                        alternatives.iter().map(move |a| {
                            let mut whole = prefix.clone();
                            whole.extend_from_slice(a);
                            whole
                        })
                    })
                    .collect();
            }
            ',' | '}' if inside => return Ok(out),
            '}' => return Ok(out),
            c => {
                push(&mut out, &[c]);
                *i += 1;
            }
        }
    }
    Ok(out)
}

/// The index of the `]` that closes the bracket opened at `open`.
fn class_end(p: &[char], open: usize) -> Option<usize> {
    let mut i = open + 1;
    if matches!(p.get(i), Some('!') | Some('^')) {
        i += 1;
    }
    let start = i;
    while i < p.len() {
        // A `]` right after the opening is a member of the set.
        if p[i] == ']' && i > start {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// One element of a glob over a whole path.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Literal(char),
    /// `?`: one character but `/`.
    Any,
    /// `*`: any run of characters but `/`.
    Star,
    /// `**/` at the glob's start: nothing, or any run of characters that ends with `/`.
    RecursivePrefix,
    /// `/**` at the glob's end: nothing, `/`, or `/` and any run of characters.
    RecursiveSuffix,
    /// `/**/` inside the glob: `/`, or any run of characters between two `/`.
    RecursiveMiddle,
    /// `[...]`: one character of the ranges, or outside them if negated. Unlike `*` and `?` it can
    /// match a `/`.
    Class {
        negated: bool,
        ranges: Vec<(char, char)>,
    },
}

/// Reads a glob after [`expand`], when no group is left in it.
fn tokens(p: &[char]) -> Result<Vec<Token>, &'static str> {
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0;
    while i < p.len() {
        match p[i] {
            '\\' => {
                let c = *p
                    .get(i + 1)
                    .ok_or("ends with a `\\` that escapes nothing")?;
                out.push(Token::Literal(c));
                i += 2;
            }
            '?' => {
                out.push(Token::Any);
                i += 1;
            }
            '*' if p.get(i + 1) == Some(&'*') => {
                let after = p.get(i + 2).copied();
                let before = i.checked_sub(1).map(|b| p[b]);
                i += 2;
                if out.is_empty() && matches!(after, None | Some('/')) {
                    out.push(Token::RecursivePrefix);
                    if after.is_some() {
                        i += 1;
                    }
                } else if before == Some('/') && after.is_none() {
                    out.pop();
                    out.push(Token::RecursiveSuffix);
                } else if before == Some('/') && after == Some('/') {
                    out.pop();
                    out.push(Token::RecursiveMiddle);
                    i += 1;
                } else {
                    // A `**` that is no segment of its own is a `*`.
                    out.push(Token::Star);
                }
            }
            '*' => {
                out.push(Token::Star);
                i += 1;
            }
            '[' => match class_end(p, i) {
                Some(end) => {
                    out.push(class(&p[i + 1..end])?);
                    i = end + 1;
                }
                // An unclosed bracket is the character itself.
                None => {
                    out.push(Token::Literal('['));
                    i += 1;
                }
            },
            c => {
                out.push(Token::Literal(c));
                i += 1;
            }
        }
    }
    Ok(out)
}

/// Reads what stands between `[` and `]`. A `-` first or last is a member, and so is a `]` first.
fn class(body: &[char]) -> Result<Token, &'static str> {
    let (negated, body) = match body.first() {
        Some('!') | Some('^') => (true, &body[1..]),
        _ => (false, body),
    };
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < body.len() {
        if i + 2 < body.len() && body[i + 1] == '-' {
            if body[i + 2] < body[i] {
                return Err("holds a range whose end is below its start");
            }
            ranges.push((body[i], body[i + 2]));
            i += 3;
        } else {
            ranges.push((body[i], body[i]));
            i += 1;
        }
    }
    Ok(Token::Class { negated, ranges })
}

/// Whether `tokens` match the whole of `path`.
fn glob_match(tokens: &[Token], path: &[char]) -> bool {
    let Some((first, rest)) = tokens.split_first() else {
        return path.is_empty();
    };
    match first {
        Token::Literal(c) => path.first() == Some(c) && glob_match(rest, &path[1..]),
        Token::Any => path.first().is_some_and(|c| *c != '/') && glob_match(rest, &path[1..]),
        Token::Class { negated, ranges } => path.first().is_some_and(|c| {
            ranges.iter().any(|(lo, hi)| lo <= c && c <= hi) != *negated
                && glob_match(rest, &path[1..])
        }),
        Token::Star => (0..=path.len())
            .take_while(|&k| k == 0 || path[k - 1] != '/')
            .any(|k| glob_match(rest, &path[k..])),
        Token::RecursivePrefix => {
            glob_match(rest, path)
                || (path.first() == Some(&'/') && glob_match(rest, &path[1..]))
                || (1..=path.len()).any(|k| path[k - 1] == '/' && glob_match(rest, &path[k..]))
        }
        Token::RecursiveSuffix => {
            glob_match(rest, path)
                || (path.first() == Some(&'/')
                    && (1..=path.len()).any(|k| glob_match(rest, &path[k..])))
        }
        Token::RecursiveMiddle => {
            path.first() == Some(&'/')
                && (1..=path.len()).any(|k| path[k - 1] == '/' && glob_match(rest, &path[k..]))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(patterns: &[&str]) -> Vec<String> {
        patterns.iter().map(|p| p.to_string()).collect()
    }

    /// Whether `include` packages the file `CHANGELOG.md` at the root, and the one in `docs`.
    fn included(patterns: &[&str]) -> (bool, bool) {
        let patterns = strings(patterns);
        let at = |rel| include_matches(&patterns, rel).expect("a pattern Cargo reads");
        (at("CHANGELOG.md"), at("docs/CHANGELOG.md"))
    }

    /// Whether `exclude` keeps the same two files.
    fn kept(patterns: &[&str]) -> (bool, bool) {
        let patterns = strings(patterns);
        let at = |rel| !exclude_matches(&patterns, rel).expect("a pattern Cargo reads");
        (at("CHANGELOG.md"), at("docs/CHANGELOG.md"))
    }

    const BOTH: (bool, bool) = (true, true);
    const ROOT: (bool, bool) = (true, false);
    const DOCS: (bool, bool) = (false, true);
    const NONE: (bool, bool) = (false, false);

    /// Each expected answer is what `cargo package --list` printed, see
    /// `grounding@cargo-reader@file-patterns`. Measure one that you add in the same way, since
    /// guesses about this grammar were often wrong.
    #[test]
    fn the_include_patterns_package_what_cargo_package_lists() {
        for (patterns, want) in [
            (&["CHANGELOG.md"][..], BOTH),
            (&["/CHANGELOG.md"], ROOT),
            (&["*.md"], BOTH),
            (&["/*.md"], ROOT),
            (&["CHANGELOG*"], BOTH),
            (&["**/CHANGELOG.md"], BOTH),
            (&["/**/CHANGELOG.md"], BOTH),
            (&["/**"], BOTH),
            (&["**"], BOTH),
            (&["/*"], BOTH),
            (&["*"], BOTH),
            (&["/"], BOTH),
            (&["/?HANGELOG.md"], ROOT),
            (&["changelog.md"], NONE),
            (&["/CHANGELOG.md/"], NONE),
            (&["CHANGELOG.md/"], NONE),
            (&["/src"], NONE),
            (&[""], NONE),
            (&["   "], NONE),
            (&["."], NONE),
            (&["./CHANGELOG.md"], NONE),
            (&["/src/**", "/README.md"], NONE),
            (&[], BOTH),
            (&["/CHANGELOG.md/**"], NONE),
            (&["CHANGELOG.md/**"], NONE),
            (&["**/CHANGELOG.md/**"], NONE),
            (&["docs/**"], DOCS),
            (&["docs/**/"], NONE),
            (&["/docs/**/*"], DOCS),
            (&["docs/**/CHANGELOG.md"], DOCS),
            (&["/**/CHANGELOG.md/"], NONE),
            (&["*/"], BOTH),
            (&["/*/"], BOTH),
            (&["**/"], BOTH),
            (&["/**/"], BOTH),
            (&["?*/"], DOCS),
            (&["CH**"], BOTH),
            (&["**CHANGELOG.md"], BOTH),
            (&["CHANGELOG\\.md"], BOTH),
            (&["CHANGE\\LOG.md"], BOTH),
            (&["\\CHANGELOG.md"], BOTH),
            (&["CHANGELOG.m\\?"], NONE),
            (&["CHANGELOG.md "], BOTH),
            (&["CHANGELOG.md\t"], BOTH),
            (&["CHANGELOG.md\\ "], NONE),
            (&[" CHANGELOG.md"], NONE),
            (&["#CHANGELOG.md"], NONE),
            (&["CHANGELOG.md", "#!CHANGELOG.md"], BOTH),
            (&["\\#CHANGELOG.md"], NONE),
            (&["\\!CHANGELOG.md"], NONE),
            (&["\\!CHANGELOG.md", "/CHANGELOG.md"], ROOT),
            (&["{CHANGELOG,README}.md"], BOTH),
            (&["{docs/CHANGELOG.md,x}"], DOCS),
            (&["/{CHANGELOG.md,x}"], ROOT),
            (&["{a,{b,CHANGELOG.md}}"], BOTH),
            (&["{,docs/}CHANGELOG.md"], DOCS),
            (&["/{**/,}CHANGELOG.md"], BOTH),
            (&["[C"], NONE),
            (&["CHANGELOG.md", "[x"], BOTH),
            (&["/[C]HANGELOG.md"], ROOT),
            (&["/[A-D]HANGELOG.md"], ROOT),
            (&["/[C-C]HANGELOG.md"], ROOT),
            (&["/[a-z]HANGELOG.md"], NONE),
            (&["/[!C]HANGELOG.md"], NONE),
            (&["/[^X]HANGELOG.md"], ROOT),
            (&["/[^C]HANGELOG.md"], NONE),
            (&["/[]]HANGELOG.md"], NONE),
            (&["/[]C]HANGELOG.md"], ROOT),
            (&["/[!]]HANGELOG.md"], ROOT),
            (&["/[\\]]HANGELOG.md"], NONE),
            (&["/[B-]HANGELOG.md"], NONE),
            (&["/[a-]HANGELOG.md"], NONE),
            (&["/[-C]HANGELOG.md"], ROOT),
            (&["/[C-]HANGELOG.md"], ROOT),
            (&["/[A-C-]HANGELOG.md"], ROOT),
            (&["/docs[!x]CHANGELOG.md"], DOCS),
            (&["/docs[/]CHANGELOG.md"], DOCS),
            (&["/docs?CHANGELOG.md"], NONE),
        ] {
            assert_eq!(included(patterns), want, "{patterns:?}");
        }
    }

    /// Each expected answer was measured with Cargo. The order in the list counts only among the
    /// patterns that match the file itself.
    #[test]
    fn the_patterns_of_the_file_itself_decide_before_its_directories() {
        for (patterns, want) in [
            (&["/CHANGELOG.md", "!CHANGELOG.md"][..], NONE),
            (&["!CHANGELOG.md", "/CHANGELOG.md"], ROOT),
            (&["/*", "!/CHANGELOG.md"], DOCS),
            (&["docs", "!docs/CHANGELOG.md"], NONE),
            (&["!docs/CHANGELOG.md", "docs"], NONE),
            (&["docs/CHANGELOG.md", "!docs"], DOCS),
            (&["docs/", "!CHANGELOG.md"], NONE),
            (&["!CHANGELOG.md", "/docs/"], NONE),
            (&["!CHANGELOG.md", "/"], NONE),
            (&["/", "!*.md"], NONE),
            (&["*", "!*/"], BOTH),
            (&["CHANGELOG.md", "!*/"], BOTH),
            (&["CHANGELOG.md", "!/"], BOTH),
            (&["!"], NONE),
            (&["CHANGELOG.md", "!"], NONE),
            (&["CHANGELOG.md", "!   "], NONE),
            (&["/[C]HANGELOG.md", "!/[\\C]HANGELOG.md"], NONE),
        ] {
            assert_eq!(included(patterns), want, "{patterns:?}");
        }
    }

    /// Measured with a file named `[C`.
    #[test]
    fn an_unclosed_bracket_is_the_character_itself() {
        assert_eq!(include_matches(&strings(&["[C"]), "[C"), Ok(true));
        assert_eq!(
            include_matches(&strings(&["/[C"]), "CHANGELOG.md"),
            Ok(false)
        );
    }

    /// Measured with files named `#x` and `!x`.
    #[test]
    fn a_comment_and_an_escaped_opening_are_read_as_cargo_reads_them() {
        for (pattern, rel, want) in [
            ("#x", "#x", false),
            ("\\#x", "#x", true),
            ("/\\#x", "#x", true),
            ("\\!x", "!x", true),
            ("!x", "!x", false),
        ] {
            assert_eq!(
                include_matches(&strings(&[pattern]), rel),
                Ok(want),
                "{pattern}"
            );
        }
    }

    /// Measured with Cargo. A later `!` pattern brings back a file, and never one inside a
    /// directory that is left out.
    #[test]
    fn the_exclude_patterns_leave_out_what_cargo_package_does_not_list() {
        for (patterns, want) in [
            (&["/CHANGELOG.md"][..], DOCS),
            (&["CHANGELOG.md"], NONE),
            (&[], BOTH),
            (&["*/"], NONE),
            (&["/"], NONE),
            (&["*/", "!CHANGELOG.md"], ROOT),
            (&["/", "!CHANGELOG.md"], ROOT),
            (&["**", "!CHANGELOG.md"], ROOT),
            (&["docs", "!docs/CHANGELOG.md"], ROOT),
            (&["docs/", "!CHANGELOG.md"], ROOT),
            (&["docs", "!docs"], BOTH),
            (&["*.md", "!CHANGELOG.md"], BOTH),
            (&["CHANGELOG.md", "!/"], NONE),
            (&["CHANGELOG.md/**"], BOTH),
            (&["CHANGELOG.md "], NONE),
            (&["!"], BOTH),
            (&["CHANGELOG.md", "!"], BOTH),
            (&["{CHANGELOG,X}.md"], NONE),
        ] {
            assert_eq!(kept(patterns), want, "{patterns:?}");
        }
    }

    /// The refused pattern comes first and a sound one follows, so skipping the bad one would pass
    /// as an answer.
    #[test]
    fn a_pattern_cargo_refuses_is_an_error() {
        for pattern in [
            "/[z-a]HANGELOG.md",
            "{CHANGELOG.md",
            "CHANGELOG.md}",
            "CHANGELOG.md\\",
        ] {
            let patterns = strings(&[pattern, "/CHANGELOG.md"]);
            let error = include_matches(&patterns, "CHANGELOG.md").expect_err(pattern);
            assert!(error.to_string().contains(pattern), "{error}");
            assert!(
                exclude_matches(&patterns, "CHANGELOG.md").is_err(),
                "{pattern}"
            );
        }
    }
}
