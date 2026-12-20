use std::io::Read;
use std::os::unix::{
    fs::{MetadataExt, OpenOptionsExt},
    io::AsRawFd,
};
use std::time::{Duration, Instant};
use std::{
    fs,
    io::{BufRead, IsTerminal},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
#[derive(Debug, PartialEq)]
struct Entry {
    title: String,
    path: PathBuf,
    source: &'static str,
}
fn scan(dir: &Path, source: &'static str, query: &str, items: &mut Vec<Entry>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for file in entries.flatten().take(3000) {
        let path = file.path();
        let Some(stem) = path.file_stem().and_then(|v| v.to_str()) else {
            continue;
        };
        let Some(ext) = path.extension().and_then(|v| v.to_str()) else {
            continue;
        };
        if stem.starts_with('.') || stem.chars().any(char::is_control) {
            continue;
        }
        let title = if source == "AppImage" {
            if !ext.eq_ignore_ascii_case("AppImage")
                || !path.symlink_metadata().is_ok_and(|m| m.is_file())
            {
                continue;
            }
            stem.to_owned()
        } else {
            if ext != "desktop"
                || !path
                    .metadata()
                    .is_ok_and(|m| m.is_file() && m.len() <= 131072)
            {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let Some(title) = crate::desktop::name(&text) else {
                continue;
            };
            title.to_string()
        };
        if [stem, &title, stem.rsplit('.').next().unwrap_or(stem)]
            .iter()
            .any(|s| s.eq_ignore_ascii_case(query))
        {
            items.push(Entry {
                title,
                path,
                source,
            })
        }
    }
}
fn discover(query: &str) -> Vec<Entry> {
    let mut items = vec![];
    for (dir, kind) in [
        ("/usr/share/applications", "system"),
        ("/usr/local/share/applications", "system"),
        ("/var/lib/flatpak/exports/share/applications", "Flatpak"),
    ] {
        scan(Path::new(dir), kind, query, &mut items);
    }
    if let Some(home) = std::env::var_os("HOME") {
        for (dir, kind) in [
            (".local/share/applications", "user"),
            (".local/share/flatpak/exports/share/applications", "Flatpak"),
            ("Applications", "AppImage"),
            (".local/bin", "AppImage"),
        ] {
            scan(&Path::new(&home).join(dir), kind, query, &mut items);
        }
    }
    items
}
fn describe(items: &[Entry]) -> String {
    items
        .iter()
        .map(|e| format!("{} · {} · {}", e.title, e.source, e.path.display()))
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn info(query: &str) -> Option<String> {
    let items = discover(query);
    (!items.is_empty()).then(|| describe(&items))
}
fn trusted(entry: &Entry) -> bool {
    entry.source == "system"
        && entry
            .path
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.uid() == 0 && m.mode() & 0o022 == 0)
}
// Keep the root-owned launcher open across approval. Revalidate its contents,
// including Exec, even when the displayed name has not changed.
struct Launcher {
    file: fs::File,
    contents: Vec<u8>,
    identity: (u64, u64),
}
impl Launcher {
    fn read(path: &Path) -> Option<Self> {
        let file = fs::OpenOptions::new()
            .read(true)
            .custom_flags(0x20000 | 0x800)
            .open(path)
            .ok()?;
        let meta = file.metadata().ok()?;
        if !meta.is_file() || meta.len() > 131072 {
            return None;
        }
        let mut contents = vec![];
        (&file).take(131073).read_to_end(&mut contents).ok()?;
        if contents.len() > 131072 {
            return None;
        }
        Some(Self {
            file,
            contents,
            identity: (meta.dev(), meta.ino()),
        })
    }
    fn unchanged(&self, path: &Path) -> bool {
        Self::read(path).is_some_and(|current| {
            self.identity == current.identity && self.contents == current.contents
        })
    }
    fn pinned(&self) -> PathBuf {
        PathBuf::from(format!(
            "/proc/{}/fd/{}",
            std::process::id(),
            self.file.as_raw_fd()
        ))
    }
}
pub fn open(query: &str, input: &mut (impl BufRead + IsTerminal)) -> Result<String, String> {
    let items = discover(query);
    let [entry] = items.as_slice() else {
        return Ok(if items.is_empty() {
            format!("No matching desktop application for {query}.")
        } else {
            format!("Multiple matches. No launch.\n{}", describe(&items))
        });
    };
    let description = describe(&items);
    if !trusted(entry) {
        return Ok(format!(
            "{description}\nPreview only. Launch requires a protected system desktop entry."
        ));
    }
    if !input.is_terminal() || !std::io::stderr().is_terminal() {
        return Ok(format!(
            "{description}\nPreview only. Interactive confirmation required."
        ));
    }
    let launcher = Launcher::read(&entry.path).ok_or("Cannot verify application.")?;
    let started = Instant::now();
    eprint!("Open {}? [y/N] (30s) ", crate::clean(&description));
    let mut answer = String::new();
    input.read_line(&mut answer).map_err(|e| e.to_string())?;
    if answer.trim() != "y" {
        return Ok("Cancelled.".into());
    }
    if started.elapsed() >= Duration::from_secs(30) {
        return Err("Approval expired.".into());
    }
    if !trusted(entry) || discover(query) != items || !launcher.unchanged(&entry.path) {
        return Err("Application changed. Cancelled.".into());
    }
    let status = Command::new("/usr/bin/gio")
        .arg("launch")
        .arg(launcher.pinned())
        .current_dir("/")
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(format!("Launch requested for {}", entry.title))
    } else {
        Err("Desktop launcher failed.".into())
    }
}
#[test]
fn exported_desktops_and_portable_files_are_discovery_only() {
    let dir = std::env::temp_dir().join(format!("ask-export-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("org.example.Reader.desktop"),
        "[Desktop Entry]\nType=Application\nName=Reader\nExec=example",
    )
    .unwrap();
    fs::write(dir.join("Reader.AppImage"), "").unwrap();
    let mut found = vec![];
    scan(&dir, "Flatpak", "reader", &mut found);
    scan(&dir, "AppImage", "reader", &mut found);
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|e| !trusted(e)));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn launch_rejects_same_name_changes() {
    let dir = std::env::temp_dir().join(format!("ask-launch-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("test.desktop");
    let original = "Name=Example\nExec=first";
    fs::write(&file, original).unwrap();
    let snapshot = Launcher::read(&file).unwrap();
    assert!(snapshot.unchanged(&file));
    fs::write(&file, "Name=Example\nExec=other").unwrap();
    assert!(!snapshot.unchanged(&file));
    fs::rename(&file, dir.join("old")).unwrap();
    fs::write(&file, original).unwrap();
    assert!(!snapshot.unchanged(&file));
    fs::remove_dir_all(dir).unwrap();
}
