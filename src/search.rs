// ASK-027-0 src/search.rs
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

const MAX_ENTRIES: usize = 3000;
const MAX_DEPTH: usize = 4;
const MAX_RESULTS: usize = 20;

pub struct Results {
    pub file_count: usize,
    pub paths: Vec<String>,
    pub limited: bool,
    pub skipped: usize,
}
pub fn find(
    root: &std::path::Path,
    needle: &str,
    cancelled: &dyn Fn() -> bool,
) -> Result<Results, String> {
    let mut skipped = 0;
    if needle.is_empty() || needle.chars().any(char::is_control) {
        return Err("Provide a filename or part of a name".into());
    }
    match root.symlink_metadata() {
        Ok(m) if m.is_dir() => (),
        Ok(_) => return Err("Choose a real folder, without links.".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(format!(
                "Folder not found · {}. Choose a different folder.",
                root.display()
            ));
        }
        Err(_) => return Err("Cannot access this folder. Check its permissions.".into()),
    }
    let needle = needle.trim();
    let mut queue = VecDeque::from([(root.to_path_buf(), PathBuf::new(), 0usize)]);
    let mut matches = Vec::new();
    let mut visited = 0usize;

    'bfs: while let Some((dir, rel_dir, depth)) = queue.pop_front() {
        if cancelled() {
            return Err("Search stopped.".into());
        }
        if dir.is_symlink() {
            continue;
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            if depth == 0 {
                return Err("Cannot read this folder. Check its permissions.".into());
            }
            skipped += 1;
            continue;
        };
        for entry in rd {
            if cancelled() {
                return Err("Search stopped.".into());
            }
            let Ok(entry) = entry else {
                skipped += 1;
                continue;
            };
            visited += 1;
            if visited > MAX_ENTRIES {
                break 'bfs;
            }
            let Ok(ft) = entry.file_type() else {
                skipped += 1;
                continue;
            };
            if !ft.is_dir() && !ft.is_file() {
                continue;
            }
            let Ok(name) = entry.file_name().into_string() else {
                skipped += 1;
                continue;
            };
            if name.starts_with('.') || name.chars().any(char::is_control) {
                continue;
            }
            let rel = if rel_dir.as_os_str().is_empty() {
                PathBuf::from(&name)
            } else {
                rel_dir.join(&name)
            };
            if let Some(score) = crate::rank::score(&name, needle) {
                matches.push((ft.is_dir(), score, rel.to_string_lossy().into_owned()));
            }
            if ft.is_dir() && depth + 1 < MAX_DEPTH {
                queue.push_back((entry.path(), rel, depth + 1));
            }
        }
    }

    matches.sort();
    let limited = visited > MAX_ENTRIES || matches.len() > MAX_RESULTS;
    Ok(Results {
        file_count: matches
            .iter()
            .take(MAX_RESULTS)
            .take_while(|m| !m.0)
            .count(),
        limited,
        skipped,
        paths: matches
            .into_iter()
            .take(MAX_RESULTS)
            .map(|(_, _, p)| p)
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static SEQ: AtomicUsize = AtomicUsize::new(0);
    struct Tmp(PathBuf);
    impl Tmp {
        fn new() -> Self {
            let p = std::env::temp_dir().join(format!(
                "ask027_{}_{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn filters_depth_hidden_case_and_limit() {
        let t = Tmp::new();
        fs::create_dir_all(t.0.join("Sub/a/b/c")).unwrap();
        fs::create_dir_all(t.0.join(".hid")).unwrap();
        fs::write(t.0.join(".hid/hit.txt"), b"").unwrap();
        fs::write(t.0.join(".hit.txt"), b"").unwrap();
        fs::write(t.0.join("Sub/a/b/HIT4.txt"), b"").unwrap();
        fs::write(t.0.join("Sub/a/b/c/hit5.txt"), b"").unwrap();
        fs::create_dir_all(t.0.join("HitDir")).unwrap();
        for i in 0..25 {
            fs::write(t.0.join(format!("filehit_{i:02}.txt")), b"").unwrap();
        }
        #[cfg(unix)]
        let _ = std::os::unix::fs::symlink(t.0.join("HitDir"), t.0.join("Hit_sym"));

        let res = find(&t.0, "HIT", &|| false).unwrap();
        let lines: Vec<_> = res.paths.iter().map(String::as_str).collect();
        assert_eq!(lines.len(), 20);
        assert!(res.limited);
        assert_eq!(res.file_count, 20);
        assert_eq!(lines[0], "Sub/a/b/HIT4.txt");
        assert!(lines[1..].windows(2).all(|w| w[0] <= w[1]));
        assert!(!lines.contains(&"HitDir"));
        assert!(lines.contains(&"Sub/a/b/HIT4.txt"));
        assert!(!lines.iter().any(|l| {
            l.contains(".hid") || l.contains("hit5") || l.contains("Hit_sym") || *l == ".hit.txt"
        }));
    }

    #[test]
    fn files_before_folders_and_distinct_paths() {
        let t = Tmp::new();
        for dir in ["B", "A", "resume"] {
            fs::create_dir(t.0.join(dir)).unwrap();
        }
        for f in [
            "B/resume.pdf",
            "A/resume.pdf",
            "cv.pdf",
            "resume-template.pdf",
            "resume.pdf.bak",
        ] {
            fs::write(t.0.join(f), "").unwrap();
        }
        let r = find(&t.0, "resume", &|| false).unwrap();
        assert_eq!(r.file_count, 5);
        assert_eq!(
            r.paths,
            [
                "A/resume.pdf",
                "B/resume.pdf",
                "cv.pdf",
                "resume-template.pdf",
                "resume.pdf.bak",
                "resume"
            ]
        );
        assert_eq!(
            find(&t.0, "resume-template.pdf", &|| false).unwrap().paths[0],
            "resume-template.pdf"
        );
    }

    #[test]
    fn cancel_during_scan_and_leave_data_unread() {
        let t = Tmp::new();
        let file = t.0.join("resume.txt");
        fs::write(&file, b"private").unwrap();
        let epoch = std::time::UNIX_EPOCH;
        fs::File::open(&file)
            .unwrap()
            .set_times(fs::FileTimes::new().set_accessed(epoch))
            .unwrap();
        fs::write(t.0.join("cv.txt"), b"private").unwrap();
        let checks = std::cell::Cell::new(0);
        let stopped = find(&t.0, "resume", &|| {
            checks.set(checks.get() + 1);
            checks.get() == 3
        });
        assert_eq!(stopped.err().as_deref(), Some("Search stopped."));
        assert_eq!(find(&t.0, "resume", &|| false).unwrap().file_count, 2);
        assert_eq!(fs::metadata(file).unwrap().accessed().unwrap(), epoch);
    }

    #[test]
    fn bounds_and_validation() {
        let t = Tmp::new();
        fs::create_dir_all(t.0.join("Sub")).unwrap();
        fs::write(t.0.join("Sub/f_deep"), b"").unwrap();
        for i in 0..3005 {
            fs::write(t.0.join(format!("f_{i:04}")), b"").unwrap();
        }
        let res = find(&t.0, "f_", &|| false).unwrap();
        assert_eq!(res.paths.len(), 20);
        assert!(
            !res.paths
                .iter()
                .map(String::as_str)
                .any(|l| l == "Sub/f_deep")
        );
        assert!(find(&t.0, "", &|| false).is_err());
        assert!(find(&t.0, "a\nb", &|| false).is_err());
        assert!(find(&t.0.join("missing"), "a", &|| false).is_err());
    }
}
