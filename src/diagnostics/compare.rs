use super::Sample;

fn percent(n: u64, d: u64) -> Option<f64> {
    (d > 0 && n <= d).then(|| 100. * n as f64 / d as f64)
}
fn valid_cpu((idle, total): (u64, u64)) -> bool {
    idle <= total
}
fn valid_ram((used, total): (u64, u64)) -> bool {
    total > 0 && used <= total
}
fn interval(a: &Sample, b: &Sample) -> [Option<f64>; 4] {
    let Some(dt) = b.ms.checked_sub(a.ms).filter(|v| *v > 0) else {
        return [None; 4];
    };
    let cpu = a
        .cpu
        .filter(|&c| valid_cpu(c))
        .zip(b.cpu.filter(|&c| valid_cpu(c)))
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
        return format!(
            "Incomplete diagnostic readings (expected 3, got {}). Wait for three readings and recheck.",
            samples.len()
        );
    };
    if b.ms <= a.ms || c.ms <= b.ms {
        return "Invalid diagnostic readings: sample timestamps must strictly increase. Recheck with three fresh readings.".into();
    }
    let first = interval(a, b);
    let last = interval(b, c);
    let pair = |i: usize| format!("{} → {}", fmt(first[i]), fmt(last[i]));
    let ram = |s: &Sample| {
        s.ram
            .and_then(|(used, total)| percent(total.checked_sub(used)?, total))
    };
    let header = format!(
        "Measured over {} ms · two intervals\nCPU busy (machine-wide) {}\nRAM available {} → {}\nTime under pressure · CPU {} · Memory {} · I/O {}",
        c.ms - a.ms,
        pair(0),
        fmt(ram(a)),
        fmt(ram(c)),
        pair(1),
        pair(2),
        pair(3),
    );
    if !first.iter().chain(&last).any(Option::is_some) {
        return format!(
            "{header}\nAll interval readings were unavailable, invalid, or reset, so no conclusion can be drawn. Recheck with three fresh readings."
        );
    }
    let high = |i: usize, threshold: f64| {
        [first[i], last[i]]
            .iter()
            .all(|p| p.is_some_and(|v| v >= threshold))
    };
    let mut notes = vec![];
    if high(2, 5.) {
        notes.push("Tasks waited for memory in both intervals. Check which apps are using RAM.");
    }
    if high(3, 10.) {
        notes.push("Tasks waited for I/O in both intervals. Check running transfers or builds.");
    }
    let cpu_busy_high = high(0, 80.);
    let cpu_wait_high = high(1, 10.);
    if cpu_busy_high && cpu_wait_high {
        notes.push("CPU demand stayed high: machine-wide usage and CPU wait pressure were both elevated (per-core usage is not sampled). Check active processes before closing anything.");
    } else if cpu_wait_high {
        notes.push("CPU demand stayed high: tasks waited for CPU even though machine-wide average was lower (possible saturated core or contention; per-core usage is not sampled). Check active processes before closing anything.");
    } else if cpu_busy_high {
        if first[1].is_some() && last[1].is_some() {
            notes.push("CPU demand stayed high across the machine without sustained CPU wait pressure (per-core usage is not sampled). Check active processes before closing anything.");
        } else {
            notes.push("CPU demand stayed high across the machine (CPU wait pressure unavailable; per-core usage is not sampled). Check active processes before closing anything.");
        }
    }
    if notes.is_empty() {
        notes.push("No clear bottleneck in these readings. Machine-wide CPU averages can hide a single busy core (per-core usage is not sampled).");
    }
    let any_invalid_input = [a, b, c]
        .iter()
        .any(|s| s.cpu.is_some_and(|v| !valid_cpu(v)) || s.ram.is_some_and(|v| !valid_ram(v)));
    let any_unavailable =
        first.iter().chain(&last).any(Option::is_none) || ram(a).is_none() || ram(c).is_none();
    if any_invalid_input {
        notes.push("Invalid readings are inconclusive. Affected values are shown as unavailable.");
    } else if any_unavailable {
        notes.push("Partial readings are inconclusive. Recheck missing or reset counters.");
    }
    notes.push("System-wide readings cannot separate overlapping local model or assistant activity from other apps. Recheck after activity settles or during a slowdown.");
    format!("{header}\n{}", notes.join("\n"))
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
#[test]
fn invalid_and_incomplete_samples() {
    let short = report(&[]);
    assert!(short.contains("Incomplete diagnostic readings") && short.contains("recheck"));
    let non_monotonic = report(&[
        Sample {
            ms: 250,
            ..Default::default()
        },
        Sample {
            ms: 250,
            ..Default::default()
        },
        Sample {
            ms: 500,
            ..Default::default()
        },
    ]);
    assert!(non_monotonic.contains("timestamps") && non_monotonic.contains("Recheck"));
    let bad_a = Sample {
        ms: 0,
        cpu: Some((50, 10)),
        ram: Some((120, 100)),
        stalls: [None; 3],
    };
    let bad_b = Sample {
        ms: 250,
        cpu: Some((60, 100)),
        ram: Some((0, 0)),
        stalls: [None; 3],
    };
    let bad_c = Sample {
        ms: 500,
        cpu: Some((70, 100)),
        ram: Some((10, 100)),
        stalls: [None; 3],
    };
    assert_eq!(interval(&bad_a, &bad_b)[0], None);
    let empty_delta = report(&[bad_a, bad_b, bad_c]);
    assert!(
        empty_delta.contains("unavailable, invalid, or reset")
            && !empty_delta.contains("No clear bottleneck")
            && empty_delta.contains("Recheck")
    );
}
#[test]
fn per_core_and_model_overlap_guidance() {
    let sample = |n: u64, idle: u64| Sample {
        ms: 250 * n,
        cpu: Some((idle, 100 * n)),
        ram: Some((50, 100)),
        stalls: [Some(30_000 * n), Some(0), Some(0)],
    };
    let text = report(&[sample(0, 0), sample(1, 70), sample(2, 140)]);
    for word in [
        "machine-wide",
        "saturated core",
        "per-core",
        "overlapping local model",
        "Recheck",
    ] {
        assert!(text.contains(word));
    }
}
