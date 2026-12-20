# ASK-046A · CPU and runtime comparison

**Keep Ollama and the two-thread default.** At 4,096 context the fastest warm results were nearly identical across backends. Four threads cut Ollama's median response time by 46% on this short task, while median system CPU rose from 21.7% to 34.8%. Sustained workloads remain untested.

The benchmark stopped after 44 of 48 requests at a sampled CPU package temperature of 100°C. All 44 extracted the correct ticket number. The missing four are Ollama at 2,048 context and four threads. No positive system swap delta was observed per request.

## Measurements

Each row uses a new server, one first request and three warm requests. First visible time includes server startup for the first request. Warm times exclude startup. All times in milliseconds. RSS is the peak sampled server process tree total during requests, which can double-count shared pages.

| Backend | Context | Threads | First visible | Warm visible median | Warm total median | Peak RSS MiB | CPU median warm | Peak °C |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ollama | 4096 | 2 | 1841 | 843 | 901 | 1674 | 21.7% | 99 |
| llama-server | 4096 | 2 | 1270 | 839 | 899 | 1635 | 18.3% | 98 |
| ollama | 4096 | 3 | 1275 | 657 | 704 | 1675 | 28.1% | 97 |
| llama-server | 4096 | 3 | 995 | 630 | 682 | 1633 | 31.8% | 97 |
| ollama | 4096 | 4 | 1194 | 450 | 490 | 1675 | 34.8% | 98 |
| llama-server | 4096 | 4 | 848 | 450 | 491 | 1632 | 34.7% | 99 |
| ollama | 2048 | 2 | 1592 | 831 | 888 | 1577 | 18.5% | 99 |
| llama-server | 2048 | 2 | 1434 | 968 | 1033 | 1537 | 18.6% | 98 |
| ollama | 2048 | 3 | 1267 | 603 | 653 | 1574 | 29.9% | 96 |
| llama-server | 2048 | 3 | 907 | 596 | 647 | 1537 | 27.6% | 97 |
| llama-server | 2048 | 4 | 791 | 476 | 518 | 1537 | 35.2% | 100 |

## What this establishes

- The 2,048 context setting saved roughly 100 MiB of peak RSS. Prompts were short, so this does not show how much context real summaries need.
- Direct launch showed lower first-visible time in the 4,096 trials. This includes server startup and the first model load, with uncontrolled filesystem cache. ASK normally connects to an existing Ollama service.
- The direct executable is Ollama's own bundled llama.cpp server, version 1.1.1-dev aa16847d7. This compares integration paths. It cannot establish a general advantage over other llama.cpp builds.
- Granite 3.1 MoE 1B, identical local GGUF, raw role-formatted prompts, CPU only, single slot, greedy decoding, seed 42, maximum 24 generated tokens. Only the ticket numbers vary. Each answer is very short. Backend order alternates by configuration.
- No changes to the user's running service or configuration. After the run, the benchmark guard was changed from checking peak temperature between requests to stopping the dedicated server during a request as well. The revised stop path was not stress-tested.

[Raw records](runtime.jsonl) · [Rust harness](../../examples/runtime.rs) · [Shared sampling](../../examples/support/mod.rs)

Reproduction uses `cargo run --offline --release --example runtime` on this Linux installation. The harness expects the installed Granite model and bundled server. It emits JSON lines to stdout. This is a load test. Defer further sustained trials until cooling has been addressed.
