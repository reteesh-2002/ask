struct Token<'a> {
    start: usize,
    end: usize,
    text: &'a str,
}

enum LocMatch {
    Downloads { next: usize, has_colon: bool },
    Missing,
    Unsafe,
    Other,
}

pub fn parse(q: &str) -> Option<Result<&str, String>> {
    let trimmed = q.trim();
    let trimmed = trimmed
        .strip_suffix('!')
        .or_else(|| {
            (!trimmed.ends_with("..") && !trimmed.ends_with("/."))
                .then(|| trimmed.strip_suffix('.'))
                .flatten()
        })
        .unwrap_or(trimmed);
    let tokens = tokenize(trimmed);
    if tokens.is_empty() || is_compound(&tokens) {
        return None;
    }

    let mut i = 0;
    let first = tokens[i].text;
    if first.eq_ignore_ascii_case("create") || first.eq_ignore_ascii_case("make") {
        i += 1;
        if tokens
            .get(i)
            .is_some_and(|t| t.text.eq_ignore_ascii_case("me"))
        {
            i += 1;
        }
        if tokens.get(i).is_some_and(|t| {
            t.text.eq_ignore_ascii_case("a")
                || t.text.eq_ignore_ascii_case("an")
                || t.text.eq_ignore_ascii_case("the")
        }) {
            i += 1;
        }
        if tokens
            .get(i)
            .is_some_and(|t| t.text.eq_ignore_ascii_case("new"))
        {
            i += 1;
        }
    } else if first.eq_ignore_ascii_case("new") {
        i += 1;
    } else {
        return None;
    }

    if !tokens.get(i).is_some_and(|t| is_folder_noun(t.text)) {
        return None;
    }
    i += 1;

    if i >= tokens.len() {
        return Some(Err(
            "folder name and Downloads location are required".to_string()
        ));
    }

    if is_loc_kw(tokens[i].text) {
        return match parse_downloads_loc(&tokens[i + 1..]) {
            LocMatch::Downloads { next, has_colon } => {
                let mut name_start = i + 1 + next;
                if name_start >= tokens.len() {
                    return Some(Err("What should I name the folder?".to_string()));
                }
                if is_name_kw(tokens[name_start].text) {
                    name_start += 1;
                } else if !has_colon {
                    return None;
                }
                Some(validate_name_span(&tokens[name_start..], trimmed))
            }
            LocMatch::Missing => Some(Err(
                "Where should I create it? Specify in Downloads".to_string()
            )),
            LocMatch::Unsafe => Some(Err("unsafe Downloads path".to_string())),
            LocMatch::Other => None,
        };
    }

    let name_start = if is_name_kw(tokens[i].text) { i + 1 } else { i };
    if name_start >= tokens.len() {
        return Some(Err("What should I name the folder?".to_string()));
    }
    let Some(loc_idx) =
        find_last_unquoted_loc_kw(&tokens[name_start..]).map(|rel| name_start + rel)
    else {
        return Some(Err(
            "Where should I create it? Specify in Downloads".to_string()
        ));
    };
    match parse_downloads_loc(&tokens[loc_idx + 1..]) {
        LocMatch::Downloads { next, has_colon } => {
            if has_colon || loc_idx + 1 + next != tokens.len() {
                return None;
            }
            Some(validate_name_span(&tokens[name_start..loc_idx], trimmed))
        }
        LocMatch::Missing => Some(Err(
            "Where should I create it? Specify in Downloads".to_string()
        )),
        LocMatch::Unsafe => Some(Err("unsafe Downloads path".to_string())),
        LocMatch::Other => None,
    }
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

fn is_folder_noun(w: &str) -> bool {
    w.eq_ignore_ascii_case("folder")
        || w.eq_ignore_ascii_case("directory")
        || w.eq_ignore_ascii_case("dir")
}

fn is_name_kw(w: &str) -> bool {
    let w = w.strip_suffix(':').unwrap_or(w);
    w.eq_ignore_ascii_case("named") || w.eq_ignore_ascii_case("called")
}

fn is_loc_kw(w: &str) -> bool {
    w.eq_ignore_ascii_case("in")
        || w.eq_ignore_ascii_case("inside")
        || w.eq_ignore_ascii_case("under")
}

fn find_last_unquoted_loc_kw(tokens: &[Token<'_>]) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut last_idx = None;
    for (idx, tok) in tokens.iter().enumerate() {
        let in_quote_at_start = quote.is_some();
        for ch in tok.text.chars() {
            match quote {
                Some(q) if ch == q => quote = None,
                None if ch == '"' || ch == '\'' => quote = Some(ch),
                _ => {}
            }
        }
        if !in_quote_at_start && quote.is_none() && is_loc_kw(tok.text) {
            last_idx = Some(idx);
        }
    }
    last_idx
}

fn parse_downloads_loc(tokens: &[Token<'_>]) -> LocMatch {
    let mut i = 0;
    if tokens
        .get(i)
        .is_some_and(|t| t.text.eq_ignore_ascii_case("my") || t.text.eq_ignore_ascii_case("the"))
    {
        i += 1;
    }
    let Some(tok) = tokens.get(i) else {
        return LocMatch::Missing;
    };
    let (loc, mut has_colon) = match tok.text.strip_suffix(':') {
        Some(s) => (s, true),
        None => (tok.text, false),
    };
    if !is_downloads(loc) {
        return if is_unsafe_downloads_loc(loc) {
            LocMatch::Unsafe
        } else {
            LocMatch::Other
        };
    }
    i += 1;
    if !has_colon {
        if let Some(next_tok) = tokens.get(i) {
            let (word, colon) = match next_tok.text.strip_suffix(':') {
                Some(s) => (s, true),
                None => (next_tok.text, false),
            };
            if is_folder_noun(word) {
                has_colon = colon;
                i += 1;
            }
        }
    }
    LocMatch::Downloads { next: i, has_colon }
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

fn validate_name_span<'a>(name_tokens: &[Token<'_>], src: &'a str) -> Result<&'a str, String> {
    if name_tokens.is_empty() {
        return Err("What should I name the folder?".to_string());
    }
    let raw = &src[name_tokens[0].start..name_tokens[name_tokens.len() - 1].end];
    let quoted = strip_outer_quotes(raw.trim()) != raw.trim();
    if !quoted && name_tokens.iter().any(|t| is_loc_kw(t.text)) {
        return Err("ambiguous folder name or location".to_string());
    }
    validate_name(raw)
}

fn validate_name(raw: &str) -> Result<&str, String> {
    let name = strip_outer_quotes(raw.trim());
    if name.trim().is_empty() {
        return Err("What should I name the folder?".to_string());
    }
    if name != name.trim() {
        return Err("folder name must not have leading or trailing whitespace".to_string());
    }
    if name.chars().count() > 64 || name.len() > 255 {
        return Err("folder name must be at most 64 characters and 255 bytes".to_string());
    }
    if name.starts_with('-') {
        return Err("folder name must not start with a hyphen".to_string());
    }
    if name.starts_with('.') {
        return Err("folder name must not start with a dot".to_string());
    }
    if !name
        .chars()
        .all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-' | ' '))
    {
        return Err(
            "folder name may only contain letters, digits, spaces, underscores, and hyphens"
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
        assert_eq!(
            parse("make me a new directory named Work Files in my Downloads folder"),
            Some(Ok("Work Files"))
        );
        assert_eq!(
            parse("new folder Trips 2026 under the Downloads directory"),
            Some(Ok("Trips 2026"))
        );
        assert_eq!(
            parse("make a dir inside ~/Downloads/: Backups"),
            Some(Ok("Backups"))
        );
        assert_eq!(
            parse("create a folder Projects in Downloads"),
            Some(Ok("Projects"))
        );
        assert_eq!(
            parse("create a folder named My Folder in Downloads"),
            Some(Ok("My Folder"))
        );
        assert_eq!(
            parse("create a folder in Downloads named My Folder"),
            Some(Ok("My Folder"))
        );
        assert_eq!(
            parse("create a folder named café in Downloads"),
            Some(Ok("café"))
        );
        assert_eq!(
            parse("create a folder named 日本語フォルダ in Downloads"),
            Some(Ok("日本語フォルダ"))
        );
        assert_eq!(
            parse("create a folder named \"Notes in 2026\" in Downloads"),
            Some(Ok("Notes in 2026"))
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

        let ok_unicode = "é".repeat(64);
        let q_uni_ok = format!("create a folder named {ok_unicode} in Downloads");
        assert_eq!(parse(&q_uni_ok), Some(Ok(ok_unicode.as_str())));

        let too_many_bytes = "𠀀".repeat(64);
        let q_bytes_err = format!("create a folder named {too_many_bytes} in Downloads");
        assert!(matches!(parse(&q_bytes_err), Some(Err(_))));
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
        assert_eq!(parse("create a folder named Projects in Downloads/."), None);
        assert_eq!(
            parse("create a folder named Projects in Downloads extra"),
            None
        );
    }

    #[test]
    fn missing_location_name_and_unsafe_paths_return_err() {
        let cases = [
            "create a folder",
            "create a folder named Projects",
            "create a folder in Downloads",
            "create a folder in",
            "create a folder named Projects in",
            "create a folder named Projects in my",
            "create a folder in Downloads:",
            "create a folder named -bad in Downloads",
            "create a folder named - in Downloads",
            "create a folder named ../escape in Downloads",
            "create a folder named .. in Downloads",
            "create a folder in Downloads named ..",
            "create a folder named a/b in Downloads",
            "create a folder named a\\b in Downloads",
            "create a folder named .hidden in Downloads",
            "create a folder named foo.bar in Downloads",
            "create a folder named a;b in Downloads",
            "create a folder named a$b in Downloads",
            "create a folder named a\0b in Downloads",
            "create a folder named \"../evil\" in Downloads",
            "create a folder named \"\" in Downloads",
            "create a folder named \"   \" in Downloads",
            "create a folder named \" padded\" in Downloads",
            "create a folder named in Downloads",
            "create a folder in Downloads named",
            "create a folder named foo in bar in Downloads",
            "create a folder named Projects in Downloads/..",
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
