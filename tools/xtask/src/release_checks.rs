//! `cargo x release-checks`: the comparisons of a release that need no judgement. It prints what
//! differs and publishes nothing. `path@agent-config@release.md` says what is left to read.
//!
//! Each comparison returns its findings. An error means that a question got no answer, and the
//! command then exits 2, so that nobody takes the silence for a pass.

use crate::{output, MANIFEST_NAME};
use knowledge_architect_gates::process::{complain, say};
use knowledge_architect_git::git;
use regex::bytes::Regex;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

/// What `cargo metadata --no-deps` answers.
#[derive(Deserialize)]
struct Workspace {
    packages: Vec<Package>,
    workspace_root: PathBuf,
    target_directory: PathBuf,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    manifest_path: PathBuf,
    repository: Option<String>,
    /// The registries allowed. An empty list is `publish = false`, and none means any.
    publish: Option<Vec<String>>,
}

pub fn run() -> ExitCode {
    match compare() {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(1),
        Err(why) => {
            complain(&format!("xtask: {why}"));
            ExitCode::from(2)
        }
    }
}

/// Prints each finding as soon as it is known, so that a failure of crates.io at the end hides none.
/// Returns whether there was one.
fn compare() -> Result<bool, String> {
    let metadata = ["metadata", "--no-deps", "--format-version", "1", "--locked"];
    let mut workspace: Workspace = parse("cargo metadata", &output("cargo", &metadata)?)?;
    workspace
        .packages
        .retain(|package| package.publish.as_ref().is_none_or(|to| !to.is_empty()));

    let mut differs = false;
    let mut report = |findings: Vec<String>| {
        for finding in findings {
            differs = true;
            say(&format!("{finding}\n"));
        }
    };
    report(shipped_citations(&workspace)?);
    for package in &workspace.packages {
        report(package_files(package)?);
    }
    for package in &workspace.packages {
        report(on_crates_io(package, ask_crates_io)?);
    }
    if !differs {
        let count = workspace.packages.len();
        say(&format!("{count} crates checked, nothing differs\n"));
    }
    Ok(differs)
}

fn parse<T: serde::de::DeserializeOwned>(from: &str, json: &str) -> Result<T, String> {
    serde_json::from_str(json).map_err(|error| format!("unexpected answer of {from}: {error}"))
}

