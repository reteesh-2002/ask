use crate::{clean, stream, workflow};
use serde_json::Value;
use std::{
    fs::{DirBuilder, File, OpenOptions},
    io::{BufRead, IsTerminal, Write},
    os::unix::{
        fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
        io::AsRawFd,
    },
    path::{Path, PathBuf},
};
const HELP: &str = "Use /project NAME DESCRIPTION to preview a new HTML project in ~/Downloads.";
pub fn parse(q: &str) -> Option<Result<(&str, &str), String>> {
    let lower = q.to_ascii_lowercase();
    let pair = if lower == "/project" {
        None
    } else if lower.starts_with("/project ") {
        q[9..].trim().split_once(' ')
    } else {
        let prefix = [
            "create a new folder in download folder named ",
            "create a new folder in downloads named ",
            "create a folder in downloads named ",
            "create a new folder in downloads called ",
        ]
        .into_iter()
        .find(|p| lower.starts_with(*p))?;
        let rest = &q[prefix.len()..];
        let l = rest.to_ascii_lowercase();
        [" in that ", " and ", " then "]
            .into_iter()
            .filter_map(|sep| l.find(sep).map(|i| (i, sep.len())))
            .min()
            .map(|(i, n)| (&rest[..i], &rest[i + n..]))
    };
    let Some((name, task)) = pair else {
        return Some(Err(HELP.into()));
    };
    let (name, task) = (name.trim(), task.trim());
    if name.is_empty()
        || name.len() > 64
        || name.starts_with(['.', '-'])
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
        || task.is_empty()
        || task.len() > 1200
    {
        return Some(Err(format!(
            "{HELP} Use letters, digits, underscores or hyphens in the folder name."
        )));
    }
    Some(Ok((name, task)))
}
fn directory(path: &Path) -> Result<File, String> {
    OpenOptions::new()
        .read(true)
        .custom_flags(0x10000 | 0x20000)
        .open(path)
        .map_err(|e| format!("Cannot open real directory {} ({e})", path.display()))
}
fn pinned(f: &File) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", f.as_raw_fd()))
}
fn check_html(raw: &str, game: bool) -> Result<&str, String> {
    let html = workflow::source(raw)?.trim();
    let s = html.to_ascii_lowercase();
    if !(s.starts_with("<!doctype html") || s.starts_with("<html"))
        || !s.ends_with("</html>")
        || !s.contains("<body")
        || !s.contains("</body>")
        || [
            "todo:",
            "not implemented",
            "placeholder for",
            "implement the game logic",
            "<think>",
            "<script src=",
        ]
        .iter()
        .any(|p| s.contains(p))
    {
        return Err("Expected complete single-file HTML. No folder or file saved.".into());
    }
    if game
        && (!s.contains("<script")
            || !s.contains("</script>")
            || ![
                "keydown",
                "keyup",
                "pointer",
                "click",
                "touchstart",
                "oninput",
            ]
            .iter()
            .any(|p| s.contains(p)))
    {
        return Err("Missing game script or input controls. Nothing saved.".into());
    }
    Ok(html)
}
pub fn run(
    name: &str,
    task: &str,
    base: &Value,
    input: &mut (impl BufRead + IsTerminal),
) -> Result<(), String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or("Missing absolute HOME")?;
    let downloads = home.join("Downloads");
    let dir = directory(&downloads)?;
    let folder = pinned(&dir).join(name);
    let target = downloads.join(name).join("index.html");
    if folder.symlink_metadata().is_ok() {
        return Err("That Downloads folder already exists. Choose a new project name.".into());
    }
    let task = if task.to_ascii_lowercase().contains("tetris") {
        println!("I can offer an original falling-block game instead of recreating Tetris.");
        "Create an original arcade game where you steer a basket to catch falling colored blocks while avoiding hazards. Use arrow keys, a score and restart."
    } else {
        task
    };
    println!(
        "Proposed file · {}\n{}",
        clean(&target.to_string_lossy()),
        clean(task)
    );
    let mut body = base.clone();
    workflow::prepare(&mut body, task, "", Some("index.html"));
    crate::route(&mut body, true, false)?;
    let answer = stream::generate(&body, stream::Output::Code)?;
    let html = check_html(&answer, task.to_ascii_lowercase().contains("game"))?;
    println!("Untrusted HTML preview · functionality unverified\n{html}");
    if !input.is_terminal() || !std::io::stdout().is_terminal() || !std::io::stderr().is_terminal()
    {
        println!("Preview only. Interactive confirmation required. Nothing saved.");
        return Ok(());
    }
    eprint!("Create {}? [y/N] ", clean(&target.to_string_lossy()));
    let mut reply = String::new();
    input.read_line(&mut reply).map_err(|e| e.to_string())?;
    if !matches!(reply.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
        println!("Cancelled. Nothing saved.");
        return Ok(());
    }
    let current = directory(&downloads)?
        .metadata()
        .map_err(|e| e.to_string())?;
    let prior = dir.metadata().map_err(|e| e.to_string())?;
    if (prior.dev(), prior.ino()) != (current.dev(), current.ino()) {
        return Err("Downloads changed. Cancelled.".into());
    }
    DirBuilder::new()
        .mode(0o700)
        .create(&folder)
        .map_err(|e| format!("Cannot create new folder ({e})"))?;
    let out = directory(&folder)?;
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(pinned(&out).join("index.html"))
        .map_err(|e| format!("Folder created but file creation failed ({e})"))?;
    writeln!(file, "{html}")
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("Incomplete write. Check {} ({e})", target.display()))?;
    println!("Saved {} · not executed", clean(&target.to_string_lossy()));
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn rejects_stubs() {
        for s in [
            "import os",
            "<html><body>placeholder for game</body></html>",
            "<html><body>Game</body></html>",
        ] {
            assert!(super::check_html(s, true).is_err());
        }
    }
    #[test]
    fn parses_project_inputs() {
        assert_eq!(
            super::parse("/project 1 create a puzzle game"),
            Some(Ok(("1", "create a puzzle game")))
        );
        assert_eq!(
            super::parse(
                "create a new folder in download folder named 1 in that create a puzzle game"
            ),
            Some(Ok(("1", "create a puzzle game")))
        );
    }

    #[test]
    fn rejects_traversal_and_ignores_unrelated_chat() {
        assert!(matches!(
            super::parse("/project ../escape test"),
            Some(Err(_))
        ));
        assert!(matches!(
            super::parse("create a new folder in download folder named ../escape in that test"),
            Some(Err(_))
        ));
        assert_eq!(super::parse("how is the weather today"), None);
    }
}
