# ask — product and technical plan

## Vision
A lightweight, local-first Rust system AI helper for terminal and desktop workflows, usable on ordinary CPU laptops without a dedicated GPU. No mandatory accounts, cloud inference, telemetry or Electron. Keep the CLI independently installable and avoid feature creep.

## Product scope
- v1: `ask "question"`, `cmd 2>&1 | ask --fix`, `--explain`, `--summarize`, `--cmd`, `--no-context`, `--model`, help/version. Stream useful output; never automatically execute generated commands.
- Setup and management: `ask setup`, `ask models`, `ask model select`, `ask doctor`, optional `ask benchmark`. Exact syntax remains provisional.
- v2: global hotkey, selected-text/clipboard actions (explain, fix, summarize, translate, rewrite), minimal popup. Explicit user action only; no continuous clipboard surveillance.
- v2.1: dockable AI sidebar and optional centralized desktop hub with assistant, quick actions, clipboard, model management, resource monitor, optional local history (off by default), system tray, settings and privacy dashboard.
- v2.2/v3: advanced resource controls and cross-platform desktop expansion. Evaluate Iced, egui and Slint; no GUI dependency in CLI builds. Consider Wayland/X11 and platform permission limitations.

## Model and hardware strategy
Recommend models based on available RAM, CPU architecture/features, disk space, existing models, optional GPU and user speed/quality preference. Allow custom compatible models and manual overrides. Cache stable hardware facts; check current memory before loading. Never download without explicit approval. Do not assume RAM alone predicts feasibility.

| Tier | Indicative RAM | Candidate size Q4 |
|---|---|---|
| Nano | 4 GB | 0.5–1B |
| Lite | 8 GB | 1.5B |
| Balanced | 8–16 GB | 3–4B |
| Quality | 16 GB+ | 7–8B |

Initial candidates (not verified current winners): Qwen2.5-Coder 0.5B/1.5B/3B/7B, Llama 3.2 1B, SmolLM2 1.7B, Gemma 3 1B, Qwen3 4B. Research newer alternatives, exact tags, licenses, quantizations and backend compatibility. Weight size is not peak RAM. A 4 GB machine may not support useful inference while other apps run.

Benchmark scoring proposal: command accuracy 25%, debugging 20%, latency 20%, memory 15%, safety/instruction following 10%, general text 5%, model size 5%. Use reproducible tasks, fixed prompts/settings, hardware details, cold/warm time to first token, generation tokens/sec, peak RAM, swap, output quality and failure cases. Record versions and raw results; no fabricated benchmarks. Define safety and minimum quality gates before ranking.

## Architecture proposal
CLI/desktop -> bounded input -> context/privacy -> compact task prompt -> backend adapter -> streaming parser and safety guard -> output. Shared Rust core, separate optional GUI. Ollama first, llama.cpp server next; evaluate embedded inference later. Backend-specific request options: Ollama `think: false` where supported, `keep_alive: "2m"` balanced; llama.cpp requires its own lifecycle/configuration. No assumption that model unload means server exits.

Rust candidates: clap, blocking ureq, serde_json; NDJSON/SSE parsing per backend. Simple TOML config proposed. Avoid async runtime and unnecessary dependencies. Static Linux musl build is a target, not a cross-platform guarantee. External inference server and weights are runtime requirements. Default endpoints loopback; remote endpoints require explicit opt-in. No extra CLI daemon.

Proposed modules: main, cli, input, context, trim, prompt, backend, ollama, llamacpp, safety, config, output. Final module boundaries after research.

## Resource profiles (provisional)
| Profile | Context tokens | Input chars | Output tokens | Keep-alive |
|---|---:|---:|---:|---|
| Low resource | 2048 | 2000 | 256 | 30s or immediate unload |
| Balanced | 4096 | 4000 | 512 | 2m |
| Quality | 8192 | 8000 | 1024 | 5m |
Ensure total prompt and output fit context; character counts are not token counts. Use Unicode-safe bounded head/tail trimming, preserve relevant errors, mark omissions. Collect minimal OS/shell/cwd context, optionally detect project type without reading arbitrary files. Provide no-context mode and optional local secret redaction.

