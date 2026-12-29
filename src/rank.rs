pub fn score(name: &str, query: &str) -> Option<u8> {
    let q = norm(query.trim());
    if q.is_empty() {
        return None;
    }
    let n_name = norm(name);
    let stem_raw = name
        .rsplit_once('.')
        .filter(|(s, _)| !s.is_empty())
        .map_or(name, |(s, _)| s);
    let n_stem = norm(stem_raw);
    let base: u8 = if n_name == q {
        if name == query.trim() { 0 } else { 5 }
    } else if n_stem == q {
        if stem_raw == query.trim() { 10 } else { 15 }
    } else if tokens(&n_stem).any(|t| t == q) {
        18
    } else if let Some(alt) = syn(&q)
        && n_stem == alt
    {
        20
    } else if let Some(alt) = syn(&q)
        && tokens(&n_stem).any(|t| t == alt)
    {
        30
    } else if q == "cv" {
        return None;
    } else if n_stem.starts_with(&q) {
        35
    } else if tokens(&n_name).any(|t| t.starts_with(&q)) {
        40
    } else if n_stem.contains(&q) {
        45
    } else if n_name.contains(&q) {
        50
    } else {
        return None;
    };
    Some(
        base.saturating_add(if n_name != q && is_backup(name, &n_name) {
            150
        } else if n_name != q && tokens(&n_stem).any(|t| matches!(t, "template" | "templates")) {
            80
        } else {
            0
        }),
    )
}

fn syn(q: &str) -> Option<&'static str> {
    match q {
        "resume" => Some("cv"),
        "cv" => Some("resume"),
        _ => None,
    }
}

fn tokens(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
}

fn is_backup(raw: &str, low: &str) -> bool {
    raw.ends_with('~')
        || [".bak", ".old", ".orig", ".tmp", ".swp"]
            .iter()
            .any(|e| low.ends_with(e))
        || tokens(low).any(|t| matches!(t, "backup" | "bak"))
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| !('\u{0300}'..='\u{036F}').contains(c))
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            'ý' | 'ÿ' => 'y',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::score;
    #[test]
    fn ranking_and_synonyms() {
        assert!(score("cv.pdf", "cv.pdf") < score("cv.pdf", "cv"));
        assert!(score("cv.pdf", "cv") < score("my_cv.pdf", "cv"));
        assert!(score("my_cv.pdf", "cv") < score("resume.pdf", "cv"));
        assert!(score("CV.pdf", "résumé").is_some());
        assert!(score("résumé_2025.pdf", "cv").is_some());
        assert_eq!(score("opencv.png", "résumé"), None);
        assert!(score("notes.txt", "notes") < score("notes.txt~", "notes"));
        assert!(score("cv.pdf", "cv") < score("cv.pdf.bak", "cv"));
        assert_eq!(score("cv.pdf", " "), None);
    }
}
