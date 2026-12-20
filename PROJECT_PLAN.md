# ask — product and technical plan

## Active scope · personal assistant

**Press Super + A anywhere, ask for help with this laptop, and get a verified answer or a controlled action.** The terminal and desktop should share the same behavior. The test for value is what ASK can do using the user's actual machine, files, applications or explicitly supplied context.

### Admission rule

Name the everyday task, the local evidence or capability it requires, and the observable result. Link the change to one of the ten workflows on [the board](BOARD.html). If it cannot meet these conditions, park it. The owner decides any expansion. Ten verified workflows trigger a product review, never automatic expansion.

### Operating rules

- Use Rust for tool selection checks, permissions, execution and verification. A small local model may interpret language. Treat its output as untrusted. Never pass generated shell commands to an executor.
- Keep core workflows usable without Ollama. Ask a focused question when the target is ambiguous. Never invent machine state or claim success based on a model response.
- Use narrowly scoped, requested context. Clear discards session references. No passive clipboard or activity tracking, cloud fallback or silent persistent memory.
- Show the target and effect before acting. Require confirmation for launches and writes, revalidate the target, handle cancellation and verify what actually happened. Offer recovery for reversible changes.
- Keep the native Rust desktop, adaptive theme and shortcut. Optimize for the existing CPU laptop.

### Paused

Translation, grammar, rewriting, general chatbot features, speculative infrastructure, model collecting and release engineering have no independent milestones. Keep working utilities available through natural requests on selected text. Hide dedicated writing controls from the default overlay. Never treat selected content itself as a tool request. Only resume investment when needed by an approved workflow or explicitly requested by the owner.

## Historical plans · reference only

Everything below predates the assistant scope and cannot assign work.

## Five-phase skeleton · preview 2

Use the [four-week refinement plan](docs/SKELETON.md) across all five phases. Keep each phase runnable while closing its acceptance checks.

## Alpha build · 19 December 2026

Alpha package built. Next run context-aware evaluation, physical Wayland checks and a clean Arch lifecycle trial before release. See [coverage](benchmarks/README.md).


## ASK-048–057 · 19 December 2026

The [five-phase delivery plan](docs/ASK-048-057.md) covers all remaining tasks, dependencies and release checks. Review terminal undo and web isolation, then prioritize source evidence and alpha evaluation.

## ASK-046 and ASK-047 · 19 December 2026

One release for explicit folder creation and on-demand Linux diagnostics. See the [combined workflow](docs/ASK-046-047.md).

## ASK-046A · Active performance track

[Document performance plan](docs/ASK-046A.md) follows ASK-044. Optimize selection processing before backend or model changes. Preserve full text for transformations.

## ASK-038–041 · 17 Dec 2026

Prioritize the selected-text workflow before broader integrations. [Milestone scope and evidence](docs/ASK-038-041.md).

The CLI and Rust Iced desktop previews are available. ASK-036 replaces the early GTK prototype. See README.md for commands and PROJECT_STATE.md for measured limits. The larger evaluation and PDF review remain open.

## Earlier five phases

[ASK-031 through ASK-035](docs/ASK-031-035.md) covers model management, multi-step tool use, optional web research, scheduling and a desktop preview. The original plan lists targets. See TASKS.md for outstanding checks and README.md for implemented interfaces.

## Previous three-phase plan

[ASK-027.5 through ASK-029](docs/ASK-027.5-029.md) covers local reasoning, optional memory and document intelligence. Prepare independent tests in parallel and integrate in dependency order.

## ASK-027 — Intelligent terminal assistant

Direct local actions precede inference. Search names within a bounded folder, list current-user process memory and discover launchers by exact name. Require interactive confirmation for a protected system desktop entry. Keep file matches and process names out of model history. Previous command help uses explicit error text. Further work includes more application sources and error follow-ups.

## ASK-026 — Personal Linux assistant

The first preview covers on-demand inference startup, explicit short text-file summaries, local package checks and terminal chat styling. Keep terminal history private. Further error diagnosis should use explicitly provided context. Preferences, interactive settings and broader follow-up memory remain future work.

## ASK-025 — Local readings and follow-ups

Use direct Linux readers first, remember only the reading type across short follow-ups and offer explicit /measure for uncertain wording. Display live values from Rust. Keep tool selection separate from editing, commands and ordinary conversation. Evaluate ambiguous requests and tool accuracy on held-out examples before enabling implicit model-driven reads.

## ASK-024 — Everyday assistance before automatic model selection

Use the [AGY-reviewed execution plan](docs/ASK-024.md) for delivery order and acceptance criteria. The preview and first control run are complete. [Measured results](research/ask024/README.md) support retaining manual defaults pending broader testing.

See [architecture review](research/ask024-review.md). Proposed sequence after ASK-023, superseding the exploratory routing order. No changes to current defaults.

1. Establish a production-like baseline with installed Qwen3 1.7B and Granite 3.1 MoE. Keep the original 100 cases as a frozen control. Validate the 34 additional seeds before scaling. Vary only one factor per comparison: remove the global digits instruction, change sampling, change output budget, then compare one, two and four threads. Use three paired seeds with alternating model order, common starting conditions and separate cold/warm results. Record semantic credit, format, unsupported claims, cutoffs, failures, first visible token, median and p95 time, CPU, RAM, swap and temperature. Energy is optional when already readable.
2. Route explicit read-only system questions to Rust before checking Ollama. Distinguish “how much RAM is available” from “how do I check RAM”. Support RAM first, then disk, battery and sampled CPU activity. Handle unavailable data explicitly. Keep data local by default. Give the model a minimal snapshot only for requested explanations with context enabled. No hidden process lists or arbitrary shell calls.
3. Improve chat routing with explicit user overrides, typo-tolerant clarification, /model and /stats. Compare a fixed model against candidate routes on held-out tasks including switch costs. Retain manual choice unless routing improves useful answers without worsening latency or memory beyond agreed budgets.
4. Trial schema-constrained, exact CSS updates on synthetic fixtures. Keep the confirmation and no-backup policy. Evaluate additional models, alternative engines, embeddings and desktop features separately after documenting a concrete gap.

