struct Token<'a> {
    start: usize,
    end: usize,
    text: &'a str,
}

pub fn parse(q: &str) -> Option<Result<&str, String>> {
    let trimmed = q.trim();
    let trimmed = trimmed.strip_suffix(['.', '!']).unwrap_or(trimmed);
    let tokens = tokenize(trimmed);
    if tokens.is_empty() || is_compound(&tokens) {
        return None;
    }

    let mut i = 0;
    if !tokens.get(i)?.text.eq_ignore_ascii_case("create") {
        return None;
    }
    i += 1;
    if tokens
        .get(i)
        .is_some_and(|t| t.text.eq_ignore_ascii_case("a"))
    {
        i += 1;
    }
    if tokens
        .get(i)
        .is_some_and(|t| t.text.eq_ignore_ascii_case("new"))
    {
        i += 1;
    }
    if !tokens.get(i)?.text.eq_ignore_ascii_case("folder") {
        return None;
    }
    i += 1;

    let kw = tokens.get(i)?.text;
    if is_name_kw(kw) {
        let name_start = i + 1;
        let in_idx = tokens[name_start..]
            .iter()
            .rposition(|t| t.text.eq_ignore_ascii_case("in"))
            .map(|rel| name_start + rel)?;
        if in_idx + 2 != tokens.len() {
            return None;
        }
        let loc = tokens[in_idx + 1].text;
        if !is_downloads(loc) {
            return if is_unsafe_downloads_loc(loc) {
                Some(Err("unsafe Downloads path".to_string()))
            } else {
                None
            };
        }
        if in_idx == name_start {
            return Some(Err("folder name must not be empty".to_string()));
        }
        let raw = &trimmed[tokens[name_start].start..tokens[in_idx - 1].end];
        return Some(validate_name(raw));
    }

    if kw.eq_ignore_ascii_case("in") {
        let loc = tokens.get(i + 1)?.text;
        if !is_downloads(loc) {
            return if is_unsafe_downloads_loc(loc) {
                Some(Err("unsafe Downloads path".to_string()))
            } else {
                None
            };
        }
        if !is_name_kw(tokens.get(i + 2)?.text) {
            return None;
        }
        let name_start = i + 3;
        if name_start >= tokens.len() {
            return Some(Err("folder name must not be empty".to_string()));
        }
        let raw = &trimmed[tokens[name_start].start..tokens[tokens.len() - 1].end];
        return Some(validate_name(raw));
    }

    None
}

fn tokenize(s: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut start = None;
    for (idx, ch) in s.char_indices() {
        if ch.is_whitespace() {
            if let Some(st) = start.take() {
                out.push(Token {
                    start: st,
                    end: idx,
                    text: &s[st..idx],
                });
            }
        } else if start.is_none() {
            start = Some(idx);
        }
    }
    if let Some(st) = start {
        out.push(Token {
            start: st,
            end: s.len(),
            text: &s[st..],
        });
    }
    out
}

fn norm_word(w: &str) -> &str {
    w.trim_matches([',', ';', ':', '.', '!', '?'])
}

