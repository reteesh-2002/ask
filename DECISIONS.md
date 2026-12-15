# Decision register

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
