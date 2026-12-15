# ASK-002 · Initial Ollama shortlist, 2026-12-15

Ollama registry entries below list Q4_K_M and Apache 2.0. Sizes are rounded downloads. Memory budgets are estimates for planning, using weights plus roughly 1–2 GiB for cache, buffers and runtime. Peak usage and quality are untested. Context figures are proposed test settings, including output.

| RAM | Exact tag and source | Download | Test context | Estimated working budget |
|---|---|---|---|---|
| 4 GB | [qwen3:0.6b](https://ollama.com/library/qwen3:0.6b) | 523 MB | 2048 | 1.5–2.5 GiB |
| 8 GB | [qwen3:1.7b](https://ollama.com/library/qwen3:1.7b) | 1.4 GB | 4096 | 2.3–3.3 GiB |
| 16 GB | [qwen3:4b](https://ollama.com/library/qwen3:4b) | 2.5 GB | 4096 | 3.3–4.3 GiB |
| 32 GB | [qwen3:8b](https://ollama.com/library/qwen3:8b) | 5.2 GB | 4096 | 5.8–6.8 GiB |

Host snapshot 15 GiB total, 6 GiB available. Start with 1.7B for headroom. Compare 4B if quality is insufficient and memory allows. Recheck free memory before loading. Skip 4 GB trials under pressure. Check thinking behavior under the current 512 output token limit. Other families, llama.cpp compatibility and template verification remain pending. No inference or download yet.
