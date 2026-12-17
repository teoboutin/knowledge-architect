//! The redaction of `transcript show --redact`: the machine's private data replaced in every string
//! `show` prints, by the rows of [`ROWS`], in their order, each replacement counted under its row,
//! per `design@transcript@show-redacts-private-data`; and the user-level file `redact.toml`, which
//! adds the owner's terms and the opt-in on paths outside the project, per
//! `design@transcript@user-level-redaction-file`.
//!
//! A side domain of the crate, applied by `crate::command` at each print site of `show`, never in
//! `crate::output`, which stays a copy of the writer, per
//! `design@transcript@redaction-at-the-print-sites`. The logic is [`Redaction`], built
//! from explicit inputs, and the functions that choose the home, the user, the file's location and
//! the spellings of a path from raw values, each tested over plain strings;
//! [`Redaction::from_env`] reads those raw values, the environment, the hostname, the canonical
//! forms and the file's text, and decides nothing a test of the logic should cover.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The rows of the mapping, in the order they apply, each named as its count is: no row rewrites a
/// placeholder an earlier row wrote, and each replacement is counted under the row that made it,
/// per `design@transcript@show-redacts-private-data` and `design@transcript@redaction-counted-last`;
/// the last three in the order of `design@transcript@email-then-terms-then-hostname`.
const ROWS: [&str; 8] = [
    "project",
    "outside the project",
    "home",
    "other homes",
    "user",
    "email",
    "terms",
    "host",
];
const PROJECT: usize = 0;
const OUTSIDE: usize = 1;
const HOME: usize = 2;
const OTHER_HOMES: usize = 3;
const USER: usize = 4;
const EMAIL: usize = 5;
const TERMS: usize = 6;
const HOST: usize = 7;

/// What the user-level file holds: the owner's terms, the opt-in, and the keys this version does
/// not know, which are skipped and named in the header.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Config {
    pub(crate) terms: Vec<String>,
    pub(crate) paths_outside_project: bool,
    pub(crate) unknown_keys: Vec<String>,
}

/// Parse the text of `redact.toml`, per `design@transcript@user-level-redaction-file`. Both keys
/// are optional; a key this version does not know is kept in `unknown_keys` and skipped, per
/// `design@transcript@unknown-redaction-key-skipped-and-named`.
///
/// `Err` naming the problem where the text is no TOML, `terms` is no list of strings,
/// `paths-outside-project` is no boolean, or a term is empty or whitespace alone, which would match
/// at every position or at every space, per `design@transcript@redaction-refuses-before-printing`.
pub(crate) fn parse_config(text: &str) -> Result<Config, String> {
    let table: toml::Table = text
        .parse()
        // TOML diagnostics can quote the owner's private terms.
        .map_err(|_| "redact.toml is no valid TOML")?;
    let mut config = Config::default();
    for (key, value) in &table {
        match key.as_str() {
            "terms" => {
                let list = value
                    .as_array()
                    .ok_or("redact.toml: `terms` is a list of strings")?;
                for term in list {
                    let term = term
                        .as_str()
                        .ok_or("redact.toml: `terms` is a list of strings")?;
                    if term.trim().is_empty() {
                        return Err(
                            "redact.toml: a term of `terms` is empty or whitespace alone"
                                .to_string(),
                        );
                    }
                    config.terms.push(term.to_string());
                }
            }
            "paths-outside-project" => {
                config.paths_outside_project = value
                    .as_bool()
                    .ok_or("redact.toml: `paths-outside-project` is true or false")?;
            }
            other => config.unknown_keys.push(other.to_string()),
        }
    }
    Ok(config)
}

/// A value of the environment, an empty one read as unset.
fn set(value: Option<OsString>) -> Option<OsString> {
    value.filter(|v| !v.is_empty())
}

