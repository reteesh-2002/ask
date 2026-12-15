# Task queue

## ASK-021 — Model-only CSS generation
Removed the Arcade preset and automatic phrase matching per owner request. The earlier preset entry below is historical.

## ASK-021 follow-up — Arcade preview
Reproduced malformed Gemma output. Added clearer declaration errors and a local three-rule preset in src/edit.rs. Original prompt produced a CSS preview without writing. Seven tests, Clippy and release build passed. Browser rendering unverified.

## ASK-021 follow-up — Ignore formatting-only CSS edits
AGY supplied whitespace fixtures. Codex updated src/edit.rs and tests/edit.rs. Reproduced the old prompt, then verified rejection without writing. Six offline tests, Clippy and release build passed. Two Gemma previews on snake.html produced one rejected response and one palette mismatch. Check proposed values before accepting.

## ASK-021 — Natural chat and reviewed CSS edits
Preview implemented. Three sandboxed AGY text handoffs. Codex integrated and verified all changes.

- [x] P — Codex baseline and AGY independent risk review
- [x] A — AGY drafted assertions, Codex reproduced missing role messages in tests/workflow.rs
- [x] B — Codex implement role-based chat and clarification
- [x] C — Codex implement explicit attachment and bounded CSS extraction
- [x] D — AGY draft validation fixtures, Codex implement preview
- [x] E — Codex implement confirmed writes and recovery
- [x] F — AGY drafted README guidance. Codex verified locally.

src/main.rs, src/workflow.rs, src/stream.rs and src/edit.rs implement the workflow. tests/edit.rs exercises interactive and piped paths. cargo test --offline passed five tests. cargo fmt --check, cargo clippy --offline --all-targets -- -D warnings and cargo build --release --offline passed. SHA-256 unchanged for both Snake files.

Low profile synthetic session in order: hi, Remember the word violet. Reply OK., Which word?, /clear, Which word?, update the css for snake.html, ypdate ir, /edit @demo.html change red to blue. Both models greeted directly, said OK, clarified ambiguous edits locally and previewed body color red to blue with no writes. 0.6B answered OK on recall and echoed the question after reset (13/3/3/4/8 tokens, 1.5/0.4/0.3/0.2/0.8 s). 1.7B recalled Violet and requested context after reset (10/3/4/13/8 tokens, 3/1/0.9/1.4/2.1 s). No visual quality claim. Interrupted disk writes and concurrent rename races remain unverified.

## ASK-020 — Coding and session chat
Implemented in src/main.rs, src/stream.rs and src/workflow.rs. tests/workflow.rs verified new file, no overwrite, code budget, history and clear. Release build, Clippy and offline tests passed. First 1.7B attempt hit old timeout. After extending code timeout, 0.6B produced 820 tokens in 24s, sampled peak 94°C. Generated game had broken movement and restart. Separate authored examples/snake.html passed simulated growth, wall and restart checks. Browser play unverified.

## ASK-019 — Resource settings and terminal feedback
Implemented in src/main.rs, src/settings.rs and src/stream.rs. README and project records updated. tests/resources.rs covers profiles, persistence, invalid thread input and local hints. Offline tests, release build and Clippy passed. One 0.6B low run confirmed 2048 context and 783 MB in ollama ps. Temporary 85°C check cancelled at a 93°C sample before an answer. No successful live low-mode answer verified.

## ASK-018 — Short invocation and saved model
Implemented in src/main.rs and src/settings.rs. README and records updated. Live default RAM question gave free -m (30 tokens, sampled peak 57°C). Isolated saved 1.7B preference gave a generic permissions diagnosis (32 tokens, 97°C). ASK-016 quality review remains open.

## ASK-017 — CLI progress and optional thermal control
Implemented in src/main.rs, src/settings.rs and src/stream.rs. README and project records updated. Offline build, unit test and Clippy passed. Local 0.6B returned OK with 2 tokens. Temporary 40°C limit blocked at 53°C. Simulated length cutoff returned failure. Mid-generation heat cancellation untested.

## ASK-016 — First live local answer and progress updates
Test only qwen3:0.6b and qwen3:1.7b, one at a time. Repeat both cases for each.
Status: open. Codex coordinates ASK-002 and ASK-011. Update TASKS.md and PROJECT_STATE.md at each milestone and report changes, blockers and next steps in the active chat.

- [x] User verified offline JSON previews for a question and a piped error.
- [x] Recommend a local model with exact tag, license, download size and estimated memory. See research/models.md.
- [x] Owner approved both downloads and tests. Cloud disabled, loopback only, doctor verified both tags.
- [x] Four runs completed. Quality gate remains open, see research/models.md.
- [ ] Run the RAM question and piped permission error without --preview. Record the model, commands, exit codes and observed answers. Close only after both produce useful responses without executing generated commands.

