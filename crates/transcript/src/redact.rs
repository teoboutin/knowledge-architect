//! What `transcript show --redact` replaces, and the user-level file `redact.toml`. See
//! `design@transcript@show-redacts-private-data` for what it promises and
//! `design@transcript@what-makes-a-replacement-miss` before changing a pattern or the order.
//!
//! `crate::command` applies it to each string `show` prints. [`Redaction::from_env`] reads the
//! machine. Everything else works on the values it is given, so that a test can supply them.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// What is replaced, named as the closing line counts it.
///
/// Keep the order in which [`Redaction::text`] looks for them. [`Redaction::new`] takes the first
/// row that would rewrite a term, and `text` looks for the term just before that row. So a new row
/// ahead of `terms` needs a call of `terms_ahead_of` in `text`, or such a term is never found.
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

/// What the user-level file holds.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Config {
    pub(crate) terms: Vec<String>,
    pub(crate) paths_outside_project: bool,
}

/// Parse the text of `redact.toml`. Both keys are optional.
///
/// Anything else is an error, an unknown key included, since the run would otherwise print what
/// the user meant to hide. No message quotes the file, which holds private terms. A misplaced term
/// can even be the key. See `design@transcript@user-level-redaction-file`.
pub(crate) fn parse_config(text: &str) -> Result<Config, String> {
    let table: toml::Table = text.parse().map_err(|_| "redact.toml is no valid TOML")?;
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
                        .ok_or("redact.toml: `terms` is a list of strings")?
                        .trim();
                    // It would match everywhere.
                    if term.is_empty() {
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
            _ => {
                return Err(
                    "redact.toml holds a key this version does not know, so something you meant \
                     to hide could be printed. The keys are `terms` and `paths-outside-project`, \
                     outside any [table]"
                        .to_string(),
                )
            }
        }
    }
    Ok(config)
}

/// A value of the environment, an empty one read as unset.
fn set(value: Option<OsString>) -> Option<OsString> {
    value.filter(|v| !v.is_empty())
}

/// What [`Redaction::from_env`] reads, as the environment holds it. The functions below choose from
/// it, so that a test can try each system.
struct Machine {
    windows: bool,
    home: Option<OsString>,
    userprofile: Option<OsString>,
    user: Option<OsString>,
    username: Option<OsString>,
    xdg_config_home: Option<OsString>,
    appdata: Option<OsString>,
}

/// The home directory. On Windows `USERPROFILE` stands in where `HOME` is unset or empty.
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

/// Where `redact.toml` is. A relative `XDG_CONFIG_HOME` is ignored, as
/// `grounding@transcript@configuration-root` asks. Read from the working directory, it would let a
/// project supply the file.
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

/// The local user name, or the last part of the home directory where no variable gives one.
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

/// A path as the transcript writes it, without a separator at the end and without the `\\?\` that a
/// resolved path has on Windows.
fn spelled(path: &Path) -> String {
    let text = path.display().to_string();
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    text.trim_end_matches(['/', '\\']).to_string()
}

/// A path as written and with its links resolved, each once. One without a component, such as `/`,
/// would match every separator and is left out.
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

