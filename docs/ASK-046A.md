# ASK-046A · Document performance

Prioritize fewer model calls on the CPU laptop. Keep the document in memory and preserve the original text for Deep processing. No downloads, system tuning, remote inference or persistent text cache.

| Step | Scope | Evidence required |
|---|---|---|
| A1 · Selection modes | src/main.rs, src/selection.rs, src/retrieval.rs, desktop/src | Instant runs offline. Balanced targets 3–8 summary calls on the large report. Deep, rewrite and translation preserve coverage. Verify CLI and overlay. |
| A2 · Ranking quality | src/retrieval.rs, tests, research/ask046a | TF-IDF, duplicate suppression, regional coverage, BM25 question retrieval. Compare against Deep using held-out facts, rare terms, contradictions and multilingual cases. |
| A3 · Reuse | desktop/src, tests | Measure repeated requests. Cache only successful results in the current selection session. Invalidate on selection, model, mode or prompt changes, clear and exit. No disk cache. |
| A4 · CPU and runtime | examples/bench.rs, examples/runtime.rs, examples/support/, research/ask046a | Use ASK-038 paired trials for threads, context and warm model retention. Compare Ollama with llama-server under identical settings once available. Check RSS, swap, temperatures, latency and quality before changing defaults. |
| A5 · Specialist models | research/ask046a | Evaluate translation and correction candidates against installed models. Verify licensing, CPU cost and meaning preservation before proposing downloads. |

Keep ASK-046 permissions work and ASK-050 backend decisions distinct. Revert to Deep if ranking omits critical facts. Report preview budgets separately from live timings.

## Preview results · 17 Dec 2026

Use Super + A and choose the mode in the top bar. [Desktop preview](../research/ask046a/modes.png). For CLI use `target/release/ask --selection --speed balanced --model auto Summarize < report.md`. Add `--preview` to inspect the input budget without generation.

| Mode | 160,135-byte report | Live result |
|---|---|---|
| Instant | Local highlights or BM25 matches for a question ending in ? | 1.8 ms, one CLI sample, no model |
| Balanced | Six ranked groups, 5,940 bytes of source before formatting | 6 Granite calls, 20.7 s, 9 nonempty lines matching the source |
| Deep | 97 planned groups, all 160,135 bytes | Preview only, elapsed time unknown |

Single-machine observations, no claim about relative wall time versus Deep. Instant is extraction only. Balanced ranks long summaries and explanations using TF-IDF and regional coverage. Long questions ending in ? use BM25. Exact duplicates are suppressed. Source matches establish provenance, not completeness or relevance. Rewrites, translations and other instructions retain the complete input. Use Deep for exhaustive questions. The desktop reuses the last successful selection result up to 256 KiB in RAM. A different prompt, model, mode, Clear or closing the overlay drops it.

A1–A3 preview built. 77 CLI and 10 desktop/socket tests passed plus targeted Clippy. Wider accuracy and cache timing studies remain. A4 results below. A5 remains open. No runtime installations or model downloads.

## A4 · [Runtime measurements](../research/ask046a/runtime.md)

44 correct responses. Thermal stop before the final four requests. Keep defaults. A5 specialist model evaluation can proceed independently of sustained CPU testing.

## A5 · [Specialist review and test plan](../research/ask046a/specialists.md)

Research complete. Performance and quality remain unverified.
