use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempGuard(PathBuf, bool);
impl Drop for TempGuard {
    fn drop(&mut self) {
        if self.1 {
            let _ = fs::remove_file(&self.0);
        }
    }
}

pub(crate) fn euid() -> Result<u32, String> {
    let s = fs::read_to_string("/proc/self/status").map_err(|e| e.to_string())?;
    let line = s
        .lines()
        .find(|l| l.starts_with("Uid:"))
        .ok_or("missing Uid")?;
    line.split_whitespace()
        .nth(2)
        .ok_or("bad Uid")?
        .parse()
        .map_err(|_| "bad Uid".into())
}

fn no_symlinks(path: &Path) -> Result<(), String> {
    let mut cur = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => return Err("parent traversal forbidden".into()),
            Component::RootDir | Component::Prefix(_) | Component::Normal(_) => {
                cur.push(c);
                match fs::symlink_metadata(&cur) {
                    Ok(m) if m.file_type().is_symlink() => return Err("symlink rejected".into()),
                    Ok(_) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
                    Err(e) => return Err(e.to_string()),
                }
            }
            Component::CurDir => {}
        }
    }
    Ok(())
}

pub fn save(path: &std::path::Path, data: &str) -> Result<(), String> {
    if !path.is_absolute() {
        return Err("path must be absolute".into());
    }
    let dir = path.parent().ok_or("missing dedicated dir")?;
    let trusted = dir.parent().ok_or("missing trusted parent")?;
    let _ = path.file_name().ok_or("missing file name")?;
    no_symlinks(path)?;

    let uid = euid()?;
    let tm = fs::symlink_metadata(trusted).map_err(|e| e.to_string())?;
    if tm.file_type().is_symlink()
        || !tm.is_dir()
        || (tm.uid() != uid && tm.uid() != 0)
        || (tm.mode() & 0o022 != 0)
    {
        return Err("untrusted parent".into());
    }

    match DirBuilder::new().mode(0o700).create(dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.to_string()),
    }
    let dm = fs::symlink_metadata(dir).map_err(|e| e.to_string())?;
    if dm.file_type().is_symlink() || !dm.is_dir() || dm.uid() != uid || (dm.mode() & 0o077 != 0) {
        return Err("invalid dedicated dir".into());
    }

    match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() || !m.is_file() || m.uid() != uid || m.nlink() != 1 => {
            return Err("target rejected".into());
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }

    let ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let tmp = dir.join(format!(".pref.{}.{ns}.tmp", std::process::id()));

    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    let mut guard = TempGuard(tmp.clone(), true);
    f.write_all(data.as_bytes()).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())?;
    drop(f);
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    guard.1 = false;
    File::open(dir)
        .and_then(|d| d.sync_all())
        .map_err(|e| e.to_string())
}

fn location(scope: &str, key: &str) -> Result<PathBuf, String> {
    let root = crate::settings::path()?
        .parent()
        .and_then(Path::parent)
        .ok_or("Invalid config root")?
        .to_owned();
    let tag = match scope {
        "global" => "global".to_owned(),
        "project" => {
            let m = fs::metadata(".").map_err(|e| e.to_string())?;
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut identity = DefaultHasher::new();
            std::env::current_dir()
                .map_err(|e| e.to_string())?
                .hash(&mut identity);
            format!("project-{}-{}-{:x}", m.dev(), m.ino(), identity.finish())
        }
        _ => return Err("Use global or project".into()),
    };
    if !matches!(key, "style" | "model" | "language") {
        return Err("Choose style, language or model".into());
    }
    Ok(root.join("ask-preferences").join(format!("v1-{tag}-{key}")))
}
fn valid(key: &str, value: &str) -> bool {
    match key {
        "language" => matches!(value, "english" | "hindi" | "hinglish" | "auto"),
        "style" => matches!(value, "concise" | "detailed" | "technical"),
        "model" => crate::settings::validate_model(value).is_ok(),
        _ => false,
    }
}
fn read(scope: &str, key: &str) -> Result<Option<String>, String> {
    let path = location(scope, key)?;
    no_symlinks(&path)?;
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Ok(m)
            if m.is_file()
                && m.nlink() == 1
                && m.mode() & 0o077 == 0
                && m.uid() == euid()?
                && m.len() <= 220 => {}
        _ => return Err("Unsafe preference file".into()),
    }
    let value = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if !valid(key, &value) {
        return Err("Invalid preference".into());
    }
    Ok(Some(value))
}
pub fn effective(key: &str) -> Option<(String, &'static str)> {
    for scope in ["project", "global"] {
        match read(scope, key) {
            Ok(Some(v)) => return Some((v, scope)),
            Err(_) => eprintln!("Ignoring unreadable {scope} {key}. Use /forget {scope} {key}."),
            _ => {}
        }
    }
    None
}
pub fn command(q: &str, private: bool) -> Result<String, String> {
    if private {
        return Ok("Private chat · saved preferences disabled".into());
    }
    let parts = q.split_whitespace().collect::<Vec<_>>();
    const HELP: &str = concat!(
        "Use /memory, /remember project|global style concise|technical|detailed, ",
        "/remember project|global model NAME, /remember project|global language auto|english|hindi|hinglish or /forget project|global style|model|language"
    );
    match parts.as_slice() {
        ["/memory"] => {
            let mut rows = Vec::new();
            for scope in ["project", "global"] {
                for key in ["style", "model", "language"] {
                    if let Some(v) = read(scope, key)? {
                        rows.push(format!("{scope} {key} · {v}"))
                    }
                }
            }
            if rows.is_empty() {
                rows.push("No saved preferences".to_owned())
            }
            Ok(rows.join("\n"))
        }
        ["/remember", scope, key, value] if valid(key, value) => {
            let path = location(scope, key)?;
            if *key == "model" && *value != "auto" {
                crate::installed(value)?
            }
            save(&path, value)?;
            Ok(format!(
                "Saved {scope} {key}. Model changes apply on next chat."
            ))
        }
        ["/forget", scope, key] => {
            let path = location(scope, key)?;
            no_symlinks(&path)?;
            match fs::remove_file(path) {
                Ok(()) => Ok(format!(
                    "Forgot {scope} {key}. Current model stays active until exit."
                )),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    Ok("No matching preference".into())
                }
                Err(e) => Err(e.to_string()),
            }
        }
        _ => Err(HELP.into()),
    }
}
