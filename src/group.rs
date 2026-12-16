use std::collections::HashMap;

pub fn group(rows: Vec<(String, u64)>) -> Vec<(String, usize, u128)> {
    let mut totals: HashMap<String, (usize, u128)> = HashMap::new();
    for (name, rss_kib) in rows {
        let (count, total) = totals.entry(name).or_insert((0, 0));
        *count += 1;
        *total += u128::from(rss_kib);
    }

    let mut out: Vec<(String, usize, u128)> = totals
        .into_iter()
        .map(|(name, (count, total))| (name, count, total))
        .collect();

    out.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_small_editors_beat_browser() {
        let rows = vec![
            ("browser".into(), 500_000),
            ("editor".into(), 150_000),
            ("editor".into(), 150_000),
            ("editor".into(), 150_000),
            ("editor".into(), 150_000),
        ];

        assert_eq!(
            group(rows),
            vec![
                ("editor".to_string(), 4, 600_000),
                ("browser".to_string(), 1, 500_000),
            ]
        );
    }
}
