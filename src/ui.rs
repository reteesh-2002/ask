use std::{
    env,
    io::{self, IsTerminal},
};

fn color_on(no_color: Option<&str>, term: Option<&str>, tty: bool) -> bool {
    tty && term != Some("dumb") && no_color.is_none_or(str::is_empty)
}

fn use_color() -> bool {
    color_on(
        env::var("NO_COLOR").ok().as_deref(),
        env::var("TERM").ok().as_deref(),
        io::stdout().is_terminal(),
    )
}

pub fn prompt() -> String {
    prompt_with(use_color())
}

fn prompt_with(color: bool) -> String {
    if color {
        "\x1b[1;32myou ›\x1b[0m ".into()
    } else {
        "you › ".into()
    }
}

pub fn render(text: &str) -> String {
    render_with(text, use_color())
}

fn heading_text(line: &str) -> Option<&str> {
    let n = line.bytes().take_while(|&b| b == b'#').count();
    (1..=6)
        .contains(&n)
        .then(|| line[n..].strip_prefix(' '))
        .flatten()
}

fn render_with(text: &str, color: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_code = false;
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let check = line.strip_suffix('\r').unwrap_or(line);
        let fence =
            (!in_code && check.starts_with("```")) || (in_code && check.trim_end() == "```");
        if fence {
            in_code = !in_code;
            if color {
                out.push_str("\x1b[2m");
                out.push_str(line);
                out.push_str("\x1b[0m");
            } else {
                out.push_str(line);
            }
        } else if in_code {
            out.push_str(line);
        } else if let Some(h) = heading_text(check) {
            if color {
                out.push_str("\x1b[1;36m");
                out.push_str(h);
                out.push_str("\x1b[0m");
            } else {
                out.push_str(line);
            }
        } else {
            out.push_str(line);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates() {
        assert!(color_on(None, Some("xterm-256color"), true));
        assert!(color_on(Some(""), Some("xterm"), true));
        assert!(!color_on(Some("1"), Some("xterm"), true));
        assert!(!color_on(None, Some("dumb"), true));
        assert!(!color_on(None, Some("xterm"), false));
    }

    #[test]
    fn prompt_and_render() {
        assert_eq!(prompt_with(false), "you › ");
        assert!(prompt_with(true).contains("\x1b["));
        let md = "# Title\n```rs\n# keep\n  let x = 1;\n```\n## Sub\n";
        assert_eq!(render_with(md, false), md);
        let c = render_with(md, true);
        assert!(c.contains("\x1b[1;36mTitle\x1b[0m"));
        assert!(c.contains("\n# keep\n  let x = 1;\n"));
        assert!(c.contains("\x1b[1;36mSub\x1b[0m"));
    }
}
