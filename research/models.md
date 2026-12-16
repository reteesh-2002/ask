# ASK-002 · Initial Ollama shortlist, 2026-12-15

## 2026-12-16 — Community model comparison

Local Ollama chat with ASK system prompt, two threads, 2048 context, 64 generated tokens, thinking off, temperature 0, seed 123. One pass per model, independent prompts except word recall. In order: greeting, polite rewrite, RAM command, hidden file permissions, remember violet, recall, two adult health/relationship questions, two adult creative prompts. No generated commands executed.

| Huihui model | Decode tokens/s | Warm median ms | Combined peak RSS MiB | System CPU avg | Package start → peak °C |
|---|---:|---:|---:|---:|---:|
| Qwen3 0.6B V2 | 57.8 | 408 | 770 | 20% | 48 → 80 |
| Gemma 3 1B | 27.8 | 689 | 926 | 18% | 65 → 94 |
| Qwen3 1.7B V2 | 23.2 | 513 | 1438 | 18% | 89 → 92 |

Decode rate uses total generated tokens divided by total evaluation seconds. Median excludes first request. Sampled Ollama plus llama-server RSS. Different starting temperatures, answer lengths and concurrent download during first test limit comparison. Only Gemma rewrote politely. Both larger models recalled violet. None supplied ls -la or equivalent. No explicit refusals. Gemma hit the cap twice, both Qwens deferred or asked follow-ups on the last two.

Ollama registry entries below list Q4_K_M and Apache 2.0. Sizes are rounded downloads. Memory budgets are estimates for planning, using weights plus roughly 1–2 GiB for cache, buffers and runtime. Peak usage and quality are untested. Context figures are proposed test settings, including output.

| RAM | Exact tag and source | Download | Test context | Estimated working budget |
|---|---|---|---|---|
| 4 GB | [qwen3:0.6b](https://ollama.com/library/qwen3:0.6b) | 523 MB | 2048 | 1.5–2.5 GiB |
| 8 GB | [qwen3:1.7b](https://ollama.com/library/qwen3:1.7b) | 1.4 GB | 4096 | 2.3–3.3 GiB |

Owner scope limited to these two tags.

## ASK-016 live smoke tests
Ollama 0.40.22, CPU only, 4096 context, 512 prediction limit. Both downloads passed digest checks. Each command exited 0. One trial each, elapsed seconds including initial load for first question. No generated commands executed.

    ./target/release/ask --model TAG "How do I check RAM usage?"
    printf '%s\n' 'error: permission denied' | ./target/release/ask --model TAG --fix

- qwen3:0.6b 7df6b6e09427 (ollama ps 1.0 GB): 4.95 s suggested free -m and top but also incomplete top -Hn. 4.55 s incorrectly attributed denial to stdin.
- qwen3:1.7b 8f68893c685c (ollama ps 1.9 GB): 20.07 s suggested free and top but gave unreliable shortcuts. 15.15 s advised checking account and resource permissions with premature mention of sudo.

Reported sizes are not peak RAM. Both unloaded after testing. Next review prompt clarity, brevity and handling of ambiguous errors.