## Safety
Never execute model output in v1. Detect destructive commands (rm -rf, dd, mkfs), remote scripts piped to shells, privileged operations; warn before displaying command blocks by buffering them. Streaming prose may be allowed only with safe handling of uncertain command boundaries. Sanitize terminal control sequences. Treat logs and clipboard as untrusted data, not instructions. Guard is heuristic, not proof of safety. No silent cloud fallback or credential access.

## Targets and gates
Provisional CLI targets: startup <20 ms excluding inference, stripped Linux binary <5 MB, CLI RSS <10 MB where practical, zero CLI idle memory after exit. CPU inference aspiration 20–40 tokens/sec, hardware dependent; measure rather than promise. Minimum hardware goal 4 GB subject to quality and memory testing. No mandatory API costs.

Roadmap: research/design -> approved benchmark proof of concept -> core MVP -> release hardening and llama.cpp compatibility -> desktop features. Linux-first proposed; cross-platform later. MIT or Apache-2.0 proposed; review model licenses separately. Exclude autonomous product agents, RAG, vector databases, cloud sync, automatic execution and mandatory persistent history from initial release.

## Delivery sequence and review gates
1. Complete ASK-002 before fixing a model shortlist. ASK-003 and ASK-004 use the same model identifiers, context limits and templates. ASK-005 records desktop constraints without adding dependencies to v1.
2. At ASK-006 review evidence, unresolved risks and the proposed test budget. Approval for a benchmark permits only the specified artifacts, hosts and runs. Agree on model licenses, disk budget and cleanup before any download.
3. ASK-007 precedes MVP implementation. If no candidate passes a tier, report it as unsupported or unverified. Review measured results and obtain separate build approval.
4. Build ASK-008 through ASK-011 in order. Review each diff and rerun affected tests before proceeding. Keep backend integration behind a mock until safety and input handling pass.
5. ASK-012 prepares a release candidate. Publishing requires owner authorization. ASK-013 and desktop milestones have independent review gates and do not block the initial CLI.

## Proposed v1 acceptance contract
- Accept one action per invocation. Reject conflicting actions before connecting. Read piped data as untrusted content. Bound input during reading, retain UTF-8 boundaries and mark omissions. With no question or usable input, show usage without a backend call.
- Keep stdout for results and stderr for diagnostics. Buffer command output for review before display. Initially buffer ambiguous output too. Test split escape sequences, interrupted streams and malicious text. Generated commands must never run.
- Use a loopback endpoint by default, reject redirects to other hosts and never retry remotely. Verify with a mock server and captured destinations. No-context suppresses inferred metadata. No prompt history by default.
- Distinguish invalid arguments, missing model, unavailable backend, protocol failure and cancellation. Stop reading on interrupt or broken pipe. Never kill a shared server. Specify exact codes in ASK-004.
- Setup shows expected transfer size and license before consent. Declining leaves existing selections intact. Doctor reports actionable failures without printing secrets. Help and version work offline.

## Measurement and release criteria
Proposed benchmark design uses one cold and three warm trials per case and configuration. Record exact versions, model digest, settings, available memory, peak process and server memory, swap delta, latency to first backend token and first visible output, throughput and errors. Separate startup from loading. Use a fixed suite and compare medians with ranges. Missing hardware remains untested.

Disqualify builds with automatic execution, unintended data transfer or unsafe terminal controls. Exclude failing configurations before weighted ranking. Define quality floors, memory headroom and stop conditions in ASK-003 before observing results. Resolve ties by lower peak memory then lower visible latency.

Release review requires reproducible build instructions, dependency and license inventory, clean-machine install and uninstall checks, offline behavior, documented hardware limitations and a tested rollback path. Keep weights and personal logs out of Git. Record exceptions to performance targets explicitly.
