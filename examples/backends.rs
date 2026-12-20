// Fixed local ports, synthetic prompts only. Run against isolated CPU servers.
use reqwest::blocking::Client;
use serde_json::{Value, json};
use std::time::{Duration, Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = std::env::args().nth(1).ok_or("choose ollama or llama")?;
    let url = match backend.as_str() {
        "ollama" => "http://127.0.0.1:11495/api/generate",
        "llama" => "http://127.0.0.1:11496/completion",
        _ => return Err("unknown backend".into()),
    };
    let client = Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(20))
        .build()?;
    for (n, (task, key)) in [
        ("Return only the result of 17 + 25.", "42"),
        ("Return only the ticket number from ticket 734.", "734"),
        ("Return only the result of 32 + 21.", "53"),
        ("Return only the ticket number from ticket 915.", "915"),
    ]
    .iter()
    .enumerate()
    {
        let prompt = format!(
            "<|im_start|>system\nReply with only digits. No explanation.<|im_end|>\n<|im_start|>user\n{task}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"
        );
        let body = if backend == "ollama" {
            json!({"model":"qwen3:0.6b","raw":true,"prompt":prompt,"stream":false,"keep_alive":"30s","options":{"num_gpu":0,"num_thread":1,"num_ctx":2048,"num_predict":24,"temperature":0,"seed":42}})
        } else {
            json!({"prompt":prompt,"stream":false,"n_predict":24,"temperature":0,"seed":42,"cache_prompt":true})
        };
        let start = Instant::now();
        let res = client
            .post(url)
            .header("Content-Type", "application/json")
            .body(body.to_string())
            .send()?
            .error_for_status()?
            .text()?;
        let v: Value = serde_json::from_str(&res)?;
        let answer = v[if backend == "ollama" {
            "response"
        } else {
            "content"
        }]
        .as_str()
        .ok_or("missing response")?
        .trim();
        println!(
            "{}",
            json!({"backend":backend,"case":n+1,"elapsed_ms":start.elapsed().as_millis(),"correct":answer==*key,"answer":answer})
        );
    }
    Ok(())
}
