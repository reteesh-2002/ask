# ASK-023 · CPU comparison

| Model | Exact /100 | Reviewed /100 | Mean ms | Decode tok/s | Peak RSS MiB | System CPU | CPU start → peak |
|---|---:|---:|---:|---:|---:|---:|---:|
| LiquidAI LFM2.5 1.2B Q4_K_M |14|17|425|54.3|853|19%|59 → 96°C|
| IBM Granite 3.1 MoE 1B |27|50|285|61.7|1562|18.5%|94 → 95°C|

Ollama CPU only, 2 threads, 2048 context, 32 output tokens, deterministic settings. Same 100 synthetic questions as ASK-022, one independent turn each. Results include loading. Six Granite completions hit the cap, none on LFM. Package temperatures began at different levels. CPU is system-wide. RSS sums Ollama and llama-server, sampled every 300 ms. The prior Qwen3 1.7B run scored 48 exact and 54 reviewed at 26.2 tok/s. This was a separate run.

AGY supplied the meter and reviewed strict misses. Codex ran trials and adjudicated. Additional LFM credits 23, 69, 82. Additional Granite credits 3, 4, 18, 24, 25, 28, 29, 30, 42, 49, 51, 52, 54, 55, 58, 63, 71, 73, 74, 75, 94, 99, 100. Credit explicit correct examples even with unnecessary surrounding syntax. Exclude truncated responses, unexplained numeric prefixes and over-specific selectors. Semantic grading is judgment-based. The shared instruction to use digits may bias small models toward numeric responses. These results cover short answers only.