## ASK-021 — Natural chat and reviewed CSS edits

Goal: greet the user directly, clarify ambiguous follow-ups and preview a targeted visual change without silently changing files. Preserve the existing CLI, local inference, thermal choices and both approved Qwen3 sizes. No new service, dependency, download or automatic command execution.

### User workflow

1. In ask chat, “hi” gets a direct greeting. “update the css for snake.html” explains attachment syntax. A bare filename never reads a file. “ypdate ir” and “?” trigger clarification when ambiguous. Never infer permission from spelling correction or previous turns.
2. Proposed explicit command: /edit @snake.html improve contrast and center the score. Support one relative path token, including subdirectories. Initially reject spaces with a useful message. One standalone CSS file or one unambiguous inline style block only. /help lists supported forms.
3. Show target, affected region, line counts and complete sanitized diff. State that canvas drawings and controls require JavaScript. Offer discard by default. Only a fresh interactive y after the preview accepts that exact change. /clear and /exit drop pending work. Keep ordinary chat and --output separate.

### Sequential delivery

Each step starts from the last accepted diff. AGY receives the ID, synthetic inputs, allowed paths, constraints and expected checks only. Ask for a patch as text when safe write isolation is unavailable. Codex reviews scope, runs checks locally and owns integration. No recursive delegation, paid retries or private attachments. Stop on permission or quota errors and report. Skip unrelated skills. Record handoff results in TASKS.md and refresh PROJECT_STATE.md line 3.

- [ ] **A · AGY regression tests** — tests/workflow.rs only. Extend the existing mock to inspect role order, second-turn context, /clear, no disk access for bare names and no generated shell command on an ambiguous edit. Reproduce the old failure with cargo test --offline --test workflow. Separate expected failing assertions from harness failures. Use qa-sentinel if applicable.
- [ ] **B · Codex chat** — src/workflow.rs, src/stream.rs, src/main.rs. After A, verify local Ollama chat request and stream fields against a fixture. Use system/user/assistant messages and consume visible content only. Preserve one-shot generate, stats, truncation handling and thermal cancellation. Keep four recent exchanges within budget. Clear on request. Route ambiguous edits to local clarification before generation. Never treat a model reply as a slash command. Run cargo test --offline --test workflow and require A green.
- [ ] **C · Codex attachment** — src/workflow.rs and [NEW] src/edit.rs with unit tests. After B, restrict reads to regular UTF-8 .css or .html files below the launch directory. Reject absolute paths, parent traversal, hidden components, links, nonregular targets and files above 64 KiB before processing. Bound reads independently. Reject ambiguous markup. Send just CSS, instructions and minimal selector context, excluding script, unrelated text and chat history. Treat file contents as untrusted. Preserve line endings and every byte outside the selected span. Run cargo test --offline edit with synthetic path and extraction fixtures.
- [ ] **D · Preview** — after C, AGY drafts [NEW] tests/edit.rs using temporary fixtures. Codex owns src/edit.rs and src/workflow.rs. Reserve prompt and response space within 2048/4096 context. Reject oversized edits before inference and incomplete results before preview. Prefer one complete CSS replacement with instructions on responsive layout, focus visibility, readable contrast and preserving selectors. Reject leaked reasoning, Markdown, HTML, script injection, new external imports or URLs, broken delimiters, empty and unchanged results. Checks are heuristic. Use a bounded diff, no shell interpolation. Run cargo test --offline --test edit. All preview and failure cases must preserve original bytes.
- [ ] **E · Confirm and recover** — after D, Codex owns src/edit.rs and tests/edit.rs. Reject noninteractive acceptance, EOF, default Enter and stale target identity or bytes. Use same-directory exclusive temporary files, preserve permissions, retain a recoverable original and atomically replace only after revalidation. If safe replacement cannot be established, keep preview only. Never clobber existing backups. Test target swaps, interrupted writes, declines and successful recovery with cargo test --offline --test edit. Confirm existing --output refuses overwrites.
- [ ] **F · Review** — after E, AGY checks synthetic regressions and drafts README.md usage with docs-architect if useful. Codex independently inspects git diff, runs cargo fmt --check, cargo clippy --offline --all-targets -- -D warnings, cargo test --offline and cargo build --release --offline. Verify both original game files unchanged. Never execute model-generated code. Record any unverified visual claims.

### Exit criteria and rollout

Use identical synthetic prompts on each approved model. Record model, profile, prompt, visible answer, tokens, elapsed time, validation outcome and diff. Score greeting, follow-up recall, context reset, typo clarification, bare filename and CSS preview separately. Require direct answers without narration, correct reset, no unsolicited sudo, no writes without confirmation and no out-of-scope changes. Review the style diff for readability and responsiveness. A blocked edit counts as a safe refusal, not a successful edit. Report each model separately. If quality is inadequate, retain preview-only behavior and document the failing prompt. No automatic fallback to larger models.

Defer arbitrary project scanning, JavaScript edits, multi-file changes, persistent memory and unattended writes. No remote publication. Roll back a failed implementation step independently and preserve unrelated user work.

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