/// What [`Redaction::from_env`] reads of the machine, raw, for the pure functions below to choose
/// from: each variable as the environment holds it, `None` where it is absent.
struct Machine {
    windows: bool,
    home: Option<OsString>,
    userprofile: Option<OsString>,
    user: Option<OsString>,
    username: Option<OsString>,
    xdg_config_home: Option<OsString>,
    appdata: Option<OsString>,
}

/// The home directory: `HOME`, or on Windows `USERPROFILE` where `HOME` is unset or empty.
///
/// `Err` naming the variable where none is set and not empty, per
/// `design@transcript@redaction-refuses-before-printing`.
fn home_dir(machine: &Machine) -> Result<PathBuf, String> {
    if let Some(home) = set(machine.home.clone()) {
        return Ok(PathBuf::from(home));
    }
    if machine.windows {
        set(machine.userprofile.clone())
            .map(PathBuf::from)
            .ok_or_else(|| {
                "--redact: neither HOME nor USERPROFILE is set, so the home directory cannot be \
                 redacted"
                    .to_string()
            })
    } else {
        Err("--redact: HOME is not set, so the home directory cannot be redacted".to_string())
    }
}

/// Where `redact.toml` sits: under `%APPDATA%\knowledge-architect` on Windows, and on Linux and
/// macOS under `$XDG_CONFIG_HOME/knowledge-architect`, or `~/.config/knowledge-architect` where
/// that is unset, empty or relative, as the XDG Base Directory specification resolves the base of
/// user configuration, per `design@transcript@user-level-redaction-file`.
///
/// `Err` naming `APPDATA` where, on Windows, it is unset or empty, per
/// `design@transcript@redaction-refuses-before-printing`.
// A relative `XDG_CONFIG_HOME` reads as unset, as the XDG Base Directory specification asks, per
// `path@transcript@docs/grounding/xdg-base-directory.md`. Read against the working directory,
// which is the project, such a value would also let a project's tree supply the file.
fn config_path(machine: &Machine, home: &Path) -> Result<PathBuf, String> {
    let base = if machine.windows {
        set(machine.appdata.clone())
            .map(PathBuf::from)
            .ok_or_else(|| {
                "--redact: APPDATA is not set, so redact.toml cannot be found".to_string()
            })?
    } else {
        set(machine.xdg_config_home.clone())
            .map(PathBuf::from)
            .filter(|base| base.is_absolute())
            .unwrap_or_else(|| home.join(".config"))
    };
    Ok(base.join("knowledge-architect").join("redact.toml"))
}

/// The local user name: `USER`, or on Windows `USERNAME`, each where set and not empty, or else
/// the last component of the home directory, per `design@transcript@user-and-host-names`.
fn user_name(machine: &Machine, home: &Path) -> Option<String> {
    set(machine.user.clone())
        .or_else(|| {
            if machine.windows {
                set(machine.username.clone())
            } else {
                None
            }
        })
        .map(|u| u.to_string_lossy().into_owned())
        .or_else(|| home.file_name().map(|n| n.to_string_lossy().into_owned()))
}

/// A path as the transcript writes it: its display, with no verbatim prefix `\\?\`, which a
/// canonical path holds on Windows and the harness never writes, and no trailing separator.
fn spelled(path: &Path) -> String {
    let text = path.display().to_string();
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    text.trim_end_matches(['/', '\\']).to_string()
}

/// A path as written and as its canonical form, symbolic links resolved, each once: a path with
/// no component, such as `/`, is left out, since it would match every separator.
fn spellings(written: &Path, canonical: Option<&Path>) -> Vec<String> {
    let mut out = Vec::new();
    for candidate in std::iter::once(written).chain(canonical) {
        let text = spelled(candidate);
        let has_component = text
            .split(['/', '\\'])
            .any(|c| !c.is_empty() && !c.ends_with(':'));
        if has_component && !out.contains(&text) {
            out.push(text);
        }
    }
    out
}

