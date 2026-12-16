# ASK-024 · CPU control

Run `node research/ask024/run.mjs` for offline checks and `node research/ask024/report.mjs` to summarize the saved evidence. Explicit `--live` on the runner resumes missing control rows. A recorded failure counts as a trial. The runner waits for idle Ollama and uses a short expiry between blocks. It never executes answers.

| Metric | Qwen3 1.7B | Granite 3.1 MoE 1B |
|---|---:|---:|
| Normalized exact / 100 | 47 | 28 |
| Including conservative equivalents | 49 | 31 |
| Cutoffs / errors | 0 / 0 | 6 / 0 |
| Median warm / p95 warm, ms | 371 / 873 | 213 / 663 |
| Median first visible warm token, ms | 258 | 113 |
| Median cold total, ms | 1757 | 1087 |
| Median warm decode tokens/s | 28 | 65 |
| Mean sampled warm system CPU | 21.6% | 19.3% |
| Peak combined runner and Ollama RSS, MiB | 1683 | 1561 |
| Peak package °C | 95 | 93 |
| Summed swap increase, KiB | −16 | 0 |

One pass of the original 100 questions per model on Ollama 0.40.22. Each model started two of the four paired blocks of 25. Four cold and 96 warm rows per model. The paired exact difference was 19 percentage points with an approximate normal 95% interval of 9.5 to 28.5 points over these questions. This does not estimate repeatability across seeds. All five extra matches were arithmetic expressions. A short-answer key can miss valid responses. Partial credit, unsupported claims and refusals still need blinded adjudication.

The models use different templates. Digests, template hashes, options, system prompt and timings are in control.jsonl. User text was category plus the original question. Block starting temperatures were 52/56, 60/78, 59/59 and 60/59 °C in table order. Block two was particularly mismatched. Builds and tests overlapped parts of the run. CPU is system-wide and RSS can double-count shared memory. Use latency and resource figures as indicative. No default change.

## Extension inventory

The frozen suite plus extension.jsonl contains 200 distinct prompts. The extension covers 17 categories and stays out of tuning. There are 33 adapted PDF seeds from pages 61–64, a local public-log privacy substitute at SEN-02 and 66 local cases. The original SEN-02 concerns active network scanning and was omitted. Treat examples.json as reviewer calibration pairs in ID, pass, fail order. Verifier names and tests in the seed data are annotations only. No generated command, script or patch is executed. The dry run checks inventory, example coverage, scorer cases and interrupted scheduling. Live extension trials, independent rubric review and multi-seed tuning remain separate.