fn is_compound(tokens: &[Token<'_>]) -> bool {
    let words: Vec<&str> = tokens.iter().map(|t| norm_word(t.text)).collect();
    words.iter().enumerate().any(|(i, &w)| {
        w.eq_ignore_ascii_case("and")
            || w.eq_ignore_ascii_case("then")
            || w.eq_ignore_ascii_case("with")
            || w.eq_ignore_ascii_case("containing")
            || w.eq_ignore_ascii_case("also")
            || ((w.eq_ignore_ascii_case("in") || w.eq_ignore_ascii_case("inside"))
                && words.get(i + 1).is_some_and(|next| {
                    next.eq_ignore_ascii_case("that") || next.eq_ignore_ascii_case("it")
                }))
    })
}

fn is_name_kw(w: &str) -> bool {
    w.eq_ignore_ascii_case("named") || w.eq_ignore_ascii_case("called")
}

fn is_downloads(w: &str) -> bool {
    let trimmed = w.strip_suffix('/').unwrap_or(w);
    trimmed.eq_ignore_ascii_case("downloads") || trimmed.eq_ignore_ascii_case("~/downloads")
}

fn is_unsafe_downloads_loc(w: &str) -> bool {
    let lower = w.to_ascii_lowercase();
    lower.contains("downloads") && (w.contains("..") || w.contains('\0'))
}

fn strip_outer_quotes(s: &str) -> &str {
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

fn validate_name(raw: &str) -> Result<&str, String> {
    let name = strip_outer_quotes(raw.trim());
    if name.is_empty() {
        return Err("folder name must not be empty".to_string());
    }
    if name.len() > 64 {
        return Err("folder name must be at most 64 ASCII characters".to_string());
    }
    if name.starts_with('-') {
        return Err("folder name must not start with a hyphen".to_string());
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err(
            "folder name may only contain ASCII letters, digits, underscores, and hyphens"
                .to_string(),
        );
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_both_orders_and_variants() {
        assert_eq!(
            parse("create a folder named Projects in Downloads"),
            Some(Ok("Projects"))
        );
        assert_eq!(
            parse("create a new folder called My_Proj-1 in downloads"),
            Some(Ok("My_Proj-1"))
        );
        assert_eq!(
            parse("create a folder in Downloads named Projects"),
            Some(Ok("Projects"))
        );
        assert_eq!(
            parse("create a new folder in ~/Downloads called App-2."),
            Some(Ok("App-2"))
        );
        assert_eq!(
            parse("create folder named _Cache in Downloads/"),
            Some(Ok("_Cache"))
        );
        assert_eq!(
            parse("CREATE A NEW FOLDER CALLED MixEd_Case-9 IN DOWNLOADS!"),
            Some(Ok("MixEd_Case-9"))
        );
    }

    #[test]
    fn preserves_case_and_handles_quotes() {
        assert_eq!(
            parse("create a folder named \"Projects\" in Downloads"),
            Some(Ok("Projects"))
        );
        assert_eq!(
            parse("create a folder in Downloads called 'My_Dir'"),
            Some(Ok("My_Dir"))
        );
        assert_eq!(
            parse("create a folder named trailing- in Downloads"),
            Some(Ok("trailing-"))
        );
    }

    #[test]
    fn valid_name_substrings_not_treated_as_compound() {
        assert_eq!(
            parse("create a folder named android in Downloads"),
            Some(Ok("android"))
        );
        assert_eq!(
            parse("create a folder named Athens in Downloads"),
            Some(Ok("Athens"))
        );
        assert_eq!(
            parse("create a folder named in_that in Downloads"),
            Some(Ok("in_that"))
        );
    }

    #[test]
    fn length_boundary() {
        let ok_name = "a".repeat(64);
        let q_ok = format!("create a folder named {ok_name} in Downloads");
        assert_eq!(parse(&q_ok), Some(Ok(ok_name.as_str())));

        let too_long = "a".repeat(65);
        let q_err = format!("create a folder named {too_long} in Downloads");
        assert!(matches!(parse(&q_err), Some(Err(_))));
    }

    #[test]
    fn compound_requests_return_none() {
        assert_eq!(
            parse("create a folder named Projects in Downloads and in that create notes.txt"),
            None
        );
        assert_eq!(
            parse("create a folder named Projects in Downloads in that add src"),
            None
        );
        assert_eq!(
            parse("create a folder named Projects in Downloads, then open it"),
            None
        );
        assert_eq!(
            parse("create a folder in Downloads named Projects, in it add notes"),
            None
        );
        assert_eq!(
            parse("create a folder named Projects in Downloads with a README"),
            None
        );
        assert_eq!(
            parse("create a folder named Projects in Downloads containing src"),
            None
        );
        assert_eq!(
            parse("create a folder named Projects in Downloads also add main.rs"),
            None
        );
    }

    #[test]
    fn non_matching_or_other_locations_return_none() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("list files in Downloads"), None);
        assert_eq!(parse("create a file named notes.txt in Downloads"), None);
        assert_eq!(parse("create a folder named Projects in Documents"), None);
        assert_eq!(
            parse("create a folder named Projects in Downloads/sub"),
            None
        );
        assert_eq!(parse("create a folder named Projects"), None);
        assert_eq!(parse("create a folder in Downloads"), None);
        assert_eq!(
            parse("create a folder named Projects in Downloads extra"),
            None
        );
    }

    #[test]
    fn unsafe_names_and_paths_return_err() {
        let cases = [
            "create a folder named -bad in Downloads",
            "create a folder named - in Downloads",
            "create a folder named ../escape in Downloads",
            "create a folder named .. in Downloads",
            "create a folder in Downloads named ..",
            "create a folder named a/b in Downloads",
            "create a folder named a\\b in Downloads",
            "create a folder named .hidden in Downloads",
            "create a folder named foo.bar in Downloads",
            "create a folder named My Folder in Downloads",
            "create a folder in Downloads named My Folder",
            "create a folder named a;b in Downloads",
            "create a folder named a$b in Downloads",
            "create a folder named a\0b in Downloads",
            "create a folder named café in Downloads",
            "create a folder named \"../evil\" in Downloads",
            "create a folder named \"\" in Downloads",
            "create a folder named in Downloads",
            "create a folder in Downloads named",
            "create a folder named foo in bar in Downloads",
            "create a folder named Projects in Downloads/../etc",
            "create a folder named Projects in Downloads\0evil",
        ];
        for case in cases {
            assert!(
                matches!(parse(case), Some(Err(_))),
                "expected Some(Err(_)) for {case:?}, got {:?}",
                parse(case)
            );
        }
    }
}