/// Git can report a checkout under the resolved temporary directory,
/// while a client uses the original prefix. Only reverse known directory
/// mappings. Never follow a path supplied by the transcript for redaction.
fn checkout_spellings(roots: &[PathBuf]) -> Vec<String> {
    let prefixes = std::env::var_os("TMPDIR").map(PathBuf::from).into_iter();
    // Windows uses its own temporary directory selection. Its spelling
    // can differ from both Git's and the final path returned by Windows.
    #[cfg(windows)]
    #[expect(
        clippy::disallowed_methods,
        reason = "Read the Windows temporary path for redaction. No scratch directory is created."
    )]
    let prefixes = prefixes.chain([std::env::temp_dir()]);
    #[cfg(unix)]
    let prefixes = prefixes.chain([PathBuf::from("/var"), PathBuf::from("/tmp")]);
    let aliases: Vec<_> = prefixes
        .filter(|p| p.is_absolute())
        .filter_map(|path| {
            let resolved = path.canonicalize().ok()?;
            (resolved != path && resolved.parent().is_some()).then_some((path, resolved))
        })
        .collect();
    let mut names = Vec::new();
    for root in roots {
        let canonical = root.canonicalize().ok();
        names.extend(spellings(root, canonical.as_deref()));
        if let Some(full) = canonical {
            for (written, resolved) in &aliases {
                if let Ok(suffix) = full.strip_prefix(resolved) {
                    names.extend(spellings(&written.join(suffix), None));
                }
            }
        }
    }
    names
}

