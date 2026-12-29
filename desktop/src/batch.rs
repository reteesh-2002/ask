use crate::transfer::Transfer;
use std::collections::HashSet;
use std::path::PathBuf;

struct Step {
    src: PathBuf,
    dst: PathBuf,
    transfer: Result<Transfer, String>,
}

pub struct Batch {
    steps: Vec<Step>,
}

impl Batch {
    pub fn new(pairs: Vec<(PathBuf, PathBuf)>) -> Result<Self, String> {
        if pairs.is_empty() {
            return Err("batch is empty".to_string());
        }

        let single = pairs.len() == 1;
        let mut sources = HashSet::with_capacity(pairs.len());
        let mut destinations = HashSet::with_capacity(pairs.len());
        let mut steps = Vec::with_capacity(pairs.len());

        for (src, dst) in pairs {
            if src == dst {
                return Err(format!("source and destination match: {}", src.display()));
            }
            if !sources.insert(src.clone()) {
                return Err(format!("duplicate source in batch: {}", src.display()));
            }
            if !destinations.insert(dst.clone()) {
                return Err(format!("duplicate destination in batch: {}", dst.display()));
            }
            let transfer = Transfer::new(&src, &dst);
            if sources.len() == 1
                && single
                && let Err(e) = &transfer
            {
                return Err(format!("{} → {} · {e}", src.display(), dst.display()));
            }
            steps.push(Step { src, dst, transfer });
        }

        Ok(Self { steps })
    }

    pub fn describe(&self) -> String {
        self.steps
            .iter()
            .enumerate()
            .map(|(i, s)| {
                format!(
                    "{}. {} → {}{}",
                    i + 1,
                    s.src.display(),
                    s.dst.display(),
                    s.transfer
                        .as_ref()
                        .err()
                        .map(|e| format!(" · Blocked · {e}"))
                        .unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn ready(&self) -> bool {
        self.steps.iter().all(|s| s.transfer.is_ok())
    }
    pub fn len(&self) -> usize {
        self.steps.len()
    }
    pub fn omit(&mut self, i: usize) {
        if self.len() > 1 && i < self.len() {
            self.steps.remove(i);
        }
    }
    pub fn apply(self) -> (String, Option<Self>) {
        if !self.ready() {
            return (
                "Exclude blocked items before moving. No changes.".into(),
                None,
            );
        }
        let total = self.steps.len();
        let mut applied = 0usize;
        let mut reverse_steps = Vec::with_capacity(total);
        let mut iter = self.steps.into_iter();

        while let Some(Step { src, dst, transfer }) = iter.next() {
            match transfer.and_then(Transfer::apply) {
                Ok(reverse) => {
                    applied += 1;
                    reverse_steps.push(Step {
                        src: dst,
                        dst: src,
                        transfer: Ok(reverse),
                    });
                }
                Err(err) => {
                    let mut lines = vec![
                        format!("batch stopped after {applied}/{total} applied (no files deleted)"),
                        format!("failed: {} -> {}: {err}", src.display(), dst.display()),
                    ];
                    for done in &reverse_steps {
                        lines.push(format!("Completed · {}", done.src.display()));
                    }
                    let untouched: Vec<Step> = iter.collect();
                    if untouched.is_empty() {
                        lines.push("untouched: none".to_string());
                    } else {
                        lines.push(format!("untouched ({}):", untouched.len()));
                        for pending in untouched {
                            lines.push(format!(
                                "  {} -> {}",
                                pending.src.display(),
                                pending.dst.display()
                            ));
                        }
                    }
                    let reverse_batch = if reverse_steps.is_empty() {
                        None
                    } else {
                        reverse_steps.reverse();
                        Some(Self {
                            steps: reverse_steps,
                        })
                    };
                    return (lines.join("\n"), reverse_batch);
                }
            }
        }

        reverse_steps.reverse();
        (
            format!(
                "Verified {applied}/{total}\n{}",
                reverse_steps
                    .iter()
                    .map(|step| step.src.display().to_string())
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
            Some(Self {
                steps: reverse_steps,
            }),
        )
    }
}
#[test]
fn stop_and_reverse_verified_subset() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("ask-batch-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let mut pairs = vec![];
    for i in 0..4 {
        let src = root.join(format!("résumé {i}.txt"));
        fs::write(&src, [i]).unwrap();
        pairs.push((src, root.join(format!("target{i}"))));
    }
    let mut b = Batch::new(pairs.clone()).unwrap();
    b.omit(3);
    fs::write(&pairs[1].1, b"conflict").unwrap();
    let (msg, rev) = b.apply();
    assert!(msg.contains("untouched") && msg.contains("failed") && msg.contains("Completed"));
    assert_eq!(rev.unwrap().apply().0.lines().next(), Some("Verified 1/1"));
    for (i, (src, _)) in pairs.iter().enumerate() {
        assert_eq!(fs::read(src).unwrap(), [i as u8]);
    }
    assert_eq!(fs::read(&pairs[1].1).unwrap(), b"conflict");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn blocked_items_must_be_excluded() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("ask-exclusion-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let a = root.join("a");
    let b = root.join("b");
    let c = root.join("c");
    fs::write(&a, "alpha").unwrap();
    fs::write(&b, "beta").unwrap();
    let mut batch = Batch::new(vec![(a.clone(), b.clone()), (b.clone(), c)]).unwrap();
    assert!(!batch.ready() && batch.describe().contains("Blocked"));
    batch.omit(0);
    assert!(batch.ready());
    let reverse = batch.apply().1.unwrap();
    assert!(reverse.apply().1.is_some());
    assert_eq!(fs::read(&a).unwrap(), b"alpha");
    assert_eq!(fs::read(&b).unwrap(), b"beta");
    fs::remove_dir_all(root).unwrap();
}
