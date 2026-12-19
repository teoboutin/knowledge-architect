//! Keep the runner outside the worker scope. A helper delayed between spawn
//! and entering the scope must still obtain its one-use permit inside it.
use super::*;
use std::io::ErrorKind;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

fn manager(args: &[&str]) -> Result<String, String> {
    let out = Command::new("systemctl")
        .arg("--user")
        .args(args)
        .output()
        .map_err(message)?;
    if !out.status.success() {
        return Err(format!(
            "systemd user manager unavailable: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn epoch() -> Result<u64, String> {
    manager(&["show", "--property=UserspaceTimestampMonotonic", "--value"])?
        .parse()
        .map_err(|_| "cannot identify systemd user manager".into())
}

fn boot() -> Result<String, String> {
    fs::read_to_string("/proc/sys/kernel/random/boot_id").map_err(message)
}

fn started(pid: u32) -> Result<Option<u64>, String> {
    let stat = match fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(stat) => stat,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(message(e)),
    };
    // comm can contain spaces and parentheses. starttime is field 22.
    stat.rsplit_once(')')
        .and_then(|(_, tail)| tail.split_whitespace().nth(19)?.parse().ok())
        .map(Some)
        .ok_or_else(|| "cannot identify runner".into())
}

#[derive(Serialize, Deserialize)]
pub(super) struct Identity {
    boot: String,
    manager: u64,
    pid: u32,
    start: u64,
}
impl Identity {
    pub(super) fn current() -> Result<Self, String> {
        let pid = std::process::id();
        Ok(Self {
            boot: boot()?,
            manager: epoch()?,
            pid,
            start: started(pid)?.ok_or("runner disappeared")?,
        })
    }
    pub(super) fn runner_gone(&self) -> Result<bool, String> {
        Ok(self.boot != boot()? || started(self.pid)? != Some(self.start))
    }
    pub(super) fn inactive(&self, unit: &str) -> Result<bool, String> {
        if self.boot != boot()? {
            return Ok(true);
        }
        let state = manager(&[
            "show",
            "--property=ActiveState",
            "--property=ControlGroup",
            unit,
        ])?;
        if self.manager != epoch()? {
            return Err("user manager changed, verify scope termination manually".into());
        }
        let ended = state
            .lines()
            .any(|line| matches!(line, "ActiveState=inactive" | "ActiveState=failed"));
        if !ended {
            return Ok(false);
        }
        let group = state
            .lines()
            .find_map(|s| s.strip_prefix("ControlGroup="))
            .ok_or("missing scope control group")?;
        if group.is_empty() {
            return Ok(true);
        }
        let events = Path::new("/sys/fs/cgroup")
            .join(group.trim_start_matches('/'))
            .join("cgroup.events");
        match fs::read_to_string(events) {
            Ok(data) => Ok(data.lines().any(|line| line == "populated 0")),
            Err(error) if error.kind() == ErrorKind::NotFound => {
                Ok(Path::new("/sys/fs/cgroup/cgroup.controllers").is_file())
            }
            Err(error) => Err(message(error)),
        }
    }
}

pub(super) fn stop(unit: &str) -> Result<(), String> {
    manager(&["stop", "--no-block", unit]).map(|_| ())
}

pub(super) fn revoke(dir: &Path) -> Result<(), String> {
    match fs::remove_file(dir.join("permit")) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(message(e)),
    }
}

// Use positional arguments throughout. The two drains belong to the scope,
// so both survive runner loss. Keep one extra byte to distinguish saturation
// from an exact fit. Continue draining to avoid breaking the worker's pipes.
const LAUNCH: &str = r#"
dir=$1
limit=$2
shift 2
/usr/bin/unlink "$dir/permit" || exit 125
capture() {
    /usr/bin/head -c "$limit" >"$dir/$1" &&
    /usr/bin/cat >/dev/null &&
    : >"$dir/$1.done"
}
if [[ -n $3 ]]; then
    : >"$dir/preparing" || exit 125
    (
        cd -- "$2" || exit 125
        /usr/bin/flock -o -x "$1" /bin/bash --noprofile --norc -c "$3" </dev/null
    ) > >(capture preparation) 2>&1 || exit 125
    : >"$dir/prepared" || exit 125
fi
shift 3
exec -- "$@" > >(capture stdout) 2> >(capture stderr)
"#;

pub(super) fn launch(
    unit: &str,
    dir: &Path,
    prepared: &Prepared,
    timeout: Duration,
    lock: &Path,
    preparation: Option<(&Path, &str)>,
) -> Result<Child, String> {
    let (checkout, script) = preparation.unwrap_or((Path::new(""), ""));
    let source = &prepared.command;
    let input = dir.join("input");
    fs::write(&input, &prepared.input).map_err(message)?;
    let mut cmd = Command::new("systemd-run");
    // Bound a worker even if the runner dies. Give the runner time to report its own timeout first.
    cmd.arg(format!(
        "--property=RuntimeMaxSec={}s",
        timeout.as_secs().saturating_add(5)
    ));
    cmd.args([
        "--user",
        "--scope",
        "--quiet",
        "--expand-environment=no",
        "--unit",
        unit,
        "--",
        "/bin/bash",
        "--noprofile",
        "--norc",
        "-c",
        LAUNCH,
        "klarch",
    ])
    .arg(dir)
    .arg((LIMIT + 1).to_string())
    .arg(lock)
    .arg(checkout)
    .arg(script)
    .arg(source.get_program())
    .args(source.get_args())
    .stdin(fs::File::open(input).map_err(message)?)
    .stdout(Stdio::null())
    .stderr(fs::File::create_new(dir.join("launcher")).map_err(message)?)
    .process_group(0);
    if let Some(path) = source.get_current_dir() {
        cmd.current_dir(path);
    }
    for (name, value) in source.get_envs() {
        if let Some(value) = value {
            cmd.env(name, value);
        } else {
            cmd.env_remove(name);
        }
    }
    fs::File::create_new(dir.join("permit")).map_err(message)?;
    cmd.spawn().map_err(message)
}

#[test]
fn a_delayed_helper_cannot_start_after_revocation() {
    let dir = tempfile::tempdir().unwrap();
    fs::File::create_new(dir.path().join("permit")).unwrap();
    revoke(dir.path()).unwrap();
    let output = Command::new("/bin/bash")
        .args(["-c", LAUNCH, "klarch"])
        .arg(dir.path())
        .args(["20", "/usr/bin/touch", "started"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(125));
    assert!(!dir.path().join("started").exists());
}