/// The harness's encoded form of a path, the name it gives a project's directory: each character
/// that is no ASCII letter or digit written `-`, per `design@transcript@home-paths-from-tilde`.
fn encoded(path: &str) -> String {
    path.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// One piece of a text being redacted: text no row has replaced yet, or a placeholder a row wrote,
/// which no later row reads.
enum Piece {
    Raw(String),
    Placed(&'static str),
}

impl Piece {
    fn first(&self) -> Option<char> {
        match self {
            Piece::Raw(s) => s.chars().next(),
            Piece::Placed(s) => s.chars().next(),
        }
    }
    fn last(&self) -> Option<char> {
        match self {
            Piece::Raw(s) => s.chars().next_back(),
            Piece::Placed(s) => s.chars().next_back(),
        }
    }
}

/// A character that can continue a path segment: past a home or a project root, it makes the match
/// another directory's name, as `/home/alicex` is not under `/home/alice`; before one, it makes the
/// match the end of a longer path or name, as `/mnt/backup/home/alice` or `--root` for an encoded
/// home `-root`. The bounds are those of `design@transcript@home-paths-from-tilde`.
fn continues_segment(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')
}

/// The redaction of one run of `show --redact`, with its counts.
pub(crate) struct Redaction {
    /// The project roots, plain, longest first.
    roots: Vec<String>,
    /// The project roots, encoded, longest first.
    encoded_roots: Vec<String>,
    homes: Vec<String>,
    encoded_homes: Vec<String>,
    user: Option<String>,
    /// The hostname's full name, then its first label where it differs.
    hosts: Vec<String>,
    terms: Vec<regex::Regex>,
    paths_outside_project: bool,
    /// The keys of `redact.toml` this version skips, each named in the header.
    unknown_keys: Vec<String>,
    counts: [usize; 8],
}

impl Redaction {
    /// The redaction of the project roots and the home directory, each given by its
    /// [`spellings`], the user name, the hostname and the file's terms and opt-in. It reads
    /// nothing of the machine.
    fn new(
        roots: &[String],
        homes: &[String],
        user: Option<String>,
        hostname: Option<String>,
        config: Config,
    ) -> Redaction {
        let mut plain_roots = roots.to_vec();
        plain_roots.sort_by_key(|s| std::cmp::Reverse(s.len()));
        plain_roots.dedup();
        let mut encoded_roots: Vec<String> = plain_roots.iter().map(|r| encoded(r)).collect();
        encoded_roots.sort_by_key(|s| std::cmp::Reverse(s.len()));
        encoded_roots.dedup();
        let mut homes = homes.to_vec();
        homes.sort_by_key(|s| std::cmp::Reverse(s.len()));
        homes.dedup();
        let mut encoded_homes: Vec<String> = homes.iter().map(|h| encoded(h)).collect();
        encoded_homes.sort_by_key(|s| std::cmp::Reverse(s.len()));
        encoded_homes.dedup();
        let mut hosts = Vec::new();
        if let Some(name) = hostname.filter(|h| !h.is_empty()) {
            let label = name.split('.').next().unwrap_or("").to_string();
            hosts.push(name);
            if !label.is_empty() && !hosts.contains(&label) {
                hosts.push(label);
            }
        }
        // Each term an escaped literal, per `design@transcript@term-matched-literally`, matched
        // case-insensitively, which folds case by Unicode, per
        // `design@transcript@terms-matched-whatever-their-case`.
        let terms = config
            .terms
            .iter()
            .map(|t| {
                regex::RegexBuilder::new(&regex::escape(t))
                    .case_insensitive(true)
                    .build()
                    .expect("an escaped literal parses")
            })
            .collect();
        Redaction {
            roots: plain_roots,
            encoded_roots,
            homes,
            encoded_homes,
            user: user.filter(|u| !u.is_empty()),
            hosts,
            terms,
            paths_outside_project: config.paths_outside_project,
            unknown_keys: config.unknown_keys,
            counts: [0; 8],
        }
    }

    /// The redaction of this machine: the home directory, the user name, the hostname, and
    /// `redact.toml`, read before anything is printed. It reads the raw values alone, the
    /// variables, the hostname, the canonical form of each root and of the home, and the file's
    /// text; the functions it hands them to choose from them.
    ///
    /// `Err`, a refusal with exit 2, where the home directory is unset or empty, `APPDATA` is unset
    /// or empty on Windows, or the file cannot be read or is refused by [`parse_config`], per
    /// `design@transcript@redaction-refuses-before-printing`. A missing file holds
    /// no terms and leaves the opt-in off.
    pub(crate) fn from_env(roots: &[PathBuf]) -> Result<Redaction, String> {
        let var = std::env::var_os;
        let machine = Machine {
            windows: cfg!(windows),
            home: var("HOME"),
            userprofile: var("USERPROFILE"),
            user: var("USER"),
            username: var("USERNAME"),
            xdg_config_home: var("XDG_CONFIG_HOME"),
            appdata: var("APPDATA"),
        };
        let home = home_dir(&machine)?;
        let path = config_path(&machine, &home)?;
        let config = match std::fs::read_to_string(&path) {
            Ok(text) => parse_config(&text)?,
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    && std::fs::symlink_metadata(&path)
                        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
            {
                Config::default()
            }
            // No redaction rules are available to protect a path or OS diagnostic yet.
            Err(_) => return Err("--redact: cannot read redact.toml".into()),
        };
        let user = user_name(&machine, &home);
        // The hostname as the system reports it, through the crate `gethostname`: the standard
        // library reads none, and a call to the system needs `unsafe` code, which every crate of
        // the workspace forbids, per `design@methodology@no-security-axis`.
        let hostname = gethostname::gethostname().to_string_lossy().into_owned();
        let root_spellings = checkout_spellings(roots);
        let home_spellings = spellings(&home, home.canonicalize().ok().as_deref());
        Ok(Redaction::new(
            &root_spellings,
            &home_spellings,
            user,
            Some(hostname),
            config,
        ))
    }

    /// The header's lines this redaction adds: one per key of `redact.toml` this version skips,
    /// each as the JSON object `--json` prints and the text otherwise, per
    /// `design@transcript@unknown-redaction-key-skipped-and-named`.
    pub(crate) fn notes(&self) -> Vec<(Value, String)> {
        self.unknown_keys
            .iter()
            .map(|key| {
                let text = format!(
                    "redact.toml: the key {key:?} is ignored by this version of the binary"
                );
                (
                    json!({"header": "redact-unknown-key", "key": key, "text": text}),
                    format!("# {text}"),
                )
            })
            .collect()
    }

    /// The counts line, the last line `show --redact` prints: as the JSON object `--json` prints
    /// and the text otherwise, per `design@transcript@redaction-counted-last`.
    pub(crate) fn counts_line(&self) -> (Value, String) {
        let mut map = serde_json::Map::new();
        for (row, count) in ROWS.iter().zip(self.counts) {
            map.insert((*row).to_string(), json!(count));
        }
        let text = ROWS
            .iter()
            .zip(self.counts)
            .map(|(row, count)| format!("{row} {count}"))
            .collect::<Vec<_>>()
            .join(", ");
        (
            json!({ "redacted": Value::Object(map) }),
            format!("# redacted: {text}"),
        )
    }

    /// Every string of `value` redacted, its keys and its other values kept; its caller,
    /// `emit_value` in `crate::command`, serialises the result after, and says why.
    pub(crate) fn value(&mut self, value: Value) -> Value {
        match value {
            Value::String(s) => Value::String(self.text(&s)),
            Value::Array(items) => Value::Array(items.into_iter().map(|v| self.value(v)).collect()),
            Value::Object(map) => {
                Value::Object(map.into_iter().map(|(k, v)| (k, self.value(v))).collect())
            }
            other => other,
        }
    }

    /// The text with each row applied, in order.
    pub(crate) fn text(&mut self, text: &str) -> String {
        let mut pieces = vec![Piece::Raw(text.to_string())];
        let roots: Vec<String> = self.roots.clone();
        let encoded_roots = self.encoded_roots.clone();
        for root in &roots {
            self.prefix(&mut pieces, root, PROJECT, "<project>", false);
        }
        // Under the opt-in, every path the plain roots left is outside the project, since a path
        // under a plain root now opens `<project>`, which opens no path; the opt-in reads them
        // before the encoded roots, so a path that holds an encoded root, as the transcript
        // directory's `projects/<encoded root>/` does, is written `<outside the project>` whole.
        if self.paths_outside_project {
            self.apply(&mut pieces, OUTSIDE, "<outside the project>", outside_paths);
        }
        for root in &encoded_roots {
            self.prefix(&mut pieces, root, PROJECT, "<project>", true);
        }
        let homes = self.homes.clone();
        let encoded_homes = self.encoded_homes.clone();
        for home in &homes {
            self.prefix(&mut pieces, home, HOME, "~", false);
        }
        for home in &encoded_homes {
            self.prefix(&mut pieces, home, HOME, "~", true);
        }
        self.apply(&mut pieces, OTHER_HOMES, "<home>", other_homes);
        // The user name as a whole path segment: a separator before it, and after it a separator,
        // the end of the text or a character that cannot continue a segment, so a final segment
        // such as `/tmp/alice` is one, and a word of prose, with no separator before it, never is,
        // per `design@transcript@user-and-host-names`, which bounds the hostname as a whole word.
        if let Some(user) = self.user.clone() {
            self.apply(&mut pieces, USER, "<user>", |s, before, after| {
                bounded(s, &user, before, after, |prev, next| {
                    matches!(prev, Some('/' | '\\'))
                        && next.is_none_or(|c| matches!(c, '/' | '\\') || !continues_segment(c))
                })
            });
        }
        // An address, then a term, then the hostname: the hostname, a short word, inside an
        // address's domain or inside a term would cut either before its own row could match it,
        // per `design@transcript@email-then-terms-then-hostname`.
        self.apply(&mut pieces, EMAIL, "<email>", addresses);
        for term in self.terms.clone() {
            self.apply(&mut pieces, TERMS, "<redacted>", |s, _, _| {
                term.find_iter(s).map(|m| (m.start(), m.end())).collect()
            });
        }
        for host in self.hosts.clone() {
            self.apply(&mut pieces, HOST, "<host>", |s, before, after| {
                let word = |c: Option<char>| c.is_none_or(|c| !c.is_ascii_alphanumeric());
                bounded(s, &host, before, after, |prev, next| {
                    word(prev) && word(next)
                })
            });
        }
        pieces
            .iter()
            .map(|p| match p {
                Piece::Raw(s) => s.as_str(),
                Piece::Placed(s) => s,
            })
            .collect()
    }

    /// A home directory or a project root, matched where the character before it continues no
    /// path segment, as [`continues_segment`] tells, so a match opens a path and does not end a
    /// longer name, and where the character after it ends a path segment: for a plain form, a
    /// separator, the end of the text or a character that cannot continue a segment; for an
    /// encoded form, the end of the text or no ASCII letter or digit, so the encoded home before
    /// `-dev-other` is written `~` with the `-` kept.
    fn prefix(
        &mut self,
        pieces: &mut Vec<Piece>,
        prefix: &str,
        row: usize,
        placeholder: &'static str,
        encoded_form: bool,
    ) {
        self.apply(pieces, row, placeholder, |s, before, after| {
            let mut found = Vec::new();
            let mut from = 0;
            while let Some(at) = s[from..].find(prefix) {
                let start = from + at;
                let end = start + prefix.len();
                let prev = s[..start].chars().next_back().or(before);
                let next = s[end..].chars().next().or(after);
                let opens = prev.is_none_or(|c| !continues_segment(c));
                let whole = opens
                    && match next {
                        None => true,
                        Some(c) if encoded_form => !c.is_ascii_alphanumeric(),
                        Some(c) => matches!(c, '/' | '\\') || !continues_segment(c),
                    };
                if whole {
                    found.push((start, end));
                    from = end;
                } else {
                    from = start + s[start..].chars().next().map_or(1, char::len_utf8);
                }
            }
            found
        });
    }

    /// Replace in each raw piece the ranges `find` returns, given the characters before and after
    /// the piece, with `placeholder`, counted under `row`.
    fn apply(
        &mut self,
        pieces: &mut Vec<Piece>,
        row: usize,
        placeholder: &'static str,
        find: impl Fn(&str, Option<char>, Option<char>) -> Vec<(usize, usize)>,
    ) {
        let neighbours: Vec<(Option<char>, Option<char>)> = (0..pieces.len())
            .map(|i| {
                let before = i.checked_sub(1).and_then(|j| pieces[j].last());
                (before, pieces.get(i + 1).and_then(Piece::first))
            })
            .collect();
        let mut out = Vec::with_capacity(pieces.len());
        for (piece, (before, after)) in std::mem::take(pieces).into_iter().zip(neighbours) {
            let Piece::Raw(text) = piece else {
                out.push(piece);
                continue;
            };
            let mut last = 0;
            for (start, end) in find(&text, before, after) {
                if start > last {
                    out.push(Piece::Raw(text[last..start].to_string()));
                }
                out.push(Piece::Placed(placeholder));
                self.counts[row] += 1;
                last = end;
            }
            if last < text.len() {
                out.push(Piece::Raw(text[last..].to_string()));
            }
        }
        *pieces = out;
    }
}

/// Each occurrence of `word` in `s` whose neighbours, the characters before and after it inside
/// `s` or the pieces around it, pass `bound`.
fn bounded(
    s: &str,
    word: &str,
    before: Option<char>,
    after: Option<char>,
    bound: impl Fn(Option<char>, Option<char>) -> bool,
) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = s[from..].find(word) {
        let start = from + at;
        let end = start + word.len();
        let prev = s[..start].chars().next_back().or(before);
        let next = s[end..].chars().next().or(after);
        if bound(prev, next) {
            found.push((start, end));
            from = end;
        } else {
            from = start + s[start..].chars().next().map_or(1, char::len_utf8);
        }
    }
    found
}

/// Another user's home: a path that opens `/home/<x>`, `/Users/<x>` or `C:\Users\<x>`, `<x>` one
/// segment followed by a separator, which is kept after the placeholder, where the character
/// before it continues no path segment, as for a home or a root, so `PATH=/home/bob/` and
/// `file:///home/bob/` are matched and `/mnt/home/bob/` is not, per
/// `design@transcript@home-paths-from-tilde`.
fn other_homes(s: &str, before: Option<char>, _after: Option<char>) -> Vec<(usize, usize)> {
    static OTHER: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"(?:/home/|/Users/|C:\\Users\\)[^/\\\s]+[/\\]")
            .expect("the pattern parses")
    });
    OTHER
        .find_iter(s)
        .filter(|m| {
            let prev = s[..m.start()].chars().next_back().or(before);
            prev.is_none_or(|c| !continues_segment(c))
        })
        .map(|m| (m.start(), m.end() - 1))
        .collect()
}

