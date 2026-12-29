mod compare;
mod process;
mod sample;
use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Default)]
pub struct Sample {
    pub ms: u64,
    pub cpu: Option<(u64, u64)>,
    pub ram: Option<(u64, u64)>,
    pub stalls: [Option<u64>; 3],
}

pub fn run() -> String {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let before = process::snapshot();
        let start = Instant::now();
        let mut samples = Vec::new();
        for i in 0..3 {
            if i > 0 {
                thread::sleep(Duration::from_millis(250));
            }
            samples.push(sample::read(start.elapsed().as_millis() as u64));
        }
        let mut out = compare::report(&samples);
        let delta = samples[0]
            .cpu
            .zip(samples[2].cpu)
            .and_then(|(a, b)| b.1.checked_sub(a.1));
        out.push('\n');
        out.push_str(&process::report(&before, &process::snapshot(), delta));
        let groups = crate::memory::report(crate::memory::View::Grouped);
        if let Some(line) = groups
            .lines()
            .next()
            .filter(|s| s.starts_with("Largest group"))
        {
            out.push_str(&format!("\n{line} · shared pages can overlap."));
        }
        let _ = tx.send(out);
    });
    rx.recv_timeout(Duration::from_secs(2))
        .unwrap_or_else(|_| "Diagnostics timed out. Try again.".into())
}
