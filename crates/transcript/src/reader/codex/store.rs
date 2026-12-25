//! Finds and reads the session files of Codex. The maintenance tool uses it too, so that both see
//! the same files.
use crate::environment::{set, Environment};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub(crate) fn home(environment: &Environment) -> Option<PathBuf> {
    set(&environment.codex_home)
        .map(PathBuf::from)
        .or_else(|| environment.home_dir.as_ref().map(|p| p.join(".codex")))
}

/// The session files, sorted. `None` if there is no store, which is no failure. Links are not
/// followed. The errors name no path.
pub(crate) fn files(home: &Path) -> Result<Option<Vec<PathBuf>>, String> {
    let mut paths = Vec::new();
    let mut present = false;
    for store in ["sessions", "archived_sessions"] {
        let root = home.join(store);
        match std::fs::symlink_metadata(&root) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Ok(meta) if meta.is_dir() => present = true,
            _ => return Err(format!("cannot open Codex {store}")),
        }
        let mut pending = vec![root];
        while let Some(dir) = pending.pop() {
            let failure = |_: std::io::Error| format!("cannot enumerate Codex {store}");
            for entry in std::fs::read_dir(dir).map_err(failure)? {
                let entry = entry.map_err(failure)?;
                let kind = entry.file_type().map_err(failure)?;
                if kind.is_dir() {
                    pending.push(entry.path());
                } else if kind.is_file()
                    && entry
                        .file_name()
                        .to_str()
                        .is_some_and(|s| s.starts_with("rollout-") && s.ends_with(".jsonl"))
                {
                    paths.push(entry.path());
                }
            }
        }
    }
    paths.sort();
    Ok(present.then_some(paths))
}

/// Whether the file ends with a line break. Without one, Codex may still be writing the last line.
pub(crate) fn ends_with_a_line_break(path: &Path) -> bool {
    let last = || {
        let mut file = std::fs::File::open(path)?;
        file.seek(SeekFrom::End(-1))?;
        let mut byte = [0];
        file.read_exact(&mut byte)?;
        std::io::Result::Ok(byte[0])
    };
    last().is_ok_and(|byte| byte == b'\n')
}

/// The records of a file. A line that is no JSON object gives `None`, so that the others keep their
/// numbers. An error must quote nothing, since the file holds a conversation.
pub(crate) fn records(
    path: &Path,
) -> Result<impl Iterator<Item = Result<Option<Value>, String>>, String> {
    let file = std::fs::File::open(path).map_err(|_| "cannot open Codex history")?;
    Ok(BufReader::new(file).split(b'\n').map(|line| {
        let bytes = line.map_err(|_| "cannot read Codex history".to_string())?;
        Ok(serde_json::from_slice::<Value>(&bytes)
            .ok()
            .filter(Value::is_object))
    }))
}
