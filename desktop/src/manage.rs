// Only typed desktop requests create proposals. Model output is never parsed.
use crate::{
    batch::Batch,
    files::Search,
    trash::{Restore, Trash},
    viewer::Viewer,
};
use std::{
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Debug, Clone)]
pub struct Folder(pub PathBuf, pub (u64, u64));
impl Folder {
    fn checked(&self) -> Result<PathBuf, String> {
        let m = self
            .0
            .symlink_metadata()
            .map_err(|_| "Created folder is missing.")?;
        if m.is_dir() && (m.dev(), m.ino()) == self.1 {
            Ok(self.0.clone())
        } else {
            Err("Created folder changed.".into())
        }
    }
}

pub enum Action {
    Move(Batch),
    Undo(Batch),
    Trash(Trash, String),
    Restore(Restore),
    View(Viewer, PathBuf),
}
impl Action {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Move(_) => "Move",
            Self::Undo(_) => "Undo move",
            Self::Trash(..) => "Move to Trash",
            Self::Restore(_) => "Restore",
            Self::View(..) => "Send to viewer",
        }
    }
    pub fn describe(&self) -> String {
        match self {
            Self::Move(b) | Self::Undo(b) => b.describe(),
            Self::View(v, p) => format!("{}\n{}", p.display(), v.label()),
            Self::Trash(_, s) => s.clone(),
            Self::Restore(r) => format!("{} → {}", r.src.display(), r.dst.display()),
        }
    }
    pub fn ready(&self) -> bool {
        !matches!(self,Self::Move(b) if !b.ready())
    }
    pub fn count(&self) -> usize {
        if let Self::Move(b) = self { b.len() } else { 1 }
    }
    fn execute(self) -> Result<(String, Option<Self>), String> {
        match self {
            Self::Move(b) => {
                let (text, rev) = b.apply();
                Ok((text, rev.map(Self::Undo)))
            }
            Self::Undo(b) => {
                let (text, _) = b.apply();
                Ok((text, None))
            }
            Self::View(v, _) => Ok((v.send()?, None)),
            Self::Trash(t, _) => {
                let r = t.apply()?;
                Ok((
                    format!("Moved to Trash · {}. Ask to restore it.", r.dst.display()),
                    Some(Self::Restore(r)),
                ))
            }
            Self::Restore(r) => {
                let p = r.dst.clone();
                r.apply()?;
                Ok((format!("Restored {}", p.display()), None))
            }
        }
    }
}
pub struct Proposal {
    pub action: Action,
    pub started: Instant,
}
impl Proposal {
    pub fn expired(&self) -> bool {
        self.started.elapsed() >= Duration::from_secs(30)
    }
}

