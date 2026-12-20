# Decision register

## 19 December 2026 · assistant scope takes precedence

Keep writing and translation tools callable through selection instructions. Use explicit local matches first and the existing model route for other requests.

The product is an OS-level personal assistant. The acceptance unit is a completed local task. The old phase sequence is superseded. Preserve the existing implementation and evidence. Scope changes require an explicit owner decision.

## Five-phase skeleton · preview 2

Build all five phases concurrently at skeleton depth. Keep draft replacement local to ASK with one undo. Treat explicit stdin as editor input. Use per-request related terms before considering persistent indexing. Track packaging separately from stable release approval.

## Alpha build · 19 December 2026

Keep Ollama after the [small CPU pilot](research/ask050/README.md). Restrict file-manager input to explicit local document actions. Keep JSON formatting built in. Defer plugin execution until there is a measured need.


## ASK-048–057 · 19 December 2026

Keep one reversible CSS edit per terminal session in memory. Revalidate target and stage identity, serialize cooperating writers, never silently restore over changed content. Web uses Rust with cached crates, explicit opt-in and confirmation. No background index. Benchmark identifiers remain separate from task IDs.

## ASK-045B · 19 December 2026

Only explicit file-content questions with a selected absolute or home-relative path trigger inspection. Use the bounded reader, reject links and hidden components, skip model inference and do not cache inspection results.

## ASK-046 and ASK-047 · Release review · 19 December 2026

ASK-046 uses a one-use Rust proposal with a pinned Downloads descriptor and a 30-second limit. Typed folder creation stays local and separate from compound project generation. ASK-047 compares two 250 ms intervals on demand. Pressure thresholds guide suggestions only. Missing counters stay unavailable. No background monitor or automatic fixes.

## ASK-046 and ASK-047 · 19 December 2026

Keep diagnostic observations read-only. Bind approval to one exact target in the owning session. First new write is a single Downloads folder. Keep document opening in ASK and defer edits and undo to ASK-048.

## ASK-039C · 18 December 2026

Use a session D-Bus name for the selection overlay independently of the tray. Repeated launches request dismissal before capturing text. Desktop chat stays open.

## ASK-039B · 18 December 2026

Use one StatusNotifierItem per open ASK desktop window. Default on. Settings toggles icon visibility. Quit closes its window and cancels its managed job. Leave Ollama and unrelated windows alone.

## ASK-042, ASK-043 and ASK-045 · 18 December 2026

Use explicit session context only. File searches retain listed paths and latest metadata. Open previews the newest regular file among listed matches in ASK. TXT and Markdown use bounded UTF-8. PDF requires pdftotext and timeout and covers pages 1–3. Extractive summaries reuse the in-memory text. No app launch or model call. RAM explanations resample and avoid causal claims. Selection mode stays isolated.

## ASK-046A · A5 pilot

Use explicit grammar and English/Hindi actions. Standard Translate to prompts keep existing routing. Native ONNX Runtime loaded only in the helper for OPUS. Plain quantized decoder chosen for simpler integration. No automatic writes or general model changes.

## ASK-046A · Specialist review

Proposed Harper for English checks and OPUS-MT for English-to-Hindi trials. Keep extractive summaries. ONNX would add a native runtime behind Rust bindings. No integration approved or installed.

## ASK-046A · CPU and runtime trials

Keep Ollama and two threads. At 4,096 context, four threads gave 490 ms warm median with Ollama and 491 ms with its bundled llama-server. The narrow benchmark and thermal stop preclude a sustained-performance recommendation.

## ASK-046A · Mode preview

Balanced defaults to regional excerpts for long summaries and explanations, BM25 for long questions ending in ?, full coverage for rewrite and translation. Deep retains exhaustive input. Instant is local extraction. Cache only the last successful overlay result in memory.

## ASK-044 · Whole-selection preview

Supersedes page scope. One selection up to 1 MiB, bounded preview, sequential processing and one combined result. Use source excerpts for summary, local Highlights for a fast scan and completed portions for progress. Auto mode requests five seconds of retention between calls. The final request retains the existing unload policy.

## ASK-044 · Large document scope

Bound capture at 1 MiB. Above 16 KiB, page the preview, scan ten regions locally for highlights and send only candidate excerpts to the summary model. This can omit relevant details. Restrict other desktop actions to the visible page.

## ASK-044 · Selection transformations

