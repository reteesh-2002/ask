use super::Sample;

fn percent(n: u64, d: u64) -> Option<f64> {
    (d > 0 && n <= d).then(|| 100. * n as f64 / d as f64)
}
fn interval(a: &Sample, b: &Sample) -> [Option<f64>; 4] {
    let Some(dt) = b.ms.checked_sub(a.ms).filter(|v| *v > 0) else {
        return [None; 4];
    };
    let cpu = a
        .cpu
        .zip(b.cpu)
        .and_then(|((idle0, total0), (idle1, total1))| {
            let total = total1.checked_sub(total0)?;
            let idle = idle1.checked_sub(idle0)?;
            percent(total.checked_sub(idle)?, total)
        });
    let psi = |i: usize| {
        percent(
            b.stalls[i]?.checked_sub(a.stalls[i]?)?,
            dt.checked_mul(1000)?,
        )
    };
    [cpu, psi(0), psi(1), psi(2)]
}
fn fmt(p: Option<f64>) -> String {
    p.map_or_else(|| "unavailable".into(), |v| format!("{v:.1}%"))
}
pub fn report(samples: &[Sample]) -> String {
    let [a, b, c] = samples else {
        return "Incomplete diagnostic readings.".into();
    };
    let first = interval(a, b);
    let last = interval(b, c);
    let pair = |i: usize| format!("{} → {}", fmt(first[i]), fmt(last[i]));
    let ram = |s: &Sample| {
        s.ram
            .and_then(|(used, total)| percent(total.checked_sub(used)?, total))
    };
    let high = |i: usize, threshold: f64| {
        [first[i], last[i]]
            .iter()
            .all(|p| p.is_some_and(|v| v >= threshold))
    };
    let mut notes = vec![];
    if high(2, 5.) {
        notes.push("Tasks waited for memory in both intervals. Check which apps are using RAM.")
    }
    if high(3, 10.) {
        notes.push("Tasks waited for I/O in both intervals. Check running transfers or builds.")
    }
    if high(0, 80.) || high(1, 10.) {
        notes.push("CPU demand stayed high. Check active processes before closing anything.")
    }
    if notes.is_empty() {
        notes.push("No clear bottleneck in these readings. Check again during a slowdown.")
    }
    format!(
        "Measured over {} ms · two intervals\nCPU busy {}\nRAM available {} → {}\nTime under pressure · CPU {} · Memory {} · I/O {}\n{}",
        c.ms.saturating_sub(a.ms),
        pair(0),
        fmt(ram(a)),
        fmt(ram(c)),
        pair(1),
        pair(2),
        pair(3),
        notes.join("\n")
    )
}
#[test]
fn counter_resets_and_gaps() {
    let a = Sample {
        cpu: Some((1, 5)),
        stalls: [Some(100); 3],
        ..Default::default()
    };
    let b = Sample {
        ms: 250,
        cpu: Some((0, 1)),
        stalls: [None, Some(0), Some(500000)],
        ..Default::default()
    };
    assert_eq!(interval(&a, &b), [None; 4]);
    assert_eq!(interval(&a, &a), [None; 4]);
}
#[test]
fn evidence_requires_both_intervals() {
    let sample = |n: u64| Sample {
        ms: 250 * n,
        cpu: Some((10 * n, 100 * n)),
        ram: Some((90, 100)),
        stalls: [None, Some(20000 * n), Some(40000 * n)],
    };
    let report_text = report(&[sample(0), sample(1), sample(2)]);
    for word in [
        "CPU demand",
        "waited for memory",
        "waited for I/O",
        "90.0%",
        "10.0%",
    ] {
        assert!(report_text.contains(word))
    }
    let quiet = Sample {
        ms: 500,
        cpu: Some((110, 200)),
        stalls: [None, Some(20000), Some(40000)],
        ..Default::default()
    };
    assert!(report(&[sample(0), sample(1), quiet]).contains("No clear bottleneck"));
}
