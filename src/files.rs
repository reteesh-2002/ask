use std::path::PathBuf;
pub struct Search {
    root: PathBuf,
    needle: String,
    ambiguous: bool,
    latest_file: Option<(PathBuf, std::fs::Metadata)>,
    selected: Option<(String, String)>,
    results: crate::search::Results,
}
impl Search {
    pub fn new(query: &str) -> Result<Self, String> {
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
        Self::run(root, needle)
    }
    fn run(root: PathBuf, needle: &str) -> Result<Self, String> {
        let results = crate::search::find(&root, needle)?;
        let base = root.canonicalize().map_err(|_| "Folder unavailable.")?;
        let mut candidates = results
            .paths
            .iter()
            .filter_map(|p| {
                let path = base.join(p);
                let meta = path.symlink_metadata().ok()?;
                if !meta.is_file() || path.canonicalize().ok()? != path {
                    return None;
                }
                Some((path, meta))
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|(_, m)| m.modified().ok());
        let latest_file = candidates.pop();
        let ambiguous = latest_file.as_ref().is_some_and(|(_, m)| {
            m.modified().is_err()
                || candidates
                    .last()
                    .is_some_and(|(_, other)| m.modified().ok() == other.modified().ok())
        });
        Ok(Self {
            ambiguous,
            latest_file,
            root,
            needle: needle.to_string(),
            selected: None,
            results,
        })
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
            text.push_str(
                "\nNo matches in scanned entries. Try another folder with ‘search Documents too’.",
            );
        }
        for (i, p) in r.paths.iter().enumerate() {
            text.push_str(&format!("\n{}. {p}", i + 1))
        }
        text
    }
    pub fn follow(&mut self, q: &str) -> Option<Result<String, String>> {
        let lower = q.trim_end_matches('?').to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "open the latest one"
                | "open latest"
                | "open the newest one"
                | "summarize the latest one"
        ) {
            self.selected = None;
            return Some(self.latest(lower.starts_with("summarize")));
        }
        if matches!(lower.as_str(), "summarize it" | "summarise it") {
            return Some(
                self.selected
                    .as_ref()
                    .map(|(name, text)| summary(name, text))
                    .ok_or_else(|| "Choose a file with ‘open the latest one’ first.".into()),
            );
        }
        if let Some(n) = lower
            .strip_prefix("show ")
            .map(|s| s.strip_prefix("the ").unwrap_or(s))
        {
            self.selected = None;
            let i = match n {
                "first" | "first one" => 1,
                "second" | "second one" => 2,
                "third" | "third one" => 3,
                _ => n.parse::<usize>().ok()?,
            };
            return Some(
                self.results
                    .paths
                    .get(i.checked_sub(1)?)
                    .map(|p| format!("Result {i} · {}", self.root.join(p).display()))
                    .ok_or_else(|| "No such search result.".into()),
            );
        }
        let result = if let Some(term) = lower
            .strip_prefix("try ")
            .and_then(|v| v.strip_suffix(" instead"))
        {
            Self::run(self.root.clone(), term)
        } else if let Some(folder) = lower
            .strip_prefix("search ")
            .and_then(|v| v.strip_suffix(" too"))
        {
            Self::new(&format!("{} in {folder}", self.needle))
        } else if lower == "search again" {
            Self::run(self.root.clone(), &self.needle)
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
        if self.ambiguous {
            return Err("Multiple possible latest files. Narrow the search.".into());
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
        let (path, meta) = self
            .latest_file
            .as_ref()
            .ok_or("No regular file among these results.")?;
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
                "Latest file cannot be previewed. Supported formats are TXT, MD and PDF.".into(),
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
        let answer = if summarize {
            summary(&name, &text)
        } else {
            let end = text.floor_char_boundary(1200);
            format!(
                "Preview · latest modified file among displayed results · {name}\n{}{}",
                &text[..end],
                if end < text.len() { "…" } else { "" }
            )
        };
        self.selected = Some((name, text));
        Ok(answer)
    }
}

pub fn direct(q: &str) -> bool {
    matches!(
        q.trim_end_matches('?').to_lowercase().as_str(),
        "open my latest resume" | "open my latest résumé" | "open my latest cv"
    )
}
pub fn handles(q: &str) -> bool {
    if direct(q) {
        return true;
    }
    if matches!(
        crate::tools::parse(q, None),
        Some(crate::tools::Tool::Find(_))
    ) {
        return true;
    }
    let key = q.trim_end_matches('?').to_ascii_lowercase();
    let n = key
        .strip_prefix("show ")
        .map(|s| s.strip_prefix("the ").unwrap_or(s));
    matches!(
        key.as_str(),
        "summarize it"
            | "summarise it"
            | "open the latest one"
            | "open latest"
            | "open the newest one"
            | "summarize the latest one"
            | "search again"
    ) || n.is_some_and(|v| {
        matches!(
            v,
            "first" | "first one" | "second" | "second one" | "third" | "third one"
        ) || v.parse::<usize>().is_ok()
    }) || key.starts_with("try ") && key.ends_with(" instead")
        || key.starts_with("search ") && key.ends_with(" too")
}

pub fn turn(state: &mut Option<Search>, q: &str) -> String {
    if direct(q) {
        *state = None;
        let mut s = match Search::new("my resume") {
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
        return match Search::new(term) {
            Ok(s) => {
                let out = s.display();
                *state = Some(s);
                out
            }
            Err(e) => e,
        };
    }
    match state.as_mut().and_then(|s| s.follow(q)) {
        Some(Ok(v) | Err(v)) => v,
        None => "Which search? Start with ‘find my resume’.".into(),
    }
}