/// The names by which a transcript can know a checkout. Git can report it under the resolved
/// temporary directory while the harness used the other name. Derive names from known directories
/// alone. Recorded text must not decide which path we follow.
fn checkout_spellings(roots: &[PathBuf]) -> Vec<String> {
    let prefixes = std::env::var_os("TMPDIR").map(PathBuf::from).into_iter();
    // Windows chooses its temporary directory itself. The spelling can differ from Git's and from
    // the resolved one.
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

/// The name that Claude Code gives to the directory of a project. Each character but an ASCII
/// letter or digit becomes `-`.
fn encoded(path: &str) -> String {
    path.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// A piece of the text, still to be searched or already a replacement. A replacement is not
/// searched again.
enum Piece {
    Raw(String),
    Placed(String),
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

/// A character that can belong to a name. After a match it makes the name another one, as in
/// `/home/alicex`. Before it, the match is only the end of something longer, as in
/// `/mnt/backup/home/alice` or `--root`.
fn continues_segment(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')
}

/// Whether an encoded path has more than one component, as `-home-alice` has.
fn is_deep(encoded: &str) -> bool {
    encoded
        .trim_start_matches('-')
        .trim_end_matches('-')
        .contains('-')
}

/// Whether a path can begin at `start`. The character before it continues no path segment, or it
/// belongs to something a path can follow directly: an escape such as `\n`, a colour code, an
/// option such as `-I`, or the host in the address of a file.
fn begins(s: &str, start: usize, before: Option<char>) -> bool {
    static GLUED: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r#"(?:\\[nrt]|\x1b\[[0-9;]*m|(?:^|[\s"'`=(,])-[A-Za-z]|file://[\w.-]+)$"#)
            .expect("the pattern parses")
    });
    let prev = s[..start].chars().next_back().or(before);
    if prev.is_none_or(|c| !continues_segment(c)) {
        return true;
    }
    // None of these is long, and a text can be.
    let mut from = start.saturating_sub(64);
    while !s.is_char_boundary(from) {
        from += 1;
    }
    GLUED.is_match(&s[from..start])
}

/// The character that follows a match, given the text behind it. The full stop of a sentence is
/// passed over, since `in /srv/alice.` names the same directory. The one in `/srv/alice.bak` is not.
fn following(rest: &str, after: Option<char>) -> Option<char> {
    let behind = rest.trim_start_matches('.').chars().next().or(after);
    if behind.is_some_and(continues_segment) {
        rest.chars().next().or(after)
    } else {
        behind
    }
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
    /// Each term with the row it is looked for ahead of, [`TERMS`] for most.
    terms: Vec<(usize, regex::Regex)>,
    paths_outside_project: bool,
    counts: [usize; 8],
}

impl Redaction {
    /// Build it from values alone, where `roots` and `homes` hold every spelling. It reads nothing
    /// of the machine.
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
        let mut redaction = Redaction {
            roots: plain_roots,
            encoded_roots,
            homes,
            encoded_homes,
            user: user.filter(|u| !u.is_empty()),
            hosts,
            terms: Vec::new(),
            paths_outside_project: false,
            counts: [0; 8],
        };
        let mut terms = Vec::new();
        for term in &config.terms {
            // The home is written `~` in the output, so a user may well write it so here.
            let under_home = term.strip_prefix("~/").map(|rest| {
                let homes = redaction.homes.iter();
                homes
                    .map(|h| match h.contains('\\') {
                        true => format!("{h}\\{}", rest.replace('/', "\\")),
                        false => format!("{h}/{rest}"),
                    })
                    .collect::<Vec<_>>()
            });
            let mut spellings: Vec<String> = under_home.into_iter().flatten().collect();
            spellings.push(term.clone());
            // Claude Code names a directory after such a path.
            let paths = spellings.iter().filter(|s| s.starts_with('/') || drive(s));
            let encoded: Vec<String> = paths.map(|p| encoded(p)).filter(|e| is_deep(e)).collect();
            spellings.extend(encoded);
            for spelling in &spellings {
                // A row that would rewrite a part of the term has to wait for it. Otherwise
                // `/home/alice/acme` could never match, since the home is replaced first.
                redaction.counts = [0; 8];
                redaction.text(spelling);
                let first = redaction.counts.iter().position(|n| *n > 0);
                let pattern = regex::RegexBuilder::new(&regex::escape(spelling))
                    .case_insensitive(true)
                    .build()
                    .expect("an escaped literal parses");
                terms.push((first.map_or(TERMS, |row| row.min(TERMS)), pattern));
            }
        }
        redaction.counts = [0; 8];
        redaction.terms = terms;
        // Not before the loop. A term that is a path would then wait for `OUTSIDE`, which `text`
        // calls no `terms_ahead_of` for.
        redaction.paths_outside_project = config.paths_outside_project;
        redaction
    }

    /// Read the home directory, the user name, the hostname and `redact.toml`. `Err` where the home
    /// or the file cannot be known, since the run would print what the user meant to hide. A
    /// missing file is no error.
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
            // Nothing can be redacted yet, so name neither the path nor the reason.
            Err(_) => return Err("--redact: cannot read redact.toml".into()),
        };
        let user = user_name(&machine, &home);
        // The standard library cannot read the hostname, and our crates hold no `unsafe` code to
        // ask the system.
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

    /// The last two lines of `show --redact`, as JSON and as text. They say what was replaced and
    /// what was not looked for.
    pub(crate) fn closing(&self) -> (Value, [String; 2]) {
        let mut map = serde_json::Map::new();
        for (row, count) in ROWS.iter().zip(self.counts) {
            map.insert((*row).to_string(), json!(count));
        }
        let counts = ROWS
            .iter()
            .zip(self.counts)
            .map(|(row, count)| format!("{row} {count}"))
            .collect::<Vec<_>>()
            .join(", ");
        let listed = if self.terms.is_empty() {
            " (redact.toml lists none)"
        } else {
            ""
        };
        let note = format!(
            "not looked for: names of people and projects unless listed as terms{listed}, the user \
             name outside a path, tokens, keys, IP addresses and unusual spellings. Read the \
             result before you publish it"
        );
        (
            json!({ "redacted": Value::Object(map), "note": note }),
            [format!("# redacted: {counts}"), format!("# {note}")],
        )
    }

    /// Redact every string of a value. Its keys stay. Serialise only afterwards, since the escapes
    /// would hide a path.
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

    /// The text with everything replaced.
    pub(crate) fn text(&mut self, text: &str) -> String {
        let mut pieces = self.escaped(text);
        self.terms_ahead_of(&mut pieces, PROJECT);
        for root in &self.roots.clone() {
            self.prefix(&mut pieces, root, PROJECT, "<project>", false);
        }
        // Before the encoded roots, so that a path into the transcript directory, which holds one,
        // is replaced whole. The paths of the project are gone by now.
        if self.paths_outside_project {
            self.apply(&mut pieces, OUTSIDE, "<outside the project>", outside_paths);
        }
        for root in &self.encoded_roots.clone() {
            self.prefix(&mut pieces, root, PROJECT, "<project>", true);
        }
        self.terms_ahead_of(&mut pieces, HOME);
        for home in &self.homes.clone() {
            self.prefix(&mut pieces, home, HOME, "~", false);
        }
        for home in &self.encoded_homes.clone() {
            self.prefix(&mut pieces, home, HOME, "~", true);
        }
        self.terms_ahead_of(&mut pieces, OTHER_HOMES);
        self.apply(&mut pieces, OTHER_HOMES, "<home>", other_homes);
        self.terms_ahead_of(&mut pieces, USER);
        // As a path segment alone. In prose it can be a common word.
        if let Some(user) = self.user.clone() {
            self.apply(&mut pieces, USER, "<user>", |s, before, after| {
                bounded(s, &user, before, after, |prev, next| {
                    matches!(prev, Some('/' | '\\'))
                        && next.is_none_or(|c| matches!(c, '/' | '\\') || !continues_segment(c))
                })
            });
        }
        self.terms_ahead_of(&mut pieces, EMAIL);
        self.apply(&mut pieces, EMAIL, "<email>", addresses);
        self.terms_ahead_of(&mut pieces, TERMS);
        // Last, since a hostname is a short word that an address or a term can contain.
        for host in self.hosts.clone() {
            self.apply(&mut pieces, HOST, "<host>", |s, before, after| {
                let word = |c: Option<char>| c.is_none_or(|c| !c.is_ascii_alphanumeric());
                bounded(s, &host, before, after, |prev, next| {
                    word(prev) && word(next)
                })
            });
        }
        pieces
            .into_iter()
            .map(|p| match p {
                Piece::Raw(s) | Piece::Placed(s) => s,
            })
            .collect()
    }

    /// The text, cut around each quoted string that holds something to replace once its escapes are
    /// read. A tool's input is printed as JSON, where a new line is a backslash and an `n`. Read as
    /// text, that `n` would seem to begin the name before the `/home` that follows it.
    fn escaped(&mut self, text: &str) -> Vec<Piece> {
        static QUOTED: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
            regex::Regex::new(r#""(?:[^"\\\x00-\x1f]|\\.)*""#).expect("the pattern parses")
        });
        let mut pieces = Vec::new();
        let mut last = 0;
        for quoted in QUOTED.find_iter(text) {
            if !quoted.as_str().contains('\\') {
                continue;
            }
            let Ok(meant) = serde_json::from_str::<String>(quoted.as_str()) else {
                continue;
            };
            let replaced = self.text(&meant);
            if replaced != meant {
                pieces.push(Piece::Raw(text[last..quoted.start()].to_string()));
                pieces.push(Piece::Placed(Value::String(replaced).to_string()));
                last = quoted.end();
            }
        }
        pieces.push(Piece::Raw(text[last..].to_string()));
        pieces
    }

    /// Replace the terms that have to be looked for ahead of `row`.
    fn terms_ahead_of(&mut self, pieces: &mut Vec<Piece>, row: usize) {
        let terms: Vec<regex::Regex> = self
            .terms
            .iter()
            .filter(|(ahead_of, _)| *ahead_of == row)
            .map(|(_, term)| term.clone())
            .collect();
        if terms.is_empty() {
            return;
        }
        // Together, so that `acme` leaves nothing of `acme corp` behind. Matches that overlap
        // become one.
        self.apply(pieces, TERMS, "<redacted>", |s, _, _| {
            let mut all: Vec<(usize, usize)> = terms
                .iter()
                .flat_map(|t| t.find_iter(s))
                .map(|m| (m.start(), m.end()))
                .collect();
            all.sort_unstable();
            let mut merged: Vec<(usize, usize)> = Vec::new();
            for (start, end) in all {
                match merged.last_mut() {
                    Some(last) if start < last.1 => last.1 = last.1.max(end),
                    _ => merged.push((start, end)),
                }
            }
            merged
        });
    }

    /// Replace a home directory or a project root where a path can begin, if its last part ends
    /// there. An encoded form can go on with a `-`, so `-home-alice-dev-other` becomes
    /// `~-dev-other`.
    fn prefix(
        &mut self,
        pieces: &mut Vec<Piece>,
        prefix: &str,
        row: usize,
        placeholder: &str,
        encoded_form: bool,
    ) {
        self.apply(pieces, row, placeholder, |s, before, after| {
            let mut found = Vec::new();
            let mut from = 0;
            while let Some(at) = s[from..].find(prefix) {
                let start = from + at;
                let end = start + prefix.len();
                let next = following(&s[end..], after);
                // An encoded path can hold another behind a `-`, as the name of a directory in a
                // scratchpad does. A lone `-root` would then be found in the option `--root`.
                let opens = match encoded_form {
                    true if is_deep(prefix) => {
                        s[..start].ends_with('-') || begins(s, start, before)
                    }
                    true => {
                        let prev = s[..start].chars().next_back().or(before);
                        prev.is_none_or(|c| !continues_segment(c))
                    }
                    false => begins(s, start, before),
                };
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

    /// Replace the ranges that `find` returns and count them under `row`. It gets each raw piece
    /// with the characters before and after it. Its ranges have to be in order and must not
    /// overlap.
    fn apply(
        &mut self,
        pieces: &mut Vec<Piece>,
        row: usize,
        placeholder: &str,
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
                out.push(Piece::Placed(placeholder.to_string()));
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

/// Each place of `word` in `s` where `bound` accepts the characters before and after it. The pieces
/// around `s` give them at its ends.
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
        let next = following(&s[end..], after);
        if bound(prev, next) {
            found.push((start, end));
            from = end;
        } else {
            from = start + s[start..].chars().next().map_or(1, char::len_utf8);
        }
    }
    found
}

/// Another user's home, such as `/home/bob`, where a path can begin. The name ends where a list
/// goes on, so both are found in `/home/bob:/home/carol/bin`. A full stop at its end belongs to the
/// sentence.
fn other_homes(s: &str, before: Option<char>, _after: Option<char>) -> Vec<(usize, usize)> {
    static OTHER: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r#"((?:/home/|/Users/|C:\\Users\\)[^/\\\s"'`:,;=|]+)[/\\]|(?:/home/|/Users/|C:\\Users\\)(?:[\w.-]*\w)"#,
        )
        .expect("the pattern parses")
    });
    OTHER
        .captures_iter(s)
        .filter_map(|c| c.get(1).or(c.get(0)))
        .filter(|m| begins(s, m.start(), before))
        .map(|m| (m.start(), m.end()))
        .collect()
}

