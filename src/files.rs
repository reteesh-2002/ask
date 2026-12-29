use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
static NEXT: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResultId {
    generation: u64,
    index: usize,
}

pub struct Search {
    generation: u64,
    root: PathBuf,
    base: PathBuf,
    needle: String,
    ambiguous: bool,
    files: Vec<(usize, PathBuf, std::fs::Metadata)>,
    selected: Option<ResultId>,
    results: crate::search::Results,
}
impl Search {
    pub fn new(query: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, String> {
        let mut root = PathBuf::from(".");
        let mut needle = query.strip_prefix("my ").unwrap_or(query);
        if let Some((term, folder)) = needle.rsplit_once(" in ") {
            let folder=match folder.to_ascii_lowercase().as_str(){
            "downloads"=>"Downloads",
            "documents"=>"Documents",
            "desktop"=>"Desktop",
            _=>return Err("Use Downloads, Documents or Desktop, or omit the folder for the current directory.".into())
        };
            root = PathBuf::from(std::env::var_os("HOME").ok_or("HOME unavailable")?).join(folder);
            needle = term;
        }
        if root == std::path::Path::new(".")
            && matches!(
                query.to_lowercase().as_str(),
                "my resume" | "my cv" | "my résumé" | "my resuem"
            )
        {
            root = PathBuf::from(std::env::var_os("HOME").ok_or("HOME unavailable")?)
                .join("Documents");
            needle = "resume";
        }
        Self::run(root, needle, cancelled)
    }
    fn run(root: PathBuf, needle: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, String> {
        let results = crate::search::find(&root, needle, cancelled)?;
        let base = root.canonicalize().map_err(|_| "Folder unavailable.")?;
        let mut candidates = results
            .paths
            .iter()
            .take(results.file_count)
            .enumerate()
            .filter_map(|(index, p)| {
                let path = base.join(p);
                let meta = path.symlink_metadata().ok()?;
                if !meta.is_file() || path.canonicalize().ok()? != path {
                    return None;
                }
                Some((index, path, meta))
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|(_, _, m)| m.modified().ok());
        let ambiguous = match candidates.as_slice() {
            [.., (_, _, prev), (_, _, last)] => {
                last.modified().is_err() || prev.modified().ok() == last.modified().ok()
            }
            [(_, _, only)] => only.modified().is_err(),
            [] => false,
        };
        Ok(Self {
            generation: NEXT.fetch_add(1, Ordering::Relaxed),
            ambiguous,
            files: candidates,
            base,
            root,
            needle: needle.to_string(),
            selected: None,
            results,
        })
    }
    #[allow(dead_code)]
    pub fn checked_source(&self, index: Option<usize>) -> Result<PathBuf, String> {
        use std::os::unix::fs::MetadataExt;
        let index = index
            .or_else(|| self.subject().map(|(id, _)| id.index))
            .ok_or("Select a file number first.")?;
        let (_, path, m) = self
            .files
            .iter()
            .find(|(i, _, _)| *i == index)
            .ok_or("Select a regular file from the current list.")?;
        let now = path
            .symlink_metadata()
            .map_err(|_| "File unavailable. Search again.")?;
        let id = |m: &std::fs::Metadata| (m.dev(), m.ino(), m.ctime(), m.ctime_nsec(), m.len());
        if !now.is_file() || id(&now) != id(m) || path.canonicalize().ok().as_ref() != Some(path) {
            return Err("File changed. Search again.".into());
        }
        Ok(path.clone())
    }
    pub fn detail(&self, index: usize) -> Option<String> {
        let path = self.base.join(self.results.paths.get(index)?);
        let kind = if index >= self.results.file_count {
            "Folder".into()
        } else {
            path.extension().and_then(|s| s.to_str()).map_or_else(
                || "File".into(),
                |s| format!("{} file", s.to_ascii_uppercase()),
            )
        };
        Some(format!(
            "Result {} · {} · {}\n{}",
            index + 1,
            kind,
            path.parent()?
                .file_name()
                .unwrap_or_default()
                .to_string_lossy(),
            path.display()
        ))
    }
    pub fn display(&self) -> String {
        let r = &self.results;
        let mut text = format!(
            "{} · up to 20 matches, 4 levels, 3000 entries",
            self.root.display()
        );
        if r.limited {
            text.push_str(" · truncated")
        }
        if r.skipped > 0 {
            text.push_str(&format!(" · {} unreadable", r.skipped))
        }
        if r.paths.is_empty() {
            let next = if self.root.ends_with("Documents") {
                "Downloads"
            } else {
                "Documents"
            };
            text.push_str(&format!(
                "\nNo matches in scanned entries. Try ‘search {next} too’."
            ));
        }
        for (i, p) in r.paths.iter().enumerate() {
            if i == r.file_count {
                text.push_str("\nFolders");
            }
            text.push_str(&format!("\n{}. {p}", i + 1))
        }
        text
    }
    fn id(&self, index: usize) -> ResultId {
        ResultId {
            generation: self.generation,
            index,
        }
    }
    pub fn subject(&self) -> Option<(ResultId, &str)> {
        let id = self.selected?;
        (id.generation == self.generation)
            .then_some((id, self.results.paths.get(id.index)?.as_str()))
    }
    pub fn forget(&mut self, id: ResultId) {
        if self.selected == Some(id) {
            self.selected = None;
        }
    }
    fn choose(&mut self, index: usize, open: bool) -> Result<String, String> {
        self.selected = None;
        if open {
            return self.preview(index, false, false);
        }
        let detail = self.detail(index).ok_or("No such search result.")?;
        if index < self.results.file_count {
            self.selected = Some(self.id(index));
        }
        Ok(detail)
    }
    fn describe(&mut self, term: &str, open: bool) -> Result<String, String> {
        let current = self.subject().map(|(id, _)| id.index);
        if matches!(term, "it" | "other") && current.is_none() {
            return Err("Which file? Choose a result number first.".into());
        }
        let mut hits = Vec::new();
        for (i, path) in self
            .results
            .paths
            .iter()
            .take(self.results.file_count)
            .enumerate()
        {
            let name = path.rsplit('/').next().unwrap_or(path);
            let matched = match term {
                "it" => Some(i) == current,
                "other" => Some(i) != current,
                _ => matches_name(name, term),
            };
            if matched {
                hits.push(i);
            }
        }
        match hits.as_slice() {
            [] => Err("No matching file in these results. Try a number from the list.".into()),
            [i] => self.choose(*i, open),
            _ => {
                let mut message = String::from("Which file? Choose a result number.");
                for i in hits {
                    message.push_str(&format!("\n{}. {}", i + 1, self.results.paths[i]));
                }
                Err(message)
            }
        }
    }
    pub fn follow(
        &mut self,
        q: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<Result<String, String>> {
        let lower = q.trim_end_matches(['?', '.', '!']).to_lowercase();
        if matches!(lower.as_str(), "forget file" | "unselect file") {
            if let Some((id, _)) = self.subject() {
                self.forget(id);
            }
            return Some(Ok("File selection cleared.".into()));
        }
        if matches!(
            lower.as_str(),
            "latest"
                | "the latest one"
                | "open the latest one"
                | "open latest"
                | "open the newest one"
                | "summarize the latest one"
        ) {
            self.selected = None;
            return Some(self.latest(lower.starts_with("summarize")));
        }
        if matches!(lower.as_str(), "summarize it" | "summarise it") {
            return Some(
                self.subject()
                    .map(|(id, _)| id.index)
                    .ok_or_else(|| "Choose a file with ‘open number 1’ first.".to_string())
                    .and_then(|i| self.preview(i, true, false)),
            );
        }
        if let Some((open, number)) = numbered(&lower) {
            self.selected = None;
            let Some(index) = number
                .checked_sub(1)
                .filter(|&i| i < self.results.paths.len())
            else {
                return Some(Err(
                    "No such search result. Choose a number from the list.".into()
                ));
            };
            return Some(self.choose(index, open));
        }
        if let Some((open, term)) = reference(&lower) {
            return Some(self.describe(term, open));
        }
        if app_conflict(self, &lower) {
            return Some(Ok("A file matches that name. Use ‘open number 2’ with its result number, or ‘launch’ followed by the app name.".into()));
        }
        let result = if let Some(term) = lower
            .strip_prefix("try ")
            .and_then(|v| v.strip_suffix(" instead"))
        {
            Self::run(self.root.clone(), term, cancelled)
        } else if let Some(folder) = lower
            .strip_prefix("search ")
            .and_then(|v| v.strip_suffix(" too"))
        {
            Self::new(&format!("{} in {folder}", self.needle), cancelled)
        } else if lower == "search again" {
            Self::run(self.root.clone(), &self.needle, cancelled)
        } else {
            return None;
        };
        self.selected = None;
        Some(result.map(|s| {
            *self = s;
            self.display()
        }))
    }
}

fn summary(name: &str, text: &str) -> String {
    format!(
        "Source excerpts · {name}\n{}",
        crate::document::highlights(text)
    )
}

impl Search {
    fn latest(&mut self, summarize: bool) -> Result<String, String> {
        if self.ambiguous
            || self.results.limited
            || self.results.skipped > 0
            || self.files.len() != self.results.file_count
        {
            return Err("Multiple possible latest files. Narrow the search.".into());
        }
        let index = self
            .files
            .last()
            .ok_or("No regular file among these results.")?
            .0;
        self.preview(index, summarize, true)
    }

    fn preview(&mut self, index: usize, summarize: bool, latest: bool) -> Result<String, String> {
        if index >= self.results.file_count {
            return Err("That result is a folder. Choose a file number.".into());
        }
        use std::{
            fs,
            io::Read,
            os::unix::{
                fs::{MetadataExt, OpenOptionsExt},
                io::AsRawFd,
            },
            process::{Command, Stdio},
        };
        let (_, path, meta) = self
            .files
            .iter()
            .find(|(id, _, _)| *id == index)
            .ok_or("File unavailable. Search again.")?;
        if path.canonicalize().ok().as_ref() != Some(path) {
            return Err("Search result changed. Search again.".into());
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "md" | "txt" | "pdf") {
            return Err(
                "This file cannot be previewed. Supported formats are TXT, MD and PDF.".into(),
            );
        }
        if meta.len() > 8 * 1024 * 1024 {
            return Err("File exceeds the 8 MiB preview limit.".into());
        }
        // Linux O_NOFOLLOW and O_NONBLOCK. Validate the opened inode before reading.
        let file = fs::OpenOptions::new()
            .read(true)
            .custom_flags(0x20000 | 0x800)
            .open(path)
            .map_err(|_| "Cannot open this file.")?;
        let opened = file.metadata().map_err(|_| "File unavailable.")?;
        if !opened.is_file()
            || opened.len() != meta.len()
            || (opened.ctime(), opened.ctime_nsec()) != (meta.ctime(), meta.ctime_nsec())
            || opened.modified().ok() != meta.modified().ok()
            || (meta.dev(), meta.ino()) != (opened.dev(), opened.ino())
            || fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd()))
                .ok()
                .as_ref()
                != Some(path)
        {
            return Err("Search result changed. Search again.".into());
        }
        let mut data = Vec::new();
        let pdf = ext == "pdf";
        let limit = crate::document::LIMIT;
        if pdf {
            let mut child = Command::new("/usr/bin/timeout")
                .args([
                    "-k",
                    "1",
                    "4",
                    "/usr/bin/pdftotext",
                    "-f",
                    "1",
                    "-l",
                    "3",
                    "-",
                    "-",
                ])
                .stdin(file)
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| "PDF preview requires timeout and pdftotext.")?;
            let read = child
                .stdout
                .take()
                .unwrap()
                .take(limit as u64 + 1)
                .read_to_end(&mut data);
            if !child.wait().is_ok_and(|s| s.success()) || read.is_err() {
                return Err("PDF extraction failed. Check pdftotext and file readability.".into());
            }
        } else {
            file.take(limit as u64 + 1)
                .read_to_end(&mut data)
                .map_err(|_| "Could not read file.")?;
        }
        if data.len() > limit {
            return Err("Extracted text exceeds 1 MiB.".into());
        }
        let text = String::from_utf8(data).map_err(|_| "Expected UTF-8 text.")?;
        let text = crate::clean(&text);
        if text.trim().is_empty() {
            return Err("No readable text found.".into());
        }
        let name = format!(
            "{}{}",
            path.display(),
            if pdf {
                " · first 3 PDF pages only"
            } else {
                ""
            }
        );
        let label = if latest {
            "latest modified file among displayed results".into()
        } else {
            format!("result {}", index + 1)
        };
        let answer = if summarize {
            summary(&name, &text)
        } else {
            let end = text.floor_char_boundary(1200);
            format!(
                "Preview · {label} · {name}\n{}{}",
                &text[..end],
                if end < text.len() { "…" } else { "" }
            )
        };
        self.selected = Some(self.id(index));
        Ok(answer)
    }
}

fn matches_name(name: &str, term: &str) -> bool {
    let lower = name.to_lowercase();
    let split = |c: char| !c.is_alphanumeric();
    let mut words = term.split(split).filter(|w| !w.is_empty()).peekable();
    words.peek().is_some() && words.all(|word| lower.split(split).any(|part| part == word))
}

fn reference(key: &str) -> Option<(bool, &str)> {
    let (open, body) = if let Some(rest) = key.strip_prefix("open ") {
        (true, rest)
    } else {
        (false, key.strip_prefix("show ").unwrap_or(key))
    };
    let body = body.strip_prefix("the ").unwrap_or(body);
    if matches!(body, "it" | "that file" | "this file") {
        return Some((open, "it"));
    }
    let term = body
        .strip_suffix(" one")
        .or_else(|| body.strip_prefix("that "))
        .or_else(|| matches!(body, "pdf" | "txt" | "md").then_some(body))?;
    if term.is_empty() || term.contains(['/', '\\']) {
        return None;
    }
    Some((open, term))
}

// Only complete references are consumed here. Leave named applications to the launcher.
fn numbered(key: &str) -> Option<(bool, usize)> {
    let key = key
        .strip_prefix("no, ")
        .or_else(|| key.strip_prefix("no "))
        .unwrap_or(key);
    let key = key.strip_suffix(" instead").unwrap_or(key);
    let (verb, rest) = match key.split_once(' ') {
        Some((v @ ("show" | "open"), r)) => (v, r),
        _ => ("show", key),
    };

    let rest = rest.trim().strip_prefix("the ").unwrap_or(rest.trim());
    let rest = rest
        .strip_prefix("number ")
        .or_else(|| rest.strip_prefix("result "))
        .unwrap_or(rest)
        .trim();
    let value = rest.strip_prefix('#').unwrap_or(rest).trim();
    let number = if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) {
        value.parse().unwrap_or(0)
    } else {
        let ordinal = value.strip_suffix(" one").unwrap_or(value);
        [
            "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
            "tenth",
        ]
        .iter()
        .position(|&word| word == ordinal)?
            + 1
    };
    Some((verb == "open", number))
}

