**ASK-022 Final** (sequential, 100 prompts/model, strict match, 32-token cap, 0 errors)

| Model | Hits (/100) | Mean (ms) | p95 (ms) | tok/s | Cutoffs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Qwen3 1.7B | 48 | 445 | 814 | 26.2 | 0 |
| Qwen3 1.7B (Abliterated) | 33 | 490 | 1258 | 25.8 | 3 |
| Gemma 3 1B (Abliterated) | 25 | 656 | 1049 | 30.8 | 2 |
| Qwen3 0.6B | 5 | 180 | 285 | 66.2 | 3 |
| Qwen3 0.6B (Abliterated) | 4 | 179 | 424 | 68.9 | 4 |

**Best choice:** **Qwen3 1.7B** leads cleanly at 48/100 strict hits with 0 cutoffs and tighter tail latency (814 ms p95) than other 1B+ models. Both 0.6B models are ~2.5x faster (~180 ms mean) but score only 4–5/100.

**Limitations:** Single sequential run only (no variance or concurrency data). Strict-match evaluation capped at 32 tokens across Linux, Git, math, logic, Python, web extraction, and text knowledge should not be generalized to open-ended chat.
