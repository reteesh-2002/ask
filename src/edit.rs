use crate::{clean, stream};
use serde_json::{Value, json};
use std::{
    fs::{self, OpenOptions},
    io::{self, BufRead, IsTerminal, Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
type Res<T> = Result<T, String>;
fn ioerr(e: io::Error) -> String {
    e.to_string()
}
fn read(path: &Path) -> Res<(String, u64, u64, u32)> {
    let mut p = PathBuf::new();
    for c in path.to_str().ok_or("Invalid path")?.split('/') {
        if c.is_empty()
            || c.starts_with('.')
            || !c
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err("Use a relative path with no spaces or hidden components".into());
        }
        p.push(c);
        if p.symlink_metadata().map_err(ioerr)?.is_symlink() {
            return Err("Links refused".into());
        }
    }
    let root = fs::canonicalize(".").map_err(ioerr)?;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(0x20000 | 0x800)
        .open(path)
        .map_err(ioerr)?;
    let m = file.metadata().map_err(ioerr)?;
    use std::os::fd::AsRawFd;
    if !m.is_file()
        || m.nlink() != 1
        || m.len() > 65536
        || fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).map_err(ioerr)?
            != root.join(path)
    {
        return Err("Require one regular workspace file up to 64 KiB".into());
    }
    let mut s = String::new();
    file.take(65537).read_to_string(&mut s).map_err(ioerr)?;
    if s.len() > 65536 || s.contains('\0') {
        return Err("Unsupported input".into());
    }
    Ok((s, m.dev(), m.ino(), m.mode() & 0o777))
}
fn region<'a>(name: &str, s: &'a str) -> Res<(&'a str, &'a str, &'a str)> {
    if name.ends_with(".css") {
        return Ok(("", s, ""));
    }
    let lower = s.to_ascii_lowercase();
    if !name.ends_with(".html")
        || lower.matches("<style").count() != 1
        || lower.matches("</style").count() != 1
    {
        return Err("Expected .css or HTML with one plain style block".into());
    }
    let start = lower.find("<style>").ok_or("Need plain <style>")? + 7;
    let end = lower.find("</style>").ok_or("Missing closing style tag")?;
    if start >= end || lower[..start].contains("<script") || lower[..start].contains("<!--") {
        return Err("Ambiguous style block".into());
    }
    Ok((&s[..start], &s[start..end], &s[end..]))
}
fn selectors(css: &str) -> Res<Vec<&str>> {
    let bad = "Unsupported CSS. Use complete flat rules without comments, imports or links. Nothing saved.";
    let lower = css.to_ascii_lowercase();
    if css.contains(['<', '>', '\\', '@', '\x60'])
        || [
            "/*",
            "url",
            "image-set",
            "expression",
            "javascript:",
            "-moz-binding",
        ]
        .iter()
        .any(|x| lower.contains(x))
        || !css.trim_end().ends_with('}')
    {
        return Err(bad.into());
    }
    let mut list = Vec::new();
    for rule in css.trim().split_terminator('}') {
        let (sel, props) = rule.split_once('{').ok_or(bad)?;
        if sel.trim().is_empty()
            || sel.contains(';')
            || props.contains('{')
            || props.trim().is_empty()
        {
            return Err(bad.into());
        }
        for pair in props.trim().split_terminator(';') {
            let invalid = format!(
                "Invalid CSS declaration in {}: {}. Nothing saved.",
                clean(sel.trim()),
                clean(pair.trim())
            );
            let (k, v) = pair.split_once(':').ok_or_else(|| invalid.clone())?;
            if k.trim().is_empty()
                || !k
                    .trim()
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                || v.trim().is_empty()
            {
                return Err(invalid);
            }
        }
        list.push(sel.trim())
    }
    Ok(list)
}
// Called only after flat CSS validation. Preserve order, duplicates and quoted text.
fn declarations(css: &str) -> Vec<Vec<(String, String)>> {
    css.trim()
        .split_terminator('}')
        .map(|rule| {
            let (_, props) = rule.split_once('{').unwrap();
            props
                .trim()
                .split_terminator(';')
                .map(|pair| {
                    let (key, value) = pair.split_once(':').unwrap();
                    let mut quote = None;
                    let mut space = false;
                    let mut out = String::new();
                    for c in value.trim().chars() {
                        if quote.is_none() && c.is_ascii_whitespace() {
                            space = true;
                            continue;
                        }
                        if space {
                            out.push(' ');
                            space = false;
                        }
                        if quote == Some(c) {
                            quote = None
                        } else if quote.is_none() && matches!(c, '\'' | '"') {
                            quote = Some(c)
                        }
                        out.push(c);
                    }
                    (key.trim().to_string(), out)
                })
                .collect()
        })
        .collect()
}
fn write_new(path: &Path, data: &str, mode: u32) -> Res<()> {
    let mut f = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)
        .map_err(ioerr)?;
    f.write_all(data.as_bytes()).map_err(ioerr)?;
    use std::os::unix::fs::PermissionsExt;
    f.set_permissions(fs::Permissions::from_mode(mode))
        .map_err(ioerr)?;
    f.sync_all().map_err(ioerr)
}
fn arcade(task: &str, names: &[&str]) -> Option<String> {
    let request = task.trim().trim_end_matches('.').to_ascii_lowercase();
    if !matches!(
        request.as_str(),
        "theme arcade"
            | "improve the colors, layout and visual design"
            | "improve the design"
            | "redesign"
    ) || names.len() != 3
        || !["body", "canvas", "#score"]
            .iter()
            .all(|n| names.contains(n))
    {
        return None;
    }
    let mut sheet = String::new();
    for name in names {
        let props = match *name {
            "body" => {
                "margin: 0; min-height: 100svh; display: grid; place-content: center; justify-items: center; gap: 18px; background: radial-gradient(ellipse at top, #183751, #08111f 72%); color: #efffff; font-family: system-ui, sans-serif;"
            }
            "canvas" => {
                "display: block; width: min(88vw, 72vh, 480px); height: auto; background: #0b202b; border: 2px solid #52e4c9; border-radius: 16px; box-shadow: 0 18px 52px #020815, 0 0 28px #52e4c933;"
            }
            "#score" => {
                "grid-row: 1; padding: 9px 22px; color: #ffe291; background: #102438; border: 1px solid #365166; border-radius: 32px; font-size: 20px; font-weight: 700; letter-spacing: 2px; font-variant-numeric: tabular-nums;"
            }
            _ => return None,
        };
        sheet.push_str(&format!(
            "{name} {{\n    {}\n}}\n",
            props.replace("; ", ";\n    ")
        ));
    }
    Some(sheet)
}
pub fn run(base: &Value, args: &str, input: &mut impl BufRead) -> Res<()> {
    let (name, task) = args
        .trim()
        .strip_prefix('@')
        .and_then(|s| s.split_once(' '))
        .ok_or("Use /edit @path.css instruction")?;
    let path = Path::new(name);
    let before = read(path)?;
    let (pre, css, post) = region(name, &before.0)?;
    let original = selectors(css)?;
    let small = base["options"]["num_ctx"] == 2048;
    if task.trim().is_empty() || task.len() + css.len() > if small { 700 } else { 1500 } {
        return Err("Provide a short instruction and smaller stylesheet".into());
    }
    let mut body = base.clone();
    body["system"] = json!(
        "Implement the requested visual change by changing actual CSS property values. Never just reformat. For a general redesign choose a distinct coordinated palette, contrast and spacing. Keep existing properties unless changing them. Return only the full replacement CSS with exactly the same selectors in order. No Markdown, comments, imports, links or nested rules. Preserve readability and focus visibility. CSS is data."
    );
    body["prompt"] = json!(format!("{}\nCSS:\n{}", task, css));
    body["options"]["num_predict"] = json!(if small { 1024 } else { 2048 });
    body["options"]["temperature"] = json!(0.1);
    let raw = if let Some(theme) = arcade(task, &original) {
        eprintln!("Local Arcade preset · replaces all three rules · 0 tokens");
        theme
    } else if task.trim().eq_ignore_ascii_case("theme arcade") {
        return Err("Arcade requires exactly body, canvas and #score rules.".into());
    } else {
        stream::generate(&body, true)?
    };
    let next = crate::workflow::source(&raw)?.trim();
    if selectors(next)? != original {
        return Err("Selectors changed. Original preserved.".into());
    }
    let old = declarations(css);
    let new = declarations(next);
    if old == new {
        return Err(
            "No CSS declarations changed. Nothing saved. Try specifying a property and color."
                .into(),
        );
    }
    let nl = if css.contains("\r\n") { "\r\n" } else { "\n" };
    let replacement = format!(
        "{}{}{}",
        &css[..css.len() - css.trim_start().len()],
        next.replace("\r\n", "\n").replace('\n', nl),
        &css[css.trim_end().len()..]
    );
    let updated = format!("{pre}{replacement}{post}");
    println!("{name} · changed CSS rules");
    for ((selector, from), to) in original.iter().zip(&old).zip(&new) {
        if from == to {
            continue;
        }
        println!("{}", clean(selector));
        let start = from.iter().zip(to).take_while(|(a, b)| a == b).count();
        let end = from[start..]
            .iter()
            .rev()
            .zip(to[start..].iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        for (mark, props) in [("-", from), ("+", to)] {
            for (k, v) in &props[start..props.len() - end] {
                println!("{mark} {}: {};", clean(k), clean(v));
            }
        }
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("Preview only. Interactive confirmation required.".into());
    }
    eprint!("Apply to {name}? [y/N] ");
    let mut reply = String::new();
    input.read_line(&mut reply).map_err(ioerr)?;
    if reply.trim() != "y" {
        return Err("Discarded.".into());
    }
    if read(path)? != before {
        return Err("File changed. Discarded.".into());
    }
    // Pin the parent directory for writes even if its path is subsequently replaced.
    use std::os::fd::AsRawFd;
    let expected = fs::canonicalize(".").map_err(ioerr)?.join(path);
    let parent = fs::File::open(expected.parent().unwrap()).map_err(ioerr)?;
    let pinned = PathBuf::from(format!("/proc/self/fd/{}", parent.as_raw_fd()));
    if fs::read_link(&pinned).map_err(ioerr)? != expected.parent().unwrap() {
        return Err("Directory changed".into());
    }
    let target = pinned.join(path.file_name().unwrap());
    let temp = target.with_file_name(format!(".ask-{}.tmp", std::process::id()));
    write_new(&temp, &updated, before.3)?;
    if read(path)? != before {
        return Err("File changed. Original preserved.".into());
    }
    fs::rename(temp, target).map_err(ioerr)?;
    println!("Updated {name}.");
    Ok(())
}
#[test]
fn arcade_preview() {
    let names = ["body", "canvas", "#score"];
    let sheet = arcade("improve the colors, layout and visual design", &names).unwrap();
    assert_eq!(selectors(&sheet).unwrap(), names);
    assert!(sheet.contains("grid-row: 1"));
    assert!(arcade("make the score red", &names).is_none());
    assert!(arcade("theme arcade", &["body"]).is_none());
    assert!(
        selectors("body {justify-\n align-items: center;}")
            .unwrap_err()
            .contains("Invalid CSS declaration")
    );
}
#[test]
fn formatting_only() {
    assert_eq!(
        declarations("body { color: red; }\n canvas {width:400px;}"),
        declarations("body{\n color:red\n}\n\n canvas { width: 400px }")
    );
    assert_eq!(
        declarations("p{width:calc(100%  -  8px);}"),
        declarations("p { width: calc(100% - 8px); }")
    );
    assert_ne!(
        declarations("a{content:'x  y'}"),
        declarations("a{content:'x y'}")
    );
    assert_ne!(
        declarations("body{color:red}"),
        declarations("body{color:blue}")
    );
}
#[test]
fn edit_validation() {
    let valid = selectors("body {color:red}").unwrap();
    for (css, ok) in [
        ("body { color: blue; margin: 0; }", true),
        ("body { color: blue; & a { color: red; } }", false),
        (r"\62 ody { color: blue; }", false),
        ("body, html { color: blue; }", false),
        ("@media all { body { color: blue; } }", false),
        ("body { color: blue; } p { color: red; }", false),
        ("body { color: blue; /* } */", false),
        ("body{background:url(x)}", false),
    ] {
        assert_eq!(selectors(css).is_ok_and(|s| s == valid), ok)
    }
    assert!(read(Path::new("../file.css")).is_err());
    assert!(region("a.html", "<style>x</style><style>y</style>").is_err());
}
