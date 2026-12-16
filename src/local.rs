use std::{
    io::{BufRead, IsTerminal},
    path::PathBuf,
};
pub enum Tool<'a> {
    Weather,
    Find(&'a str),
    App(&'a str),
    Open(&'a str),
    Memory,
    Raw,
    LastError,
}
pub fn parse<'a>(q: &'a str, previous: Option<&'a str>) -> Option<Tool<'a>> {
    let text = q.trim().strip_prefix('/').unwrap_or(q.trim());
    let lower = text.trim_end_matches('?').to_ascii_lowercase();
    if [
        "weather",
        "wather",
        "find me current weather",
        "find me the weather",
        "what is the weather",
        "what's the weather",
        "what is weather",
        "what is wather",
        "current weather",
        "show me the weather",
    ]
    .iter()
    .any(|prefix| {
        lower.strip_prefix(prefix).is_some_and(|tail| {
            tail.is_empty()
                || tail.starts_with(" in ")
                || tail.starts_with(" for ")
                || matches!(tail, " now" | " today" | " right now")
        })
    }) {
        return Some(Tool::Weather);
    }
    match lower.as_str() {
        "topmem raw" => return Some(Tool::Raw),
        "topmem"
        | "what is consuming my ram"
        | "what's consuming my ram"
        | "what is using my ram"
        | "what's using my ram"
        | "what is using the most memory"
        | "top memory processes" => return Some(Tool::Memory),
        "why did my last command fail" | "why did my previous command fail" => {
            return Some(Tool::LastError);
        }
        _ => {}
    }
    if let Some(name) = lower
        .strip_prefix("is ")
        .and_then(|v| v.strip_suffix(" installed"))
        && name.contains(' ')
    {
        let original = text.trim_end_matches('?');
        return Some(Tool::App(&original[3..original.len() - " installed".len()]));
    }
    let (verb, arg) = text.split_once(' ')?;
    let arg = arg.trim();
    match verb.to_ascii_lowercase().as_str() {
        "find" if !arg.starts_with('-') && !arg.contains('/') => Some(Tool::Find(arg)),
        "app" => Some(Tool::App(arg)),
        "open" | "launch" => Some(Tool::Open(if arg.eq_ignore_ascii_case("it") {
            previous.unwrap_or("")
        } else {
            arg
        })),
        _ => None,
    }
}
impl Tool<'_> {
    pub fn preview(&self) -> String {
        let (key, value) = match self {
            Self::Weather => ("weather unavailable", ""),
            Self::Find(v) => ("find", *v),
            Self::App(v) => ("application", *v),
            Self::Open(v) => ("open", *v),
            Self::Memory | Self::Raw => ("process memory", ""),
            Self::LastError => ("error help", ""),
        };
        serde_json::json!({"local":key,"query":value}).to_string()
    }
    pub fn run(
        &self,
        preview: bool,
        input: &mut (impl BufRead + IsTerminal),
    ) -> Result<String, String> {
        if preview {
            return Ok(self.preview());
        }
        match self {
            Self::Weather => {
                Ok("I can’t check live weather here. No weather provider is connected.".into())
            }
            Self::Memory => Ok(crate::memory::report(crate::memory::View::Grouped)),
            Self::Raw => Ok(crate::memory::report(crate::memory::View::Raw)),
            Self::LastError => Ok(concat!(
                "I cannot see previous shell output. Paste the error without secrets, ",
                "or pipe captured output into ask --fix."
            )
            .into()),
            Self::App(name) => Ok(crate::apps::info(name)
                .unwrap_or_else(|| format!("No matching desktop application for {name}."))),
            Self::Open("") => Ok("Which application? Use /open NAME.".into()),
            Self::Open(name) => crate::apps::open(name, input),
            Self::Find(query) => Search::new(query).map(|s| s.display()),
        }
    }
}

pub struct Search {
    root: PathBuf,
    needle: String,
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
        Self::run(root, needle)
    }
    fn run(root: PathBuf, needle: &str) -> Result<Self, String> {
        let results = crate::search::find(&root, needle)?;
        Ok(Self {
            root,
            needle: needle.to_string(),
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
        if let Some(n) = lower
            .strip_prefix("show ")
            .map(|s| s.strip_prefix("the ").unwrap_or(s))
        {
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
        Some(result.map(|s| {
            *self = s;
            self.display()
        }))
    }
}

#[test]
fn weather_is_not_a_filename_or_a_model_guess() {
    for q in ["find me current weather in chennai", "what is wather now"] {
        assert!(matches!(parse(q, None), Some(Tool::Weather)));
    }
    assert!(matches!(
        parse("find weather.csv", None),
        Some(Tool::Find(_))
    ));
}