Summarize selects verbatim excerpts with validated indices. Rewrite buffers results and checks numeric sequences, length and common duplicate headings. These checks cannot guarantee semantic fidelity. Selection inputs travel on stdin. Existing generic CLI limits remain unchanged.

## ASK-038–041 · 17 Dec 2026

Keep the CLI standalone and the socket optional given the RAM p95 result. Use explicit primary selection, preview and copy only. Keep existing model defaults until paired trials. See [evidence](docs/ASK-038-041.md).

## ASK-037 · Desktop identity

Use a command bar and numbered results to emphasize local tools. Keep the wordmark and line artwork tied to the active palette.

## ASK-036 · Rust desktop

Owner approved Cargo downloads for Iced. Keep a separate locked Rust crate with software rendering, X11 and Wayland. Read Noctalia GTK color definitions without executing CSS or editing the desktop. Use a neutral startup fallback and retain the last complete palette across rewrites. Preserve the CLI as the sole request dispatcher. This supersedes the GTK prototype.

## ASK-031 through ASK-035 preview

Keep the scriptable models list stable and expose detail through inventory. Retain the current router pending paired live evidence. Restrict planner steps to typed operations. Use attributed extracts for explicit HTTPS requests and a foreground scheduler for built-in reports. Use installed GTK 4 and PyGObject for a separate desktop prototype because the planned Rust GUI stacks were unavailable offline. The prototype reuses the private CLI through argument arrays and closed stdin. Software rendering reduced measured Xvfb RSS. Toolkit selection remains open.

ASK-031 through ASK-035 planning — Keep model comparison separate from changing defaults. Share validated tool requests and permission checks across interfaces. Optional web access and scheduling are independent of the desktop preview. Proposed performance targets remain unverified.

ASK-030 — User input selects one new folder under ~/Downloads. The model receives the HTML task only. Display the destination and generated source before accepting interactive y or yes. Never run the output or replace existing folders.

ASK-027.5 through ASK-029 — Local observations are rendered from Rust. The optional model chooses a bounded action or source-line references only. Explicit style and model preferences are the only new persistent memory. Keep search references session-local. PDF extraction and a larger routing comparison remain separate.

ASK-027 — Local commands do not use model output as launch targets. Only one exact, protected system desktop entry may be passed to gio after a fresh terminal y. Other sources are discovery-only. Search filenames rather than file contents. Expose only current-user process names and RSS on explicit request. Do not inspect shell history.

ASK-026 — Use a transient systemd user unit on localhost for on-demand startup. Only retry a failed connection once. Leave existing servers alone. Query pacman with a validated argument and no shell. Summaries require an explicit path, use the guarded workspace reader and never enter conversation history. Chat styling respects NO_COLOR and plain-text pipes.

ASK-025 — Limit model-assisted measurement to explicit /measure. Permit only seven fixed read-only choices or abstention, with no model-supplied arguments. Reject conflicting recognized topics. Ordinary questions may still produce unreliable model text. Follow-ups resample the last local metric and /clear drops the reference. Expose only aggregate non-loopback transfer counters and visible process counts.

ASK-024 preview — Keep model defaults unchanged. Auto is an explicit choice, defers on occupied Ollama and requests zero keep-alive. Read Linux counters locally and use fixed /usr/bin/df for the current filesystem. Never put local measurements in chat history. Limit structured CSS edits to recognized existing declarations with matching old values. The model supplies new values. A live over-edit led to filtering explicitly named properties before inference and checking them again before preview.

ASK-024 sequencing — Start offline RAM and benchmark fixtures independently. Delay Ollama validation until an inference turn. AGY highlighted overlap during model changes. Use a runner-level residency check for live comparisons so measurement does not depend on a finished router. Never unload unrelated sessions. Keep model and thread defaults pending evidence.

ASK-024 review — Keep Ollama as the working baseline. Prioritize native read-only telemetry and controlled comparisons. The report's model ranking, four-thread recommendation, runtime migration and thermal policy remain proposals. Require local measurements before changing defaults. AGY independently recommended isolating the experiments. See research/ask024-review.md.

2026-12-16 — Removed automatic CSS backups per owner preference. Keep explicit confirmation and stale-file checks.

2026-12-16 — ASK-021 preview uses native chat messages, buffered replies, explicit /edit, whole-block CSS preview and interactive confirmation. Linux-only file checks. No general HTML parser. Concurrent modification during the final rename window remains possible. Retain user model selection despite inconsistent recall.