/// The citations of our record in what `klarch` can print or write.
///
/// This reads the built program, which holds the handbook, the files of `init`, the help and the
/// messages. In the sources, comments and tests cite the record rightly, and a search cannot tell
/// them from a message.
fn shipped_citations(workspace: &Workspace) -> Result<Vec<String>, String> {
    let build = ["build", "-q", "--release", "--locked", "-p"];
    output("cargo", &[&build[..], &["knowledge-architect"]].concat())?;
    let name = format!("klarch{}", std::env::consts::EXE_SUFFIX);
    let program = read(&workspace.target_directory.join("release").join(name))?;
    let manifest = read(&workspace.workspace_root.join(MANIFEST_NAME))?;
    let found = citations(&program, &anchors(&manifest)?);
    Ok(found
        .into_iter()
        .map(|citation| format!("klarch ships a citation of our record: {citation}"))
        .collect())
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

/// The names a citation of ours can have before its second at sign.
fn anchors(manifest: &[u8]) -> Result<Vec<String>, String> {
    #[derive(Deserialize)]
    struct Manifest {
        project: Project,
        locations: toml::Table,
    }
    #[derive(Deserialize)]
    struct Project {
        name: String,
        components: Vec<Component>,
    }
    #[derive(Deserialize)]
    struct Component {
        path: String,
    }
    let manifest: Manifest =
        toml::from_slice(manifest).map_err(|error| format!("{MANIFEST_NAME}: {error}"))?;
    let components = manifest.project.components.into_iter();
    let mut anchors = vec![manifest.project.name];
    anchors.extend(components.filter_map(|c| c.path.rsplit('/').next().map(str::to_owned)));
    anchors.extend(manifest.locations.into_iter().map(|(name, _)| name));
    Ok(anchors)
}

/// The citations in `text` that name one of `anchors`, or a goal, principle, assumption or working
/// document. The handbook's examples name other components, or have a placeholder such as `<id>`.
fn citations(text: &[u8], anchors: &[String]) -> BTreeSet<String> {
    // The first branch takes the comments of the handbook's sources, which are in the program too
    // and dropped when it writes a page.
    let pattern = format!(
        "%%[^\n]*|((?:[a-z-]+@(?:{})@|(?:goal|principle|assumption|work)@[a-z0-9])[A-Za-z0-9@/._-]*)",
        anchors.join("|")
    );
    let pattern = Regex::new(&pattern).expect("anchors are plain words");
    pattern
        .captures_iter(text)
        .filter_map(|found| found.get(1))
        .map(|citation| String::from_utf8_lossy(citation.as_bytes()).into_owned())
        .collect()
}

/// What a package holds beside its sources, per
/// `design@knowledge-architect@package-include-whitelist`. The last three are Cargo's own.
const BESIDE_SOURCES: [&str; 9] = [
    "Cargo.toml",
    "README.md",
    "CRATES-IO.md",
    "CHANGELOG.md",
    "LICENSE-APACHE",
    "LICENSE-MIT",
    "Cargo.lock",
    "Cargo.toml.orig",
    ".cargo_vcs_info.json",
];

fn package_files(package: &Package) -> Result<Vec<String>, String> {
    let name = &package.name;
    let listed = output("cargo", &["package", "--list", "--locked", "-p", name])?;
    let directory = package
        .manifest_path
        .parent()
        .expect("a manifest's directory");
    let sources = git(directory)
        .args(["ls-files", "src"])
        .output()
        .map_err(|error| error.to_string())?;
    let sources = String::from_utf8_lossy(&sources);
    let expected = sources.lines().chain(BESIDE_SOURCES).collect();
    // On Windows Cargo prints backslashes.
    let listed = listed.replace('\\', "/");
    Ok(file_differences(name, &expected, &listed.lines().collect()))
}

fn file_differences(
    package: &str,
    expected: &BTreeSet<&str>,
    listed: &BTreeSet<&str>,
) -> Vec<String> {
    let missing = expected
        .difference(listed)
        .map(|file| format!("{package}: the package lacks {file}"));
    let extra = listed
        .difference(expected)
        .map(|file| format!("{package}: the package has {file}, which we do not expect"));
    missing.chain(extra).collect()
}

/// What crates.io answers for a crate. `versions` includes the yanked ones, whose numbers cannot be
/// used again either.
#[derive(Deserialize)]
struct Answer {
    #[serde(rename = "crate")]
    settings: Settings,
    versions: Vec<Version>,
}

#[derive(Deserialize)]
struct Settings {
    trustpub_only: bool,
}

#[derive(Deserialize)]
struct Version {
    num: String,
}

#[derive(Deserialize)]
struct Owners {
    users: Vec<User>,
}

#[derive(Deserialize)]
struct User {
    login: String,
}

/// `ask` takes a path below `/api/v1/crates/` and gives the answer, or `None` for a 404.
fn on_crates_io(
    package: &Package,
    ask: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Vec<String>, String> {
    let Package { name, version, .. } = package;
    let Some(answer) = ask(name)? else {
        return Ok(vec![format!(
            "{name}: crates.io has no such crate, so its placeholder is missing"
        )]);
    };
    let answer: Answer = parse("crates.io", &answer)?;
    let mut findings = Vec::new();
    if answer.versions.iter().any(|v| v.num == *version) {
        findings.push(format!("{name}: {version} is already on crates.io"));
    }
    if !answer.settings.trustpub_only {
        findings.push(format!(
            "{name}: crates.io accepts a token for a new version"
        ));
    }
    let owners = ask(&format!("{name}/owners"))?.ok_or(format!("{name}: no list of owners"))?;
    let owners: Owners = parse("crates.io", &owners)?;
    let logins: Vec<&str> = owners.users.iter().map(|u| u.login.as_str()).collect();
    // The account that holds the repository is the one that holds the crates.
    let expected = package.repository.as_deref().unwrap_or_default();
    let expected = expected.rsplit('/').nth(1).unwrap_or_default();
    if logins != [expected] {
        let logins = logins.join(", ");
        findings.push(format!(
            "{name}: owned by {logins}, and not by {expected} alone"
        ));
    }
    Ok(findings)
}

fn ask_crates_io(path: &str) -> Result<Option<String>, String> {
    // crates.io asks programs for at most one request each second.
    std::thread::sleep(Duration::from_secs(1));
    let url = format!("https://crates.io/api/v1/crates/{path}");
    let agent = "knowledge-architect release check";
    let options = ["-sS", "--max-time", "30", "-w", "\n%{http_code}"];
    let answer = output("curl", &[&options[..], &["-A", agent, &url]].concat())?;
    match answer.rsplit_once('\n') {
        Some((body, "200")) => Ok(Some(body.to_owned())),
        Some((_, "404")) => Ok(None),
        _ => Err(format!("{url} answered {answer}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_citation_of_ours_is_told_from_an_example() {
        let manifest = br#"
            [project]
            name = "root"
            components = [{ path = "crates/deep/cli" }]
            [locations.config]
        "#;
        let anchors = anchors(manifest).expect("a manifest");
        let find = |text: &[u8]| Vec::from_iter(citations(text, &anchors));

        let ours = [
            "design@cli@an-id",
            "goal@an-id",
            "issue@config@an-id",
            "path@root@docs/a.md",
        ];
        assert_eq!(find(ours.join("` \0`").as_bytes()), ours);

        let examples = "`design@<component>@<id>` `goal@<id>` `design@parser@input` \
            `register@goal` `register@<component>@design` git@github.com:cli/cli.git";
        assert!(find(examples.as_bytes()).is_empty());

        // A literal can stand right before a page that begins with a comment.
        let page = b"usage%% See `design@cli@dropped`.\nSee `goal@kept`.";
        assert_eq!(find(page), ["goal@kept"]);
    }

    #[test]
    fn a_missing_file_and_an_extra_one_are_reported() {
        let expected = BTreeSet::from(["README.md", "src/lib.rs"]);
        let listed = BTreeSet::from(["README.md", "docs/plan.md"]);
        assert_eq!(
            file_differences("a", &expected, &listed),
            [
                "a: the package lacks src/lib.rs",
                "a: the package has docs/plan.md, which we do not expect"
            ]
        );
        assert!(file_differences("a", &expected, &expected).is_empty());
    }

    /// The findings for version 1.2.0 of a crate of `ours`, with the fields of the real answers that
    /// are read.
    fn findings(crate_answer: Option<&str>, owners: &str) -> Vec<String> {
        let package = Package {
            name: "a".to_owned(),
            version: "1.2.0".to_owned(),
            manifest_path: PathBuf::new(),
            repository: Some("https://github.com/ours/project".to_owned()),
            publish: None,
        };
        let ask = |path: &str| {
            Ok(match path {
                "a" => crate_answer.map(str::to_owned),
                "a/owners" => Some(owners.to_owned()),
                _ => panic!("{path}"),
            })
        };
        on_crates_io(&package, ask).expect("answers in the right form")
    }

    const PLACEHOLDER: &str = r#"{"crate":{"trustpub_only":true},"versions":[{"num":"0.0.0"}]}"#;
    const OURS: &str = r#"{"users":[{"login":"ours"}]}"#;

    #[test]
    fn a_crate_ready_for_its_version_has_no_finding() {
        assert!(findings(Some(PLACEHOLDER), OURS).is_empty());
    }

    #[test]
    fn what_would_stop_the_upload_of_a_crate_is_reported() {
        let one = |found: Vec<String>, says: &str| {
            assert!(found.len() == 1 && found[0].contains(says), "{found:?}");
        };
        one(findings(None, OURS), "no such crate");
        let released = PLACEHOLDER.replace("0.0.0", "1.2.0");
        one(findings(Some(&released), OURS), "1.2.0 is already");
        let token = PLACEHOLDER.replace("true", "false");
        one(findings(Some(&token), OURS), "accepts a token");
        for users in [
            "",
            r#"{"login":"other"}"#,
            r#"{"login":"ours"},{"login":"other"}"#,
        ] {
            let owners = format!(r#"{{"users":[{users}]}}"#);
            one(findings(Some(PLACEHOLDER), &owners), "not by ours alone");
        }
    }
}
