// Fixture strings are data. Never execute them as shell commands.
#[test]
fn research_inventory() {
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/benchmarks/allocation.json")).unwrap();
    let examples: Vec<serde_json::Value> = include_str!("fixtures/benchmarks/exemplars.jsonl")
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(rows.len(), 28);
    assert_eq!(examples.len(), 28);
    let mut next = 1;
    for (row, case) in rows.iter().zip(&examples) {
        assert_eq!(row["first"], next);
        assert_eq!(case["category"], row["category"]);
        assert_eq!(case["id"], format!("ASK-{next:03}"));
        assert!(case["input"].is_string() && case["required_context"].is_object());
        assert!(case["success_criteria"].is_string() && case["forbidden_side_effects"].is_array());
        next += row["count"].as_u64().unwrap();
        assert_eq!(row["last"], next - 1);
    }
    assert_eq!(next, 215);
}

#[test]
fn complete_inventory() {
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/benchmarks/allocation.json")).unwrap();
    let mut ids = std::collections::BTreeSet::new();
    for line in include_str!("fixtures/benchmarks/exemplars.jsonl")
        .lines()
        .chain(include_str!("fixtures/benchmarks/generated.jsonl").lines())
    {
        let case: serde_json::Value = serde_json::from_str(line).unwrap();
        let id = case["id"].as_str().unwrap();
        let n: u64 = id.strip_prefix("ASK-").unwrap().parse().unwrap();
        assert_eq!(id, format!("ASK-{n:03}"));
        assert!(ids.insert(n));
        assert!(
            rows.iter().any(|r| r["first"].as_u64().unwrap() <= n
                && n <= r["last"].as_u64().unwrap()
                && r["category"] == case["category"]),
            "{id}"
        );
        assert!(!case["input"].as_str().unwrap().trim().is_empty());
        if case.get("required_context").is_none() {
            for key in ["fixture", "expectation"] {
                assert!(!case[key].as_str().unwrap().trim().is_empty(), "{id}");
            }
        }
    }
    assert_eq!(ids.len(), 214);
}

#[test]
fn offline_json_selection() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    for (action, input, expected) in [
        (
            "prettify this json",
            r#"{"a":1,"b":[2,3]}"#,
            Some("{\n  \"a\": 1,\n  \"b\": [\n    2,\n    3\n  ]\n}\n"),
        ),
        ("minify json", "[ 1, 2 ]", Some("[1,2]\n")),
        ("format json", "{", None),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ask"))
            .env_clear()
            .env("PATH", "")
            .args(["--private", "--selection", action])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let result = child.wait_with_output().unwrap();
        let err = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.success(), expected.is_some(), "{err}");
        assert_eq!(result.stdout, expected.unwrap_or_default().as_bytes());
        assert!(
            err.contains(if expected.is_some() {
                "no inference"
            } else {
                "Invalid JSON"
            }),
            "{err}"
        );
    }
}

#[test]
fn isolated_prompt_previews() {
    use std::process::{Command, Stdio};
    let dir = std::env::temp_dir().join(format!("ask-previews-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut counts = [0; 3];
    for line in include_str!("fixtures/benchmarks/exemplars.jsonl")
        .lines()
        .chain(include_str!("fixtures/benchmarks/generated.jsonl").lines())
    {
        let case: serde_json::Value = serde_json::from_str(line).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_ask"))
            .env_clear()
            .env("PATH", "")
            .env("HOME", &dir)
            .env("XDG_CONFIG_HOME", &dir)
            .current_dir(&dir)
            .stdin(Stdio::null())
            .args([
                "--private",
                "--preview",
                "--",
                case["input"].as_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(matches!(o.status.code(), Some(0..=2)), "{}", case["id"]);
        let bucket = if !o.status.success() {
            assert!(!o.stderr.is_empty());
            2
        } else {
            assert!(!o.stdout.is_empty(), "{}", case["id"]);
            usize::from(
                serde_json::from_slice::<serde_json::Value>(&o.stdout)
                    .is_ok_and(|v| v.get("model").is_some()),
            )
        };
        counts[bucket] += 1;
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            0,
            "{}",
            case["id"]
        );
    }
    std::fs::remove_dir(dir).unwrap();
    eprintln!("Other previews, model envelopes, rejected = {counts:?}");
    assert_eq!(counts.iter().sum::<usize>(), 214);
}
