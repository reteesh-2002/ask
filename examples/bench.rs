mod support;
use support::sample;
// Run against a dedicated, CPU-only local Ollama instance.
use serde_json::{Value, json};
use std::{
    io::Write,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
fn main() {
    let models = std::env::args().skip(1).collect::<Vec<_>>();
    assert!(!models.is_empty(), "supply installed model names");
    let tags: Value = serde_json::from_slice(
        &Command::new("curl")
            .args([
                "-q",
                "-fsS",
                "--noproxy",
                "*",
                "--max-time",
                "5",
                "http://127.0.0.1:11495/api/tags",
            ])
            .output()
            .unwrap()
            .stdout,
    )
    .expect("Start dedicated Ollama on port 11495");
    for model in models {
        let tag = tags["models"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["name"] == model && v.get("remote_host").is_none())
            .expect("local model missing");
        for threads in 2..=4 {
            for (i, (prompt, key)) in [
                ("Reply with only the sum of 17 and 25.", "42"),
                (
                    "Extract only the ticket number from: resolved ticket 734 yesterday.",
                    "734",
                ),
                (
                    "Return only the Linux command to show human readable RAM usage.",
                    "free -h",
                ),
                (
                    "kal meeting 5 baje hai. Return only the hour as a digit.",
                    "5",
                ),
            ]
            .iter()
            .enumerate()
            {
                let body = json!({"model":model,"prompt":prompt,"stream":false,"think":false,"keep_alive":if i==3{"0s"}else{"30s"},"options":{"num_gpu":0,"num_thread":threads,"num_ctx":2048,"num_predict":40,"seed":42}});
                let start = sample();
                let now = Instant::now();
                let mut low = start[0];
                let mut peak = start[4];
                let mut child = Command::new("curl")
                    .args([
                        "-q",
                        "-sS",
                        "--noproxy",
                        "*",
                        "--max-time",
                        "60",
                        "-H",
                        "Content-Type: application/json",
                        "--data-binary",
                        "@-",
                        "http://127.0.0.1:11495/api/generate",
                    ])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .unwrap();
                child
                    .stdin
                    .take()
                    .unwrap()
                    .write_all(body.to_string().as_bytes())
                    .unwrap();
                while child.try_wait().unwrap().is_none() {
                    let a = sample();
                    low = low.min(a[0]);
                    peak = peak.max(a[4]);
                    thread::sleep(Duration::from_millis(100));
                }
                let out = child.wait_with_output().unwrap();
                let end = sample();
                let elapsed = now.elapsed().as_millis();
                let v: Value = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
                let answer = v["response"].as_str().unwrap_or("").trim();
                println!(
                    "{}",
                    json!({"model":model,"digest":tag["digest"],"threads":threads,"trial":i,"case":prompt,"expected":key,"answer":answer,"exact":answer==*key,"error":v["error"],"exit":out.status.code(),"ms":elapsed,"load_ns":v["load_duration"],"tokens":v["eval_count"],"reason":v["done_reason"],"min_available_kib":low,"swap_delta_kib":start[1] as i64-end[1] as i64,"system_cpu_pct":100.*(1.-(end[3]-start[3]) as f64/(end[2]-start[2]).max(1) as f64),"package_mC":peak})
                );
                assert!(out.status.success() && v["done"] == true, "backend failed");
            }
        }
    }
}