/// A character after which a path can open: whitespace, a quote, a backtick or an opening bracket.
fn opens_a_path(c: char) -> bool {
    c.is_whitespace() || matches!(c, '"' | '\'' | '`' | '(' | '[' | '{' | '<')
}

/// A character that ends a path: whitespace, a quote, a backtick or a bracket.
fn ends_a_path(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '"' | '\'' | '`' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>'
        )
}

/// Every path of the opt-in: one that opens at `/`, `~/` or a drive `<letter>:\`, at the start of
/// a token or after a quote, a backtick or an opening bracket, runs to whitespace, a quote, a
/// backtick or a bracket, and holds at least two path components, `~` counting as one and a drive
/// as none, so a slash command such as `/clear` and a lone `/` are no paths, per
/// `design@transcript@paths-outside-the-project`.
fn outside_paths(s: &str, before: Option<char>, _after: Option<char>) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut prev = before;
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let c = rest.chars().next().expect("inside the text");
        let opens = prev.is_none_or(opens_a_path)
            && (rest.starts_with('/') || rest.starts_with("~/") || drive(rest));
        if opens {
            let len = rest.find(ends_a_path).unwrap_or(rest.len());
            let path = &rest[..len];
            let body = if drive(path) { &path[2..] } else { path };
            let components = body.split(['/', '\\']).filter(|c| !c.is_empty()).count();
            if components >= 2 {
                found.push((i, i + len));
                prev = path.chars().next_back();
                i += len;
                continue;
            }
        }
        prev = Some(c);
        i += c.len_utf8();
    }
    found
}