pub fn direct(q: &str) -> bool {
    matches!(
        q.trim_end_matches('?').to_lowercase().as_str(),
        "open my latest resume" | "open my latest résumé" | "open my latest cv"
    )
}
fn app_conflict(s: &Search, key: &str) -> bool {
    key.strip_prefix("open ").is_some_and(|term| {
        s.results
            .paths
            .iter()
            .take(s.results.file_count)
            .any(|path| matches_name(path.rsplit('/').next().unwrap_or(path), term))
    })
}
pub fn handles(q: &str, search: Option<&Search>) -> bool {
    let active = search.is_some();
    if direct(q) {
        return true;
    }
    if matches!(
        crate::tools::parse(q, None),
        Some(crate::tools::Tool::Find(_))
    ) {
        return true;
    }
    let key = q.trim_end_matches(['?', '.', '!']).to_lowercase();
    let explicit = key.starts_with("open ") || key.starts_with("show ");
    if search.is_some_and(|s| app_conflict(s, &key)) {
        return true;
    }
    if active
        && (reference(&key).is_some()
            || matches!(
                key.as_str(),
                "latest" | "the latest one" | "forget file" | "unselect file"
            ))
    {
        return true;
    }
    if explicit && key.ends_with(" one") && reference(&key).is_some() {
        return true;
    }
    matches!(
        key.as_str(),
        "summarize it"
            | "summarise it"
            | "open the latest one"
            | "open latest"
            | "open the newest one"
            | "summarize the latest one"
            | "search again"
    ) || (active || explicit) && numbered(&key).is_some()
        || key.starts_with("try ") && key.ends_with(" instead")
        || key.starts_with("search ") && key.ends_with(" too")
}

