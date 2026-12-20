use std::{
    fs::{self, File, OpenOptions},
    os::unix::{
        fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
        io::AsRawFd,
    },
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub fn downloads() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or("HOME unavailable")?;
    Ok(home.join("Downloads"))
}

pub struct Pending {
    parent: PathBuf,
    target: PathBuf,
    held: Option<File>,
    started: Instant,
}

fn directory(path: &Path) -> Result<File, String> {
    // Linux O_DIRECTORY | O_NOFOLLOW. Keep this descriptor across confirmation.
    OpenOptions::new()
        .read(true)
        .custom_flags(0x10000 | 0x20000)
        .open(path)
        .map_err(|_| "Downloads must be an accessible real directory.".into())
}

impl Pending {
    pub fn new(downloads: &Path, name: &str, now: Instant) -> Result<Self, String> {
        if !downloads.is_absolute()
            || name.is_empty()
            || name.len() > 64
            || name.starts_with('-')
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
        {
            return Err(
                "Choose a single folder name using letters, numbers, underscores or hyphens."
                    .into(),
            );
        }
        let target = downloads.join(name);
        let text = target.to_str().ok_or("Cannot safely display this path.")?;
        if crate::clean(text) != text || text.chars().any(char::is_control) {
            return Err("Cannot safely display this path.".into());
        }
        let held = directory(downloads)?;
        match target.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Ok(_) => return Err("That name already exists. Nothing changed.".into()),
            Err(e) => return Err(e.to_string()),
        }
        Ok(Self {
            parent: downloads.to_owned(),
            target,
            held: Some(held),
            started: now,
        })
    }
    pub fn path(&self) -> &str {
        self.target.to_str().expect("validated display path")
    }
    pub fn expired(&self, now: Instant) -> bool {
        now.checked_duration_since(self.started)
            .is_none_or(|elapsed| elapsed >= Duration::from_secs(30))
    }
    pub fn resolve(&mut self, approve: bool, now: Instant) -> Result<String, String> {
        let held = self.held.take().ok_or("No approval pending.")?;
        if !approve {
            return Err("Cancelled.".into());
        }
        if self.expired(now) {
            return Err("Approval expired. Please ask again.".into());
        }
        let identity = |f: &File| {
            f.metadata()
                .map(|m| (m.dev(), m.ino()))
                .map_err(|e| e.to_string())
        };
        if identity(&held)? != identity(&directory(&self.parent)?)? {
            return Err("Downloads changed. Cancelled.".into());
        }
        let pinned = PathBuf::from(format!("/proc/self/fd/{}", held.as_raw_fd()));
        let name = self.target.file_name().ok_or("Missing folder name")?;
        fs::DirBuilder::new()
            .mode(0o700)
            .create(pinned.join(name))
            .map_err(|e| format!("Folder not created. {e}"))?;
        Ok(format!("Created {}", self.path()))
    }
}
