use std::{
    fs::{self, File, OpenOptions},
    os::unix::{
        fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
        io::AsRawFd,
    },
    path::{Component, Path, PathBuf},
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
    pub receipt: Option<(u64, u64)>,
    started: Instant,
}

fn directory(path: &Path, err: &str) -> Result<File, String> {
    // Linux O_DIRECTORY | O_NOFOLLOW. Keep this descriptor across confirmation.
    OpenOptions::new()
        .read(true)
        .custom_flags(0x10000 | 0x20000)
        .open(path)
        .map_err(|_| err.into())
}

fn pinned(dir: &File) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd()))
}

fn identity(file: &File) -> Result<(u64, u64), String> {
    file.metadata()
        .map(|m| (m.dev(), m.ino()))
        .map_err(|e| e.to_string())
}

fn is_invisible(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{115F}'
                | '\u{1160}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{E0100}'..='\u{E01EF}'
        )
}

fn valid_name(name: &str) -> bool {
    let mut comps = Path::new(name).components();
    !name.is_empty()
        && name.len() <= 255
        && name.chars().count() <= 64
        && !name.starts_with(['-', ' '])
        && !name.ends_with(' ')
        && !name.contains("  ")
        && name
            .chars()
            .all(|c| !is_invisible(c) && (c.is_alphanumeric() || matches!(c, ' ' | '_' | '-')))
        && matches!(comps.next(), Some(Component::Normal(s)) if s.to_str() == Some(name))
        && comps.next().is_none()
}

impl Pending {
    pub fn new(downloads: &Path, name: &str, now: Instant) -> Result<Self, String> {
        if !downloads.is_absolute()
            || downloads
                .components()
                .any(|c| matches!(c, Component::ParentDir))
            || !valid_name(name)
        {
            return Err(
                "Choose a single folder name using letters, numbers, spaces, underscores or hyphens."
                    .into(),
            );
        }
        let target = downloads.join(name);
        let text = target.to_str().ok_or("Cannot safely display this path.")?;
        if crate::clean(text) != text || text.chars().any(is_invisible) {
            return Err("Cannot safely display this path.".into());
        }
        let held = directory(downloads, "Downloads must be an accessible real directory.")?;
        match pinned(&held).join(name).symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Ok(_) => return Err("That name already exists. Nothing changed.".into()),
            Err(e) => return Err(e.to_string()),
        }
        Ok(Self {
            parent: downloads.to_owned(),
            target,
            held: Some(held),
            receipt: None,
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
        let expected = identity(&held)?;
        if expected
            != identity(&directory(
                &self.parent,
                "Downloads must be an accessible real directory.",
            )?)?
        {
            return Err("Downloads changed. Cancelled.".into());
        }
        let name = self.target.file_name().ok_or("Missing folder name")?;
        let created_at = pinned(&held).join(name);
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&created_at)
            .map_err(|e| format!("Folder not created. {e}"))?;
        let created = directory(&created_at, "Created folder verification failed.")?;
        let created_id = identity(&created)?;
        if identity(&directory(
            &pinned(&created).join(".."),
            "Created folder verification failed.",
        )?)? != expected
            || identity(&directory(&self.parent, "Downloads changed after create.")?)? != expected
            || identity(&directory(
                &self.target,
                "Created folder verification failed.",
            )?)? != created_id
        {
            return Err("Folder verification failed after create.".into());
        }
        self.receipt = Some(created_id);
        Ok(format!("Created {}", self.path()))
    }
}
