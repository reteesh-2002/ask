// ASK-027-0 src/search.rs
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

const MAX_ENTRIES: usize = 3000;
const MAX_DEPTH: usize = 4;
const MAX_RESULTS: usize = 20;

pub struct Results {
    pub paths: Vec<String>,
    pub limited: bool,
    pub skipped: usize,
}
pub fn find(root: &std::path::Path, needle: &str) -> Result<Results, String> {
    let mut skipped = 0;
    if needle.is_empty() || needle.chars().any(char::is_control) {
        return Err("Provide a filename or part of a name".into());
    }
    if root.is_symlink() || !root.is_dir() {
        return Err("root is not a directory".into());
    }
    let needle = needle.to_lowercase();
    let mut queue = VecDeque::from([(root.to_path_buf(), PathBuf::new(), 0usize)]);
    let mut matches = Vec::new();
    let mut visited = 0usize;

    'bfs: while let Some((dir, rel_dir, depth)) = queue.pop_front() {
        if dir.is_symlink() {
            continue;
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            if depth == 0 {
                return Err("cannot read root".into());
            }
            skipped += 1;
            continue;
        };
        for entry in rd {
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
            if ft.is_symlink() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name.chars().any(char::is_control) {
                continue;
            }
            let rel = if rel_dir.as_os_str().is_empty() {
                PathBuf::from(&name)
            } else {
                rel_dir.join(&name)
            };
            if let Some(score) = crate::rank::score(&name, &needle) {
                matches.push((score, rel.to_string_lossy().into_owned()));
            }
            if ft.is_dir() && depth + 1 < MAX_DEPTH {
                queue.push_back((entry.path(), rel, depth + 1));
            }
        }
    }

    matches.sort();
    let limited = visited > MAX_ENTRIES || matches.len() > MAX_RESULTS;
    Ok(Results {
        limited,
        skipped,
        paths: matches
            .into_iter()
            .take(MAX_RESULTS)
            .map(|(_, p)| p)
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

        let res = find(&t.0, "HIT").unwrap();
        let lines: Vec<_> = res.paths.iter().map(String::as_str).collect();
        assert_eq!(lines.len(), 20);
        assert!(res.limited);
        assert_eq!(&lines[..2], &["HitDir", "Sub/a/b/HIT4.txt"]);
        assert!(lines[2..].windows(2).all(|w| w[0] <= w[1]));
        assert!(lines.contains(&"HitDir"));
        assert!(lines.contains(&"Sub/a/b/HIT4.txt"));
        assert!(!lines.iter().any(|l| {
            l.contains(".hid") || l.contains("hit5") || l.contains("Hit_sym") || *l == ".hit.txt"
        }));
    }

    #[test]
    fn bounds_and_validation() {
        let t = Tmp::new();
        fs::create_dir_all(t.0.join("Sub")).unwrap();
        fs::write(t.0.join("Sub/f_deep"), b"").unwrap();
        for i in 0..3005 {
            fs::write(t.0.join(format!("f_{i:04}")), b"").unwrap();
        }
        let res = find(&t.0, "f_").unwrap();
        assert_eq!(res.paths.len(), 20);
        assert!(
            !res.paths
                .iter()
                .map(String::as_str)
                .any(|l| l == "Sub/f_deep")
        );
        assert!(find(&t.0, "").is_err());
        assert!(find(&t.0, "a\nb").is_err());
        assert!(find(&t.0.join("missing"), "a").is_err());
    }
}