/// A character after which a path can open, as in `PATH=/opt/a:/opt/b`. A `>` is none, since it
/// ends our placeholders.
fn opens_a_path(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '"' | '\'' | '`' | '(' | '[' | '{' | '<' | '=' | ':' | ',' | ';' | '|'
        )
}

fn ends_a_path(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '"' | '\'' | '`' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>'
        )
}

/// Every path for the opt-in. It opens with `/`, `~/` or a drive and has two components or more, so
/// that `/clear` stays. `~` counts as one and a drive as none.
fn outside_paths(s: &str, before: Option<char>, _after: Option<char>) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut prev = before;
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let c = rest.chars().next().expect("inside the text");
        // The address of a web page is no path. That of a file is, from its third slash.
        if prev == Some(':') && rest.starts_with("//") {
            i += 2;
            prev = Some(if rest.starts_with("///") { ':' } else { '/' });
            continue;
        }
        let glued = |c| continues_segment(c) && begins(s, i, before);
        let opens = (rest.starts_with('/') || rest.starts_with("~/") || drive(rest))
            && prev.is_none_or(|c| opens_a_path(c) || glued(c));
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

/// Every e-mail address. The end of a citation, such as `path@<anchor>@<file>`, looks like one and
/// stays.
fn addresses(s: &str, _before: Option<char>, _after: Option<char>) -> Vec<(usize, usize)> {
    // Letters and digits of every script, so that `renée@example.fr` and `user@münchen.de` are
    // replaced whole.
    static ADDRESS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"[\p{L}\p{N}._%+-]+@[\p{L}\p{N}-]+(?:\.[\p{L}\p{N}-]+)*\.\p{L}{2,}")
            .expect("the pattern parses")
    });
    ADDRESS
        .find_iter(s)
        .filter(|m| {
            let kind = s[..m.start()].strip_suffix('@');
            !kind.is_some_and(|k| k.ends_with(|c: char| c.is_ascii_alphanumeric()))
        })
        .map(|m| (m.start(), m.end()))
        .collect()
}

#[cfg(test)]
#[path = "redact/tests.rs"]
mod tests;
