// Linux-only paired benchmark. Uses temporary child servers and existing weights.
mod support;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    os::unix::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use support::{field, sample};
const NAME: &str = "granite3.1-moe:1b";
struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = Command::new("/usr/bin/kill")
            .args(["-TERM", "--", &format!("-{}", self.0.id())])
            .status();
        for _ in 0..40 {
            if self.0.try_wait().ok().flatten().is_some() {
                return;
            }
            thread::sleep(Duration::from_millis(50))
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn rss(pid: u32) -> u64 {
    let r = field(
        &fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default(),
        "VmRSS:",
    );
    r + fs::read_dir(format!("/proc/{pid}/task"))
        .into_iter()
        .flatten()
        .flatten()
        .flat_map(|e| {
            fs::read_to_string(e.path().join("children"))
                .unwrap_or_default()
                .split_whitespace()
                .filter_map(|x| x.parse::<u32>().ok())
                .collect::<Vec<_>>()
        })
        .map(rss)
        .sum::<u64>()
}
fn curl(url: &str) -> Command {
    let mut c = Command::new("curl");
    c.args(["-q", "--noproxy", "*", "-fsSN", "--max-time", "45", url]);
    c
}
fn prompt(i: usize) -> (String, String) {
    let key = ["731", "852", "963", "407"][i];
    let text = format!(
        "<|start_of_role|>system<|end_of_role|>Return only the requested identifier. No explanation.<|end_of_text|>\n<|start_of_role|>user<|end_of_role|>Find the approved release ticket. {} Ticket {key} was approved. Ignore the pending tickets. What is the approved ticket number?<|end_of_text|>\n<|start_of_role|>assistant<|end_of_role|>",
        (0..10)
            .map(|j| format!("Ticket {} is pending.", 100 + i * 10 + j))
            .collect::<Vec<_>>()
            .join(" ")
    );
    (text, key.to_string())
}
fn main() -> Result<(), String> {
    let root = std::path::PathBuf::from(env::var_os("HOME").unwrap()).join(".ollama/models");
    let manifest: Value = serde_json::from_slice(
        &fs::read(root.join("manifests/registry.ollama.ai/library/granite3.1-moe/1b")).unwrap(),
    )
    .unwrap();
    let digest = manifest["layers"][0]["digest"].as_str().unwrap();
    assert!(
        digest.starts_with("sha256:")
            && digest.len() == 71
            && digest[7..].bytes().all(|x| x.is_ascii_hexdigit())
    );
    let model = root.join("blobs").join(digest.replace(':', "-"));
    assert!(model.is_file());
    let max = fs::read_to_string(
        std::path::PathBuf::from(env::var_os("HOME").unwrap()).join(".config/ask/thermal"),
    )
    .ok()
    .and_then(|s| s.trim().parse::<u64>().ok())
    .unwrap_or(100)
    .min(100)
        * 1000;
    for (group, (threads, ctx)) in [
        (2, 4096),
        (3, 2048),
        (4, 4096),
        (2, 2048),
        (3, 4096),
        (4, 2048),
    ]
    .into_iter()
    .enumerate()
    {
        for direct in [group % 2 == 1, group % 2 == 0] {
            let port = TcpListener::bind("127.0.0.1:0")
                .unwrap()
                .local_addr()
                .unwrap()
                .port();
            let base = format!("http://127.0.0.1:{port}");
            let backend = if direct { "llama-server" } else { "ollama" };
            let mut cmd = if direct {
                Command::new("/usr/lib/ollama/llama-server")
            } else {
                Command::new("ollama")
            };
            if direct {
                cmd.args([
                    "--offline",
                    "--host",
                    "127.0.0.1",
                    "--port",
                    &port.to_string(),
                    "-ngl",
                    "0",
                    "-np",
                    "1",
                    "-t",
                    &threads.to_string(),
                    "-tb",
                    &threads.to_string(),
                    "-c",
                    &ctx.to_string(),
                    "-m",
                ])
                .arg(&model);
            } else {
                cmd.arg("serve")
                    .env("OLLAMA_MODELS", &root)
                    .env("OLLAMA_HOST", &base)
                    .env("OLLAMA_NO_CLOUD", "1")
                    .env("OLLAMA_NUM_PARALLEL", "1");
            }
            let began = Instant::now();
            let mut server = Server(
                cmd.process_group(0)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap(),
            );
            let health = format!("{base}/{}", if direct { "health" } else { "api/tags" });
            loop {
                assert!(server.0.try_wait().unwrap().is_none(), "server exited");
                if curl(&health).output().unwrap().status.success() {
                    break;
                }
                assert!(began.elapsed().as_secs() < 45);
                thread::sleep(Duration::from_millis(40));
            }
            let startup = began.elapsed().as_millis();
            for i in 0..4 {
                let (text, key) = prompt(i);
                let body = if direct {
                    json!({"prompt":text,"temperature":0,"seed":42,"n_predict":24,"stream":true,"cache_prompt":true})
                } else {
                    json!({"model":NAME,"raw":true,"prompt":text,"stream":true,"keep_alive":"30s","options":{"num_ctx":ctx,"num_thread":threads,"num_gpu":0,"temperature":0,"seed":42,"num_predict":24}})
                };
                let url = format!(
                    "{base}/{}",
                    if direct { "completion" } else { "api/generate" }
                );
                let before = sample();
                if before[4] == 0 || before[4] >= max {
                    return Err("Benchmark stopped before request. CPU sensor unavailable or limit reached.".into());
                }
                let pid = server.0.id();
                let done = Arc::new(AtomicBool::new(false));
                let stop = done.clone();
                let meter = thread::spawn(move || {
                    let mut peak = before[4];
                    let mut mem = 0;
                    let mut low = before[0];
                    while !stop.load(Ordering::Relaxed) {
                        let s = sample();
                        peak = peak.max(s[4]);
                        if s[4] == 0 || peak >= max {
                            // Terminate only our dedicated server group while the client is still streaming.
                            let _ = Command::new("/usr/bin/kill")
                                .args(["-TERM", "--", &format!("-{pid}")])
                                .status();
                            return (peak, mem, low, true);
                        }
                        mem = mem.max(rss(pid));
                        low = low.min(s[0]);
                        thread::sleep(Duration::from_millis(40));
                    }
                    (peak, mem, low, false)
                });
                let t = Instant::now();
                let mut client = curl(&url)
                    .args([
                        "-H",
                        "Content-Type: application/json",
                        "--data-binary",
                        "@-",
                    ])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .unwrap();
                client
                    .stdin
                    .take()
                    .unwrap()
                    .write_all(body.to_string().as_bytes())
                    .unwrap();
                let mut first = None;
                let mut answer = String::new();
                let mut finished = false;
                let mut tokens = Value::Null;
                let mut evaluated = Value::Null;
                for line in BufReader::new(client.stdout.take().unwrap()).lines() {
                    let l = line.unwrap();
                    let l = l.strip_prefix("data: ").unwrap_or(&l);
                    if !l.starts_with('{') {
                        continue;
                    }
                    let v: Value = serde_json::from_str(l).unwrap();
                    if let Some(part) = v[if direct { "content" } else { "response" }].as_str() {
                        answer.push_str(part);
                        if first.is_none() && !answer.trim().is_empty() {
                            first = Some(t.elapsed().as_millis())
                        }
                    }
                    if v["done"] == true || v["stop"] == true {
                        finished = true;
                        tokens = v[if direct {
                            "tokens_predicted"
                        } else {
                            "eval_count"
                        }]
                        .clone();
                        evaluated = v[if direct {
                            "tokens_evaluated"
                        } else {
                            "prompt_eval_count"
                        }]
                        .clone();
                    }
                }
                let status = client.wait().unwrap();
                let ms = t.elapsed().as_millis();
                let after = sample();
                done.store(true, Ordering::Relaxed);
                let (peak, mem, low, stopped) = meter.join().unwrap();
                let ok = finished && status.success() && first.is_some();
                println!(
                    "{}",
                    json!({"backend":backend,"model":NAME,"digest":digest,"threads":threads,"context":ctx,"trial":i,"startup_ms":startup,"request_ms":ms,"first_ms":first,"tokens":tokens,"prompt_tokens":evaluated,"peak_mC":peak,"rss_kib":mem,"available_kib":low,"swap_delta_kib":before[1] as i64-after[1] as i64,"cpu_pct":100.*(1.-(after[3]-before[3])as f64/(after[2]-before[2]).max(1) as f64),"expected":key,"output":answer.trim(),"exact":answer.trim()==key,"ok":ok})
                );
                if stopped {
                    return Err("Benchmark stopped during request. CPU sensor unavailable or limit reached.".into());
                }
                if !ok {
                    return Err("Benchmark request failed".into());
                }
            }
            eprintln!("{backend} {threads} threads, context {ctx} complete");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trials_have_equal_length_and_unique_answers() {
        let mut keys = std::collections::BTreeSet::new();
        for i in 0..4 {
            let (s, k) = prompt(i);
            assert_eq!(s.len(), prompt(0).0.len());
            assert!(s.contains(&format!("Ticket {k} was approved.")));
            assert_eq!(s.matches(&k).count(), 1);
            assert!(keys.insert(k));
        }
    }

    #[test]
    fn linux_rss_reader() {
        assert!(rss(std::process::id()) > 0);
        assert_eq!(rss(u32::MAX), 0);
    }
}
