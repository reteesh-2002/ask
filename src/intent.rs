const KEYWORDS: [&str; 7] = [
    "memory",
    "available",
    "usage",
    "battery",
    "uptime",
    "network",
    "processes",
];

fn is_edit_one(a: &[char], b: &str) -> bool {
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    if a.len() == b.len() {
        let diffs: Vec<_> = a
            .iter()
            .zip(&b)
            .enumerate()
            .filter_map(|(i, (x, y))| (x != y).then_some(i))
            .collect();
        return match diffs.as_slice() {
            [_] => true,
            [i, j] => *j == i + 1 && a[*i] == b[*j] && a[*j] == b[*i],
            _ => false,
        };
    }
    let (short, long) = if a.len() < b.len() {
        (a, b.as_slice())
    } else {
        (b.as_slice(), a)
    };
    let (mut i, mut j, mut skipped) = (0, 0, false);
    while i < short.len() && j < long.len() {
        if short[i] == long[j] {
            i += 1;
            j += 1;
        } else if skipped {
            return false;
        } else {
            skipped = true;
            j += 1;
        }
    }
    true
}

fn fix_token(tok: &str) -> String {
    if !tok.bytes().all(|b| b.is_ascii_alphabetic()) || KEYWORDS.contains(&tok) {
        return tok.to_string();
    }
    let chars: Vec<char> = tok.chars().collect();
    for kw in KEYWORDS {
        if is_edit_one(&chars, kw) {
            return kw.to_string();
        }
    }
    tok.to_string()
}

pub fn normalize(q: &str) -> String {
    q.chars()
        .map(|c| {
            if matches!(c, ',' | '?' | '!' | '.') {
                ' '
            } else {
                c
            }
        })
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .map(fix_token)
        .collect::<Vec<_>>()
        .join(" ")
}

// Only used for explicit measurement requests. A conflicting model choice must not trigger a read.
pub fn compatible(request: &str, tool: &str) -> bool {
    let request = normalize(request);
    let hints = [
        ("ram", &["ram", "memory", "mem"][..]),
        ("cpu", &["cpu", "processor", "cores"]),
        ("disk", &["disk", "storage", "filesystem", "drive", "ssd"]),
        ("battery", &["battery", "charging", "charge"]),
        (
            "network",
            &[
                "network",
                "sent",
                "received",
                "traffic",
                "downloaded",
                "uploaded",
                "transferred",
            ],
        ),
        (
            "uptime",
            &[
                "uptime",
                "boot",
                "booted",
                "reboot",
                "rebooted",
                "restart",
                "restarted",
            ],
        ),
        ("processes", &["processes", "tasks", "process"]),
    ];
    let mut matches = hints
        .iter()
        .filter(|(_, words)| request.split_whitespace().any(|w| words.contains(&w)))
        .map(|(name, _)| *name);
    match matches.next() {
        Some(name) => name == tool && matches.next().is_none(),
        None => true,
    }
}
pub fn ram_question(key: &str) -> bool {
    let words = key
        .split_whitespace()
        .map(|word| match word {
            "avilable" | "availble" | "avaliable" | "avaiable" => "available",
            "memory" => "ram",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(" ");
    let q = words
        .strip_prefix("i mean ")
        .or_else(|| words.strip_prefix("i amen "))
        .unwrap_or(&words);
    let q = q
        .strip_suffix(" right now")
        .or_else(|| q.strip_suffix(" now"))
        .unwrap_or(q);
    let q = q
        .strip_prefix("how much ")
        .or_else(|| q.strip_prefix("what is "))
        .or_else(|| q.strip_prefix("what's "))
        .unwrap_or(q);
    let q = q.strip_prefix("my ").unwrap_or(q);
    let q = q
        .strip_suffix(" do i have")
        .or_else(|| q.strip_suffix(" do i have left"))
        .unwrap_or(q);
    matches!(
        q,
        "ram"
            | "ram kitni hai"
            | "kitni ram hai"
            | "ram kitna hai"
            | "ram kitni free hai"
            | "ram kitna free hai"
            | "kitni ram free hai"
            | "kitna ram free hai"
            | "ram kitni available hai"
            | "abhi kitni ram free hai"
            | "kitni ram bachi hai"
            | "ram usage"
            | "ram used"
            | "used ram"
            | "ram am i using"
            | "ram is in use"
            | "ram is being used"
            | "ram do i have available"
            | "ram available"
            | "available ram"
            | "free ram"
            | "ram free"
            | "ram is free"
            | "ram is available"
            | "ram is now available"
            | "ram is currently available"
            | "ram is available to me"
            | "total ram"
            | "full ram"
            | "total full ram"
            | "ram total"
            | "physical ram"
            | "system ram"
            | "total system ram"
            | "ram is installed"
    )
}

#[cfg(test)]
mod tests {
    use super::normalize;
    #[test]
    fn incompatible_readings() {
        assert!(!super::compatible(
            "how many bytes received and sent?",
            "ram"
        ));
        assert!(super::compatible(
            "how many bytes received and sent?",
            "network"
        ));
        assert!(!super::compatible("both RAM and CPU", "cpu"));
    }

    #[test]
    fn normalizes_case_and_punctuation() {
        assert_eq!(normalize("  Memory, USAGE?! "), "memory usage");
        assert_eq!(normalize("battery/uptime;"), "battery/uptime;");
    }

    #[test]
    fn corrects_single_typo_only() {
        assert_eq!(
            normalize("memry avilable usge batery uptim netwrk proceses"),
            "memory available usage battery uptime network processes"
        );
        assert_eq!(normalize("memori memoryy"), "memory memory");
        assert_eq!(normalize("meyoyy"), "meyoyy");
        assert_eq!(normalize("memoyy"), "memory");
    }

    #[test]
    fn preserves_unrelated_tokens() {
        assert_eq!(
            normalize("show my kernel status 42"),
            "show my kernel status 42"
        );
        assert_eq!(normalize("process memories"), "process memories");
    }
}
