// Shared by the CLI and Iced. Keep UTF-8 boundaries intact even in long lines.
pub const LIMIT: usize = 1024 * 1024;

pub fn pages(mut s: &str) -> Vec<&str> {
    let mut out = vec![];
    while s.len() > 4096 {
        let head = &s[..s.floor_char_boundary(4096)];
        let end = head
            .rfind('\n')
            .map(|x| x + 1)
            .filter(|&n| n >= 2048)
            .or_else(|| head.rfind(char::is_whitespace).filter(|&n| n >= 2048))
            .unwrap_or(head.len());
        out.push(&s[..end]);
        s = &s[end..];
    }
    out.push(s);
    out
}

// Pick a representative excerpt from each region. No generated claims.
pub fn highlights(text: &str) -> String {
    let mut best = [None; 10];
    let mut offset = 0;
    for page in pages(text) {
        for line in page.split_inclusive('\n') {
            let mut start = 0;
            for (i, c) in line.char_indices() {
                let end = i + c.len_utf8();
                if end != line.len()
                    && !(matches!(c, '.' | '?' | '!' | '।' | '。')
                        && line[end..].starts_with(char::is_whitespace))
                {
                    continue;
                }
                let s = line[start..end].trim();
                let slot = (offset + start) * best.len() / text.len();
                start = end;
                if s.is_empty() {
                    continue;
                }
                let lower = s.to_lowercase();
                let mut score = if (60..=300).contains(&s.len()) { 5 } else { 1 };
                if s.starts_with(['|', '#', '[']) || s.contains("http") || s.contains(" | ") {
                    score -= 6
                }
                if [
                    "recommend",
                    "conclusion",
                    "risk",
                    "verdict",
                    "should",
                    "because",
                    "priority",
                    "finding",
                ]
                .iter()
                .any(|w| lower.contains(w))
                {
                    score += 3
                }
                if s.ends_with(['.', '!', '?', '।', '。']) {
                    score += 2
                }
                if best[slot].is_none_or(|(v, _)| score > v) {
                    best[slot] = Some((score, s))
                }
            }
            offset += line.len();
        }
    }
    let mut chosen = vec![];
    for (_, s) in best.into_iter().flatten() {
        let snippet = if s.len() > 360 {
            format!("{}…", &s[..s.floor_char_boundary(356)])
        } else {
            s.to_string()
        };
        if !chosen.contains(&snippet) {
            chosen.push(snippet)
        }
    }
    chosen.join("\n\n")
}
#[test]
fn full_document() {
    let t = format!(
        "{}\nFinal recommendation: retain 16 GB of RAM.",
        "हिन्दी語 ".repeat(12000)
    );
    let p = pages(&t);
    assert_eq!(p.concat(), t);
    assert!(p.iter().all(|s| s.len() <= 4096));
    let h = highlights(&t);
    assert!(h.contains("16 GB"));
    assert!(h.len() <= 3620)
}
