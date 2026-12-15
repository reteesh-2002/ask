# ASK-002 · Initial Ollama shortlist, 2026-12-15

Ollama registry entries below list Q4_K_M and Apache 2.0. Sizes are rounded downloads. Memory budgets are estimates for planning, using weights plus roughly 1–2 GiB for cache, buffers and runtime. Peak usage and quality are untested. Context figures are proposed test settings, including output.

| RAM | Exact tag and source | Download | Test context | Estimated working budget |
|---|---|---|---|---|
| 4 GB | [qwen3:0.6b](https://ollama.com/library/qwen3:0.6b) | 523 MB | 2048 | 1.5–2.5 GiB |
| 8 GB | [qwen3:1.7b](https://ollama.com/library/qwen3:1.7b) | 1.4 GB | 4096 | 2.3–3.3 GiB |

Owner scope for this laptop: only the two tags above. Start with 0.6B, unload it before 1.7B, and recheck available RAM before each run. Use the same 4096 context setting for both CLI smoke tests if memory allows. Check thinking behavior under the 512 output token limit. No inference or download yet.
