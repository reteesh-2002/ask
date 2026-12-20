// Score original passages without retaining a persistent index.
use std::collections::{BTreeMap, BTreeSet};
fn terms(s: &str) -> impl Iterator<Item = String> + '_ {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .filter(|s| {
            !matches!(
                s.as_str(),
                "a" | "is"
                    | "of"
                    | "the"
                    | "in"
                    | "and"
                    | "or"
                    | "on"
                    | "to"
                    | "an"
                    | "for"
                    | "it"
                    | "this"
                    | "what"
                    | "how"
                    | "does"
                    | "are"
                    | "where"
                    | "when"
                    | "which"
                    | "why"
                    | "was"
                    | "did"
                    | "do"
            )
        })
}
fn pieces(text: &str, limit: usize) -> Vec<&str> {
    let mut out = vec![];
    for mut line in text.lines().map(str::trim).filter(|s| !s.is_empty()) {
        while line.len() > limit {
            let end = line.floor_char_boundary(limit);
            let head = &line[..end];
            let cut = head
                .rfind(". ")
                .map(|i| i + 1)
                .filter(|&i| i > end / 3)
                .or_else(|| head.rfind(char::is_whitespace).filter(|&i| i > end / 3))
                .unwrap_or(end);
            out.push(&line[..cut]);
            line = line[cut..].trim_start();
        }
        if !line.is_empty() {
            out.push(line)
        }
    }
    out
}
pub fn rank(text: &str, query: Option<&str>, budget: usize) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut df = BTreeMap::new();
    let mut rows = vec![];
    let mut total = 0;
    for line in pieces(text, budget / 2) {
        if !seen.insert(
            line.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase(),
        ) {
            continue;
        }
        let mut tf = BTreeMap::new();
        let mut len = 0;
        for word in terms(line) {
            *tf.entry(word).or_insert(0usize) += 1;
            len += 1
        }
        for word in tf.keys() {
            *df.entry(word.clone()).or_insert(0usize) += 1
        }
        total += len;
        rows.push((line, tf, len));
    }
    let keys = query.map(|q| terms(q).collect::<BTreeSet<_>>());
    let n = rows.len() as f64;
    let avg = total.max(1) as f64 / n.max(1.);
    let mut bins = vec![Vec::new(); if query.is_some() { 1 } else { 6 }];
    for (idx, (line, tf, len)) in rows.iter().enumerate() {
        let mut score = 0.;
        for (word, &freq) in tf {
            let d = df[word] as f64;
            let f = freq as f64;
            if let Some(keys) = &keys {
                if keys.contains(word) {
                    score += ((n + 1.) / (d + 0.5)).ln() * f * 2.2
                        / (f + 1.2 * (0.25 + 0.75 * (*len as f64 / avg)));
                }
            } else {
                score += (1. + f.ln()) * ((n + 1.) / (d + 1.)).ln();
            }
        }
        if query.is_none() {
            score /= (*len as f64).max(1.).sqrt();
            if line.starts_with('|') || line.contains("http") {
                score *= 0.35
            }
            if line.starts_with('#') {
                score += 2.
            }
            if ["recommend", "conclusion", "verdict", "risk", "decision"]
                .iter()
                .any(|k| line.to_lowercase().contains(k))
            {
                score += 8.
            }
        } else if score == 0. {
            continue;
        }
        let region = idx * bins.len() / rows.len();
        bins[region].push((idx, score));
    }
    let mut out = vec![];
    for mut bin in bins {
        bin.sort_by(|a, b| b.1.total_cmp(&a.1));
        if query.is_none() {
            let prose = |i: usize| {
                let line = rows[i].0;
                !line.contains("http")
                    && !line.starts_with('#')
                    && !line.contains(" | ")
                    && line.chars().filter(|c| c.is_alphabetic()).take(12).count() >= 12
            };
            if bin.iter().any(|(i, _)| prose(*i)) {
                bin.retain(|(i, _)| prose(*i))
            }
        }
        let mut left = budget;
        let mut selected = vec![];
        for (i, _) in bin {
            let s = rows[i].0;
            if s.len() < left {
                selected.push((i, s));
                left -= s.len() + 1
            }
            if selected.len() == 10 {
                break;
            }
        }
        selected.sort_by_key(|x| x.0);
        if !selected.is_empty() {
            out.push(
                selected
                    .into_iter()
                    .map(|x| x.1)
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rare() {
        let s = "repeated filler\n".repeat(1000) + "Orchid timeout is 180 seconds.\n";
        assert_eq!(
            rank(&s, Some("What is the orchid timeout?"), 800),
            ["Orchid timeout is 180 seconds."]
        );
        assert!(rank(&s, Some("absent"), 800).is_empty())
    }
    #[test]
    fn coverage() {
        let s = (0..600)
            .map(|i| format!("Decision {i} for हिन्दी deployment.\n"))
            .collect::<String>();
        let result = rank(&s, None, 800);
        assert_eq!(result.len(), 6);
        for (i, r) in result.iter().enumerate() {
            assert!(r.len() <= 800);
            assert!(r.contains(&format!("Decision {} ", 100 * i)));
            assert!(r.lines().all(|l| s.contains(l)))
        }
    }
}