2026-12-16 — ASK-021 planning. Adopt sequential hybrid handoffs, one writer per file. AGY identified malformed output, path escape, stale edits and context overflow. Extend its standalone CSS suggestion to one embedded style block because the reported game uses inline CSS. Retain create-only --output. Explicit editing and approval are separate from chat. These are proposed behaviors pending implementation.

2026-12-16 — Code requests buffer one source file. Explicit --output creates new paths only. No generated code execution. Chat retains up to four exchanges in memory. HTML boundary checks cannot establish behavior.

2026-12-16 — Balanced requests up to two inference threads by default. Low requests one regardless of saved thread preference. Preserve model and thermal settings. Treat a bare permission denial as a local clarification. No temperature guarantee.

2026-12-16 — Choose 0.6B by default for lower memory. Explicit --model overrides ASK_MODEL which overrides saved selection. No automatic escalation to larger models.

2026-12-16 — Thermal checks opt in. Numeric setting cancels this request only. Show estimated progress then Ollama eval_count. Disable thinking on requests to preserve visible output budget and buffer --cmd.

2026-12-15 — Owner limits current laptop tests to qwen3:0.6b and qwen3:1.7b for resource headroom. Larger models are deferred. This is a scope choice, not a measured hardware limit.

## 2026-12-15 — Early test preview
Owner requested building now. Temporarily use curl and cached serde_json for buffered loopback requests, explicit model selection and fail-closed oversized input. Revisit native HTTP, streaming, trimming and command detection in ASK-004. No default model or benchmark result inferred.

## Owner-directed requirements
- Rust lightweight local-first AI helper; CPU-friendly, no dedicated GPU requirement.
- User model choice informed by laptop hardware; research before building.
- CLI/error-pipe, system context, smart trimming, safety and streaming.
- Future desktop hotkey, clipboard, sidebar and centralized hub.
- Orchestrator with AGY execution, Google terms compliance and token efficiency; optional GPT-5.6 when needed.
- Workspace /home/redark/Projects/ask; no application code in this handover.

## Proposed, not locked
- Linux first; Ollama first, llama.cpp next; external inference server; blocking HTTP.
- Hardware tiers, candidate models, scoring weights, resource profiles and performance targets in PROJECT_PLAN.md.
- Stateless default, optional local history, no extra daemon, no telemetry, no automatic command execution in v1, explicit downloads and remote endpoint opt-in.
- Shared Rust core and separate GUI; TOML config; MIT or Apache-2.0.

## Open decisions / blockers
- 2026-12-15 — Adopt existing /home/redark/Projects/ask and initialize local Git on main per owner request. The original path was absent. Preserve the existing files in place. Owner creates the remote separately.
- 2026-12-15 — AGY login status confirms authentication. Verify cost controls and effective permissions before first delegation. Model routing remains open.
- Select model defaults only after evidence; verify current model licenses/tags and backend behavior.
- Resolve streaming versus pre-display safety; define memory and quality gates.
- Select GUI framework, OS support, distribution and exact CLI interface.
- Obtain owner approval for benchmark execution and implementation.

Record future decisions with date, status, rationale, evidence and alternatives. Do not treat this register as proof of completed work.

## 2026-12-15 — Proposed AGY handoff, pending approval
[Google FAQ](https://antigravity.google/docs/faq/) permits another harness to invoke unmodified AGY for discrete tasks. Keep credentials inside AGY. No raw inference proxy, runtime bypass, entitlement pooling or quota evasion. Check [applicable terms](https://antigravity.google/terms/) including administrator agreements for managed access before sending material.

Prefer one bounded agy -p request per approved research task with plan mode, sandbox, explicit timeout, approved model and JSON output. Check effective permissions first. [Unattended runs](https://antigravity.google/docs/learn/permissions-and-unattended-runs/) deny actions requiring approval, but existing grants still matter. Stop on denial or quota limits. Send only public research requirements, no private files. Specify ID, objective, permitted files, constraints, acceptance and source evidence. Codex checks sources and workspace changes and records results. No automatic retries. [CLI reference](https://antigravity.google/docs/cli/reference/) also documents agy acp over stdio for interactive clients. Defer persistent integration until needed. Manual handoff requires owner approval.
