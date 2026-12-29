use std::{collections::HashMap, fs};
type Key = (u32, u64);
type Counters = HashMap<Key, (String, u64)>;
fn parse(stat: &str) -> Option<(Key, (String, u64))> {
    let (pid, rest) = stat.split_once(" (")?;
    let (name, tail) = rest.rsplit_once(") ")?;
    let fields: Vec<_> = tail.split_whitespace().collect();
    let get = |i: usize| fields.get(i)?.parse::<u64>().ok();
    Some((
        (pid.parse().ok()?, get(19)?),
        (name.into(), get(11)?.checked_add(get(12)?)?),
    ))
}
pub fn snapshot() -> Counters {
    fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().parse::<u32>().is_ok())
        .filter_map(|e| parse(&fs::read_to_string(e.path().join("stat")).ok()?))
        .collect()
}
pub fn report(start: &Counters, end: &Counters, total: Option<u64>) -> String {
    let Some(total) = total.filter(|n| *n > 0) else {
        return "Process CPU inconclusive. Counter unavailable.".into();
    };
    let mut active = Vec::new();
    let mut model = None;
    let mut ask = 0;
    for (id, (name, ticks)) in end {
        let Some((old_name, old)) = start.get(id) else {
            continue;
        };
        let Some(delta) = ticks
            .checked_sub(*old)
            .filter(|d| *d <= total && old_name == name)
        else {
            continue;
        };
        if matches!(name.as_str(), "ollama" | "ollama_llama_se" | "llama-server") {
            model = Some(model.unwrap_or(0u64).saturating_add(delta));
        }
        if matches!(name.as_str(), "ask" | "ask-desktop") {
            ask += delta;
        }
        active.push((delta, name));
    }
    if active.is_empty() {
        return "Process CPU inconclusive. No comparable samples.".into();
    }
    active.sort_unstable_by(|a, b| b.cmp(a));
    let pct = |v: u64| format!("{:.1}%", v as f64 * 100. / total as f64);
    let top = active
        .iter()
        .take(4)
        .filter(|(d, _)| *d > 0)
        .map(|(d, n)| format!("{} {}", crate::clean(n), pct(*d)))
        .collect::<Vec<_>>()
        .join(", ");
    let overlap=match model{
        Some(0)=>"Model process present with no measured CPU ticks. Residency alone does not show inference.".into(),
        Some(n)=>format!("Model processes used {} during sampling. Inference and causality are unconfirmed. Recheck after generation finishes.",pct(n)),
        None=>"No comparable model workers. Overlap unknown.".into()
    };
    format!(
        "Process CPU · whole machine, not per core · ASK {}\n{}\n{}\nUnmatched or exited processes excluded.",
        pct(ask),
        if top.is_empty() {
            "No measurable activity"
        } else {
            &top
        },
        overlap
    )
}
#[test]
fn matches_start_time_and_distinguishes_residency() {
    let a = Counters::from([((4, 20), ("ollama".into(), 10))]);
    assert!(report(&a, &a, Some(100)).contains("Residency"));
    let b = Counters::from([((4, 20), ("ollama".into(), 30))]);
    assert!(report(&a, &b, Some(100)).contains("20.0%"));
    let c = Counters::from([((4, 21), ("ollama".into(), 30))]);
    assert!(report(&a, &c, Some(100)).contains("inconclusive"));
    assert!(report(&b, &a, Some(100)).contains("inconclusive"));
}
