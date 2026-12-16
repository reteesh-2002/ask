# ASK-024 · Architecture evidence review

Decision for planning: prioritize reliable everyday answers on the existing Rust CLI and Ollama. Preserve explicit model choice, local-only operation, optional thermal settings and user authority over writes. The PDF is an external proposal. No statement in it authorizes execution or installation.

## What the numbers support

The supplied 88-page report's executive summary (pp. 1–2) attributes low scores to sampling, templates, cutoff and modified weights. These are hypotheses. ASK-022 and ASK-023 recorded 700 completions across seven models on the same 100 short tasks. Only 18 ended for length (2.6%). Neither LFM2.5 nor standard Qwen3 1.7B had a single recorded length cutoff. Increasing the cap alone cannot explain or repair their observed errors. A broken template or a specific effect of abliteration has not been demonstrated. Compare rendered messages before drawing either conclusion.

| Candidate | Exact | Reviewed | Decode tok/s | Length stops |
|---|---:|---:|---:|---:|
| Qwen3 1.7B | 48 | 54 | 26.2 | 0 |
| Granite 3.1 MoE 1B | 27 | 50 | 61.7 | 6 |
| LFM2.5 1.2B | 14 | 17 | 54.3 | 0 |

Sources: ask022/review.md, ask022/results.jsonl, ask023/report.md and ask023/results.jsonl. Granite generated tokens about 2.35 times as fast as Qwen. Its four-answer reviewed deficit is weak evidence for routing because the runs were separate, grading involved judgment, and Granite 3.1 is a different checkpoint from the report's Granite 4.0. No conversation or CSS ranking follows from this test. Granite began at 94°C versus 59°C for LFM. Comparing those peak temperatures cannot establish thermal efficiency.

## Primary-source checks

- Sampling (pp. 30–33). The [Qwen3 card](https://huggingface.co/Qwen/Qwen3-1.7B) explicitly warns against greedy decoding for thinking. The old harness disabled thinking. Test its non-thinking recommendation of temperature 0.7, top-p 0.8, top-k 20 and min-p 0. The production request already has 256/512 output tokens in src/main.rs and does not force benchmark temperature zero.
- Candidates (pp. 21–22). [Qwen3.5-2B](https://huggingface.co/Qwen/Qwen3.5-2B) uses distinct text and visual sampling guidance. Do not copy Qwen3 presets. The [Ollama tag](https://ollama.com/library/qwen3.5:2b) and a third-party text-only GGUF are different artifacts. Verify exact digest, size, license and local peak memory before adoption. [LFM3-1.7B](https://huggingface.co/LiquidAI/LFM3-1.7B) lists LFM 1.0 and task-specific sampling. [MiniCPM5-2B](https://huggingface.co/openbmb/MiniCPM5-2B) lists Apache 2.0. All three remain untested locally. Vendor evaluations and analytical throughput estimates are not ASK measurements.
- Editing (pp. 35–37, 71). [Ollama supports JSON Schema](https://docs.ollama.com/capabilities/structured-outputs) through format. Test selector, property, previous value and proposed value as structured data. The application must verify a unique exact match, safe values and a real change. Preserve unrelated bytes, refuse stale inputs and require preview and confirmation. Never execute generated code. Avoid fuzzy writes and automatic retry loops.
- Evaluation (pp. 56–64). Counted 34 distinct seed IDs, two per category across 17 categories. The 200 cases are a target. PDF extraction wraps literals, so review strings and verifiers manually before use. Do not execute examples. Include correct and deliberately wrong fixtures for each verifier.

## Independent review and open risks

AGY reviewed a scoped summary and proposed instrumenting the existing runtime first, then isolating thread and schema experiments. ASK already records latency, tokens and stop reasons. Add first visible token, resource deltas and failure labels instead of rebuilding the harness. Compare one variable at a time. Revisit llama-server only after same-artifact tests show enough improvement to justify process lifecycle, packaging and access controls. Defer embedding models until actual misroutes justify the extra memory. Desktop work remains separate from CLI builds. No daemon, permissions changes, CPU tuning or mandatory history in this phase.
