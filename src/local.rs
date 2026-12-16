use std::{
    io::{BufRead, IsTerminal},
    path::PathBuf,
};
pub enum Tool<'a> {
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
    pub fn run(
        &self,
        preview: bool,
        input: &mut (impl BufRead + IsTerminal),
    ) -> Result<String, String> {
        let (key, value) = match self {
            Self::Find(v) => ("find", *v),
            Self::App(v) => ("application", *v),
            Self::Open(v) => ("open", *v),
            Self::Memory | Self::Raw => ("process memory", ""),
            Self::LastError => ("error help", ""),
        };
        if preview {
            return Ok(serde_json::json!({"local":key,"query":value}).to_string());
        }
        match self {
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
            Self::Find(query) => find(query),
        }
    }
}

fn find(query: &str) -> Result<String, String> {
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
    let matches = crate::search::find(&root, needle)?;
    let results = if matches.is_empty() {
        "No matches in the scanned entries."
    } else {
        &matches
    };
    Ok(format!(
        "{} · up to 20 matches, 4 levels, 3000 entries\n{results}",
        root.display()
    ))
}