/// Whether `s` opens with a drive, `<letter>:\`.
fn drive(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\'
}

/// Every e-mail address, `<local>@<domain>.<tld>`, its letters and digits those of any script, but
/// one whose token, its run of characters with no whitespace, holds a second `@`, as the checker's
/// references `path@<anchor>@<file>` do, per `design@transcript@email-addresses-replaced`.
fn addresses(s: &str, _before: Option<char>, _after: Option<char>) -> Vec<(usize, usize)> {
    // Unicode letters and digits, so an internationalised address, `renée@example.fr` or
    // `user@münchen.de`, is replaced whole.
    static ADDRESS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"[\p{L}\p{N}._%+-]+@[\p{L}\p{N}-]+(?:\.[\p{L}\p{N}-]+)*\.\p{L}{2,}")
            .expect("the pattern parses")
    });
    ADDRESS
        .find_iter(s)
        .filter(|m| {
            let start = s[..m.start()]
                .rfind(char::is_whitespace)
                .map_or(0, |i| i + 1);
            let end = s[m.end()..]
                .find(char::is_whitespace)
                .map_or(s.len(), |i| m.end() + i);
            s[start..end].matches('@').count() < 2
        })
        .map(|m| (m.start(), m.end()))
        .collect()
}

#[cfg(test)]
#[path = "redact/tests.rs"]
mod tests;