pub fn turn(state: &mut Option<Search>, q: &str, cancelled: &dyn Fn() -> bool) -> String {
    if direct(q) {
        *state = None;
        let mut s = match Search::new("my resume", cancelled) {
            Ok(v) => v,
            Err(e) => return e,
        };
        let result = if s.results.limited || s.results.skipped > 0 || s.ambiguous {
            format!(
                "Cannot identify a unique latest file. Narrow the search.\n{}",
                s.display()
            )
        } else {
            s.latest(false).unwrap_or_else(|e| e)
        };
        *state = Some(s);
        return result;
    }
    if let Some(crate::tools::Tool::Find(term)) = crate::tools::parse(q, None) {
        *state = None;
        return match Search::new(term, cancelled) {
            Ok(s) => {
                let out = s.display();
                *state = Some(s);
                out
            }
            Err(e) => e,
        };
    }
    match state.as_mut().and_then(|s| s.follow(q, cancelled)) {
        Some(Ok(v) | Err(v)) => v,
        None => "Which search? Start with ‘find my resume’.".into(),
    }
}

#[cfg(test)]
mod context_tests {
    use super::*;
    #[test]
    fn visible_references_stale_ids_and_replacements() {
        let root = std::env::temp_dir().join(format!("ask-refs-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        for name in ["Python-resume.txt", "Python_resume.md", "Rust-resume.txt"] {
            std::fs::write(root.join(name), name).unwrap();
        }
        let fresh = || Search::run(root.clone(), "resume", &|| false).unwrap();
        let mut s = fresh();
        let ambiguous = s
            .follow("open the Python one", &|| false)
            .unwrap()
            .unwrap_err();
        assert!(ambiguous.contains("Python-resume.txt") && ambiguous.contains("Python_resume.md"));
        assert!(
            s.follow("open the missing one", &|| false)
                .unwrap()
                .is_err()
        );
        s.follow("second", &|| false).unwrap().unwrap();
        let old = s.subject().unwrap().0;
        s = fresh();
        s.follow("second", &|| false).unwrap().unwrap();
        s.forget(old);
        let (id, name) = s.subject().unwrap();
        assert_ne!(id, old);
        let path = root.join(name);
        std::fs::rename(&path, root.join("renamed")).unwrap();
        assert!(s.follow("open it", &|| false).unwrap().is_err());
        std::fs::write(&path, "replacement").unwrap();
        assert!(s.follow("summarize it", &|| false).unwrap().is_err());
        s.forget(id);
        assert!(s.subject().is_none());
        std::fs::remove_dir_all(root).unwrap();
    }
}