Owner requested an early build. ASK-008–011 partial preview only. ASK-002–007 and release gates remain outstanding. Future backlog restrictions below apply beyond this preview.

## Work rules for remaining tasks
Codex reviews and records evidence in PROJECT_STATE.md, TASKS.md and DECISIONS.md. AGY returns research as text, with no file writes. Codex may edit only the named deliverable plus these records. Cite primary sources with retrieval date, distinguish estimates from measurements and mark unknowns. No private inputs, downloads, paid calls or inference benchmarks. Each later build task needs approval and a concrete file list before execution.

## ASK-001 — Workspace and integration inventory
Inspect intended directory and Git status; preserve existing files. Report OS, CPU architecture/features, RAM, available disk, Rust/Cargo, Ollama, llama.cpp, Codex and AGY availability and versions where safely obtainable. Investigate official supported AGY communication mechanisms and relevant terms using official documentation; distinguish verified facts from assumptions. No installations, downloads, GUI automation or code. Permitted changes: none unless owner approves documentation updates. Acceptance: concise evidence-backed report, blockers, recommended next step; stop for review.

## ASK-002 — Model research
Research current small models, exact identifiers, licenses, Q4 sizes, context requirements and backend support. Compare candidates for 4/8/16/32 GB systems. Deliver shortlist with sources and uncertainty; no downloads.

## ASK-003 — Benchmark design
Specify reproducible terminal, debugging, safety and text cases; scoring rubric, cold/warm timings, memory measurements, failure thresholds and resource budgets. Obtain approval before running inference or downloading weights.

## ASK-004 — Backend and UX decisions
Compare Ollama, llama.cpp server and embedded options; verify API and lifecycle behavior, installation, privacy, CLI syntax and hardware recommendations. Propose architecture decision records.

## ASK-005 — Desktop design research
Compare native Rust GUI frameworks, platform shortcut/clipboard restrictions, sidebar and centralized hub design, optional packaging and idle resource costs.

## ASK-006 — Review gate
Consolidate evidence, resolve decisions, propose MVP acceptance criteria and request explicit owner approval before implementation.

## Acceptance and evidence for research
- ASK-002 → research/models.md. For each tier include at least one verified candidate or document the gap. Link model card, license and exact artifact. Separate file size, memory estimate and measured peak. Flag unverified templates and unsupported backends.
- ASK-003 → research/benchmarks.md. Supply case IDs, synthetic inputs, expected outcomes, scoring examples, run matrix and blank results schema. Include a disqualified example and a tie. No runs.
- ASK-004 → research/architecture.md. Link versioned API evidence. Specify request, stream, cancellation and failure behavior per adapter. Include CLI examples, exit codes, threat model and unresolved tradeoffs.
- ASK-005 → research/desktop.md. Provide a sourced platform and permission matrix, framework comparison, fallback flows and idle measurement protocol.
- ASK-006 → PROJECT_PLAN.md. Trace every v1 requirement to acceptance evidence or an open question. Record owner decisions and separate permissions for benchmark, downloads and implementation.

## Future backlog, locked
Each row defines scope and required evidence. Paths are proposed and confer no write authority.
| ID | Scope | Acceptance evidence |
|---|---|---|
| ASK-007 | benchmarks/ only | Approved hardware runs, reproducible raw metrics, failures and go/no-go by tier |
| ASK-008 | Cargo manifests, src/cli*, src/input*, tests/ | Offline argument, pipe, truncation and help tests with bounded memory |
| ASK-009 | src/context*, src/prompt*, src/safety*, src/output*, tests/ | Synthetic privacy, injection, chunk boundary and terminal tests pass |
| ASK-010 | src/backend/, src/main.rs, tests/ | Mock streams and approved Ollama smoke test cover all v1 actions and cancellation |
| ASK-011 | src/config*, src/setup*, src/models*, src/doctor*, tests/ | Offline setup, explicit consent, model override and remediation transcripts |
| ASK-012 | tests/, docs/, packaging/, release metadata | Linux clean install, resource results, license review, checksums and rollback procedure |
| ASK-013 | src/backend/, tests/, docs/ | llama.cpp parity report against the same fixtures |
| ASK-014 | desktop/, tests/, docs/ | Hotkey and selected-text prototype, denied permissions and idle measurements |
| ASK-015 | desktop/, tests/, docs/ | Optional hub, sidebar and platform expansion reviewed separately for privacy and resource cost |
