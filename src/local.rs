pub use crate::{
    files::Search,
    tools::{Tool, parse},
};
use std::io::{BufRead, IsTerminal};
impl Tool<'_> {
    pub fn preview(&self) -> String {
        let (key, value) = match self {
            Self::Weather => ("weather unavailable", ""),
            Self::FileQuestion => ("clarify files", ""),
            Self::Find(v) => ("find", *v),
            Self::App(v) => ("application", *v),
            Self::Open(v) => ("open", *v),
            Self::Explain | Self::Clarify | Self::Memory | Self::Raw => ("process memory", ""),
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
            Self::FileQuestion => Ok(
                "Do you want to find a file? Try ‘find my resume in Documents’. No files changed."
                    .into(),
            ),
            Self::Clarify => Ok("Which resource do you mean? Try ‘what’s using my RAM?’".into()),
            Self::Explain => Ok(format!(
                "Fresh sample · grouped by process name. Multiple windows and helper processes can add up. Shared pages can appear more than once. A single reading cannot explain the cause or prove a leak.\n{}",
                crate::memory::report(crate::memory::View::Grouped)
            )),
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
            Self::Find(query) => Search::new(query, &|| false).map(|s| s.display()),
        }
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

pub fn folder(
    name: &str,
    preview: bool,
    input: &mut (impl BufRead + IsTerminal),
) -> Result<String, String> {
    use std::time::Instant;
    let root = crate::actions::downloads()?;
    if preview {
        return Ok(
            serde_json::json!({"local":"create folder","path":root.join(name),"approval":true})
                .to_string(),
        );
    }
    let mut action = crate::actions::Pending::new(&root, name, Instant::now())?;
    if !input.is_terminal() || !std::io::stderr().is_terminal() {
        return Ok(format!(
            "Preview only · {} · interactive approval required.",
            action.path()
        ));
    }
    eprint!("Create {}? [y/N] (30s) ", action.path());
    let mut line = String::new();
    input.read_line(&mut line).map_err(|e| e.to_string())?;
    action.resolve(line.trim() == "y", Instant::now())
}