#[derive(Default)]
pub struct State {
    pub pending: Option<Proposal>,
    pub folder: Option<Folder>,
    undo: Option<Action>,
    restore: Option<Action>,
    pub working: Option<std::sync::mpsc::Receiver<(String, Option<Action>)>>,
}
impl State {
    pub fn cancel(&mut self) {
        if let Some(p) = self.pending.take() {
            self.keep(p.action);
        }
    }
    fn keep(&mut self, a: Action) {
        match a {
            Action::Undo(_) => self.undo = Some(a),
            Action::Restore(_) => self.restore = Some(a),
            _ => (),
        }
    }
    pub fn omit(&mut self, index: usize) {
        if let Some(Proposal {
            action: Action::Move(b),
            ..
        }) = &mut self.pending
        {
            b.omit(index);
        }
    }
    pub fn start(&mut self) -> bool {
        let Some(p) = self.pending.take() else {
            return false;
        };
        if p.expired() || !p.action.ready() {
            self.keep(p.action);
            return false;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.working = Some(rx);
        std::thread::spawn(move || {
            let details = p.action.describe();
            let outcome = p.action.execute().unwrap_or_else(|e| {
                let message = format!("Could not verify completion. {e}\nCheck these paths before retrying.\n{details}");
                (message,None)
            });
            let _ = tx.send(outcome);
        });
        true
    }
    pub fn poll(&mut self) -> Option<String> {
        let (answer, receipt) = match self.working.as_ref()?.try_recv() {
            Ok(v) => v,
            Err(std::sync::mpsc::TryRecvError::Empty) => return None,
            Err(_) => (
                "Worker stopped. Check the paths before retrying.".into(),
                None,
            ),
        };
        self.working = None;
        if let Some(a) = receipt {
            self.keep(a)
        }
        Some(answer)
    }
    pub fn request(&mut self, q: &str, search: Option<&Search>) -> Option<Result<Action, String>> {
        let key = q.trim_end_matches(['?', '!']).to_ascii_lowercase();
        match key.as_str() {
            "undo" | "undo move" | "undo that" => {
                return Some(self.undo.take().ok_or("No verified move to undo.".into()));
            }
            "restore" | "restore it" | "restore from trash" => {
                return Some(
                    self.restore
                        .take()
                        .ok_or("No Trash receipt in this session.".into()),
                );
            }
            _ => (),
        }
        let verb = key.split_whitespace().next()?;
        if !matches!(verb, "move" | "trash" | "delete" | "remove" | "organize")
            && !key.ends_with(" in viewer")
            && !key.ends_with(" in default app")
        {
            return None;
        }
        Some(self.prepare(q, &key, search))
    }
    fn prepare(&self, q: &str, key: &str, search: Option<&Search>) -> Result<Action, String> {
        let home = PathBuf::from(std::env::var_os("HOME").ok_or("No home directory.")?);
        if !home.is_absolute() || home.canonicalize().ok().as_ref() != Some(&home) {
            return Err("Cannot verify home directory.".into());
        }
        let s = search.ok_or("Find the file first and choose a result number.")?;
        let source = |arg: &str| -> Result<PathBuf, String> {
            let arg = arg.trim();
            let arg = arg
                .strip_prefix("number ")
                .or_else(|| arg.strip_prefix("result "))
                .or_else(|| arg.strip_prefix('#'))
                .unwrap_or(arg);
            let i=match arg{
                "it"|"this file"|"that file"=>None,
                _=>Some(arg.parse::<usize>().ok().and_then(|v|v.checked_sub(1)).ok_or("Specify one displayed result number. Permanent and recursive deletion are unavailable.")?)
            };
            let p = s.checked_source(i)?;
            allowed(&home, &p)?;
            Ok(p)
        };
        if let Some(arg) = key.strip_prefix("open ").and_then(|v| {
            v.strip_suffix(" in viewer")
                .or_else(|| v.strip_suffix(" in default app"))
        }) {
            let path = source(arg)?;
            let viewer = Viewer::new(&path)?;
            source(arg)?;
            if !viewer.available() {
                return Err(format!(
                    "{} · use ‘open number 1’ with the file number for an ASK preview.",
                    viewer.label()
                ));
            }
            return Ok(Action::View(viewer, path));
        }
        let (verb, arg) = key
            .split_once(' ')
            .ok_or("Choose a file by result number.")?;
        if matches!(verb, "trash" | "delete" | "remove") || arg.ends_with(" to trash") {
            let src = source(arg.strip_suffix(" to trash").unwrap_or(arg))?;
            let data = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".local/share"));
            if !data.starts_with(&home) {
                return Err("Home Trash unavailable.".into());
            }
            let t = Trash::new(&src, &data.join("Trash"))?;
            source(arg.strip_suffix(" to trash").unwrap_or(arg))?;
            let desc = format!(
                "{} · {} bytes\nRecovery location · {}\nRestore to · {}",
                src.display(),
                src.metadata().map_err(|e| e.to_string())?.len(),
                t.dst.display(),
                src.display()
            );
            return Ok(Action::Trash(t, desc));
        }
        let (ids, folder) = if let Some(ids) = arg.strip_suffix(" there") {
            (
                ids,
                self.folder
                    .as_ref()
                    .ok_or("Create a destination first or name an existing folder.")?
                    .checked()?,
            )
        } else {
            let (ids, tail) = arg
                .split_once(" to ")
                .ok_or("Where should I move it? Try ‘move 1 to Downloads’.")?;
            let name = &q[key.len() - tail.len()..key.len()];
            let mut parts = name.split('/');
            let mut dest = match parts.next() {
                Some(v) if v.eq_ignore_ascii_case("downloads") => home.join("Downloads"),
                Some(v) if v.eq_ignore_ascii_case("documents") => home.join("Documents"),
                _ => {
                    return Err(
                        "Choose Documents or Downloads, optionally followed by /folder.".into(),
                    );
                }
            };
            for part in parts {
                if part.is_empty() || part.starts_with('.') || part.trim() != part {
                    return Err("Invalid folder.".into());
                }
                dest.push(part);
            }
            (ids, dest)
        };
        allowed(&home, &folder)?;
        if !folder.is_dir() {
            return Err(
                "Destination missing. Create the folder separately, then request a new move."
                    .into(),
            );
        }
        let mut pairs = Vec::new();
        for arg in ids.split(',') {
            if pairs.len() >= 10 {
                return Err("Select up to ten files.".into());
            }
            let src = source(arg)?;
            let dst = folder.join(src.file_name().ok_or("Missing filename")?);
            pairs.push((src, dst));
        }
        let batch = Batch::new(pairs)?;
        for arg in ids.split(',') {
            source(arg)?;
        }
        Ok(Action::Move(batch))
    }
}

fn allowed(home: &Path, path: &Path) -> Result<(), String> {
    let name = path.to_str().ok_or("Invalid path")?;
    if !(path.starts_with(home.join("Documents")) || path.starts_with(home.join("Downloads")))
        || crate::clean(name) != name
        || name.chars().any(char::is_control)
        || path
            .strip_prefix(home)
            .unwrap()
            .components()
            .any(|p| p.as_os_str().to_string_lossy().starts_with('.'))
        || path.exists() && path.canonicalize().ok().as_deref() != Some(path)
    {
        return Err("Choose a visible, non-linked path in Documents or Downloads.".into());
    }
    Ok(())
}
#[test]
fn one_use_expiry_and_boundaries() {
    let root = std::env::temp_dir().join(format!("ask-expiry-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let docs = root.join("Documents");
    std::fs::create_dir(&docs).unwrap();
    let src = docs.join("sample.txt");
    std::fs::write(&src, b"original").unwrap();
    let dst = root.join("Downloads");
    std::fs::create_dir(&dst).unwrap();
    assert!(allowed(&root, &src).is_ok());
    assert!(allowed(&root, &root.join("Desktop/sample.txt")).is_err());
    let target = dst.join("sample.txt");
    let plan = || Proposal {
        action: Action::Move(Batch::new(vec![(src.clone(), target.clone())]).unwrap()),
        started: Instant::now(),
    };
    let mut state = State::default();
    let mut old = plan();
    old.started -= Duration::from_secs(31);
    state.pending = Some(old);
    assert!(!state.start());
    state.pending = Some(plan());
    state.cancel();
    assert!(!state.start() && src.exists());
    state.pending = Some(plan());
    assert!(state.start());
    assert!(!state.start());
    for _ in 0..200 {
        if state.poll().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(state.undo.is_some() && target.exists() && !src.exists());
    std::fs::remove_dir_all(root).unwrap();
}
