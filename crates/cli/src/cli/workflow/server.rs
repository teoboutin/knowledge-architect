//! A server shares the launcher's location and version checks. It retains
//! no configured project model or credential across requests.
mod schema;
use super::{Request, Response};
use crate::cli::{self, Library, Manifest};
use crate::extension::Extension;
use knowledge_architect_git as git;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn digest(path: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    use std::io::Read;
    let mut buffer = vec![0; 65536];
    loop {
        let n = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    use std::fmt::Write;
    let mut hex = String::with_capacity(64);
    for b in hash.finalize() {
        write!(hex, "{b:02x}").expect("writing to a String");
    }
    Ok(hex)
}

pub(super) fn build() -> Result<String, String> {
    digest(&std::env::current_exe().map_err(|e| e.to_string())?)
}

#[derive(PartialEq)]
struct Binding {
    root: PathBuf,
    checkout_handle: same_file::Handle,
    repository_handle: same_file::Handle,
    repository: PathBuf,
    branch: Option<String>,
    detached: Option<String>,
    source: String,
    executable: PathBuf,
    build: String,
}

impl Binding {
    fn read(manifest: &Manifest, source: String) -> Result<Self, String> {
        let root = manifest.root().canonicalize().map_err(|e| e.to_string())?;
        let repository = git::common_dir(&root)
            .and_then(|d| d.canonicalize())
            .map_err(|e| e.to_string())?;
        let branch = git::current_branch(&root).map_err(|e| e.to_string())?;
        let detached = if branch.is_none() {
            git::rev_parse(&root, "HEAD")
        } else {
            None
        };
        let checkout_handle = same_file::Handle::from_path(&root).map_err(|e| e.to_string())?;
        let repository_handle =
            same_file::Handle::from_path(&repository).map_err(|e| e.to_string())?;
        let executable = std::env::current_exe().map_err(|e| e.to_string())?;
        let build = digest(&executable)?;
        Ok(Self {
            root,
            repository,
            branch,
            detached,
            checkout_handle,
            repository_handle,
            source,
            executable,
            build,
        })
    }
}

/// Serve one MCP client over standard input and output. A project binary
/// passes the same build inventory and extensions as for ordinary commands.
///
/// # Errors
///
/// Project discovery, build validation or protocol I/O failed. Write
/// diagnostics only to stderr.
pub fn mcp(
    libraries: &[Library],
    packages: &[&str],
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ExitCode, String> {
    embedded(libraries, packages, checker, extensions, None)
}

pub(in crate::cli) fn embedded(
    libraries: &[Library],
    packages: &[&str],
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
    prefix: Option<&[&str]>,
) -> Result<ExitCode, String> {
    #[cfg(target_os = "linux")]
    let mut last = None;
    let mut journal = None;
    let locate = || {
        let located = cli::locate()?;
        // Use the very bytes compared with the startup declaration. A
        // replacement between discovery and the read cannot mix two pins.
        let source = std::fs::read_to_string(located.root().join(crate::MANIFEST_NAME))
            .map_err(|e| e.to_string())?;
        let manifest = located.reparse(&source)?;
        cli::refuse_a_foreign_build(manifest.root(), libraries, packages)?;
        cli::refuse_another_version(&manifest, checker)?;
        let binding = Binding::read(&manifest, source)?;
        Ok::<_, String>((manifest, binding))
    };
    let (_, start) = locate()?;
    let pending = std::cell::RefCell::new(None::<cli::capture::Invocation>);
    cli::stdio::serve(
        std::io::stdin().lock(),
        std::io::stdout().lock(),
        schema::tools(cfg!(target_os = "linux") && prefix.is_some()),
        |name, args| {
            if args
                .as_object()
                .is_none_or(|fields| fields.values().any(serde_json::Value::is_null))
            {
                return Err("omit optional fields instead of sending null".into());
            }
            let response = match locate() {
                Ok((manifest,current)) if current==start && name.starts_with("journal_")=>{
                    Response{work:None,outcome:paged("journal",name,args,&mut journal,|args|{
                        let request: cli::JournalCommand = serde_json::from_value(args).map_err(|e| e.to_string())?;
                        request.execute(manifest.root(),true)
                    })}
                }
                #[cfg(target_os="linux")]
                Ok((manifest,current)) if current==start && name.starts_with("operation_") && prefix.is_some()=>{
                    let original=args.clone();
                    Response{work:None,outcome:paged("operation",name,args,&mut last,|args|{
                        let request: cli::Operation = serde_json::from_value(args).map_err(|e| e.to_string())?;
                        if request.observe(){
                            pending.replace(cli::capture::Invocation::mcp(manifest.root(),name,&original));
                        }
                        request.execute(&manifest,prefix.unwrap_or_default(),true,pending.borrow_mut().as_mut(),checker)
                    })}
                }
                Ok((mut manifest, current)) if current == start => {
                    let request: Request = serde_json::from_value(json!({(name):args}))
                         .map_err(|_| "invalid tool arguments".to_string())?;
                    request.validate()?;
                    crate::extension::configure(&mut manifest, extensions);
                    request.execute(&manifest, checker,extensions)
                }
                _ => Response {
                    work: None,
                    outcome: Err("Project or executable changed. Check the checkout and pin, then restart klarch mcp.".into()),
                },
            };
            let result = response.envelope(&start.build);
            Ok(
                json!({"content":[{"type":"text","text":result.to_string()}],"structuredContent":result,"isError":response.outcome.is_err()||response.failed_check()}),
            )
        },
        |reply, failure| {
            if let Some(record) = pending.take() {
                record.finish(
                    reply
                        .get("result")
                        .map(ToString::to_string)
                        .unwrap_or_default(),
                    reply
                        .get("error")
                        .map(ToString::to_string)
                        .unwrap_or_default(),
                    failure.map(ToString::to_string),
                );
            }
        },
    )?;
    Ok(ExitCode::SUCCESS)
}

fn paged(
    group: &str,
    name: &str,
    mut args: serde_json::Value,
    last: &mut Option<knowledge_architect_methodology::Document>,
    execute: impl FnOnce(serde_json::Value) -> Result<String, String>,
) -> Result<super::Page, String> {
    use knowledge_architect_methodology::Document;
    let fields = args.as_object_mut().ok_or("expected an object")?;
    let action = name
        .strip_prefix(group)
        .and_then(|n| n.strip_prefix('_'))
        .ok_or("unknown action")?;
    if action == "page" {
        if fields.len() != 1 {
            return Err("supply only cursor".into());
        }
        let cursor = fields
            .get("cursor")
            .and_then(|v| v.as_str())
            .ok_or("missing cursor")?;
        let document = last
            .as_ref()
            .ok_or_else(|| format!("no previous {group} result on this connection"))?;
        return cli::ground::render(document.clone(), Some(cursor));
    }
    if fields.insert("action".into(), json!(action)).is_some() {
        return Err("select the action through the tool name".into());
    }
    let text = execute(args)?;
    let document = Document {
        revision: name.into(),
        summary: format!("Use {group}_page with next for further pages."),
        units: vec![text],
    };
    let page = cli::ground::render(document.clone(), None)?;
    *last = Some(document);
    Ok(page)
}
