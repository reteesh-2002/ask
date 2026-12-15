# Project state

ASK-021 preview built. Five tests passed. Both models previewed CSS. 0.6B missed recall.

2026-12-16 — Baseline bc4016e passed three offline Rust tests. Codex inspected chat, streaming and output paths. One sandboxed AGY planning run returned four risks. Subsequent AGY test and documentation handoffs recorded in TASKS.md. Preserve untracked snake.html and tracked examples/snake.html. See PROJECT_PLAN.md for scope. No background agent is running.

Desktop watcher ask-progress.path watches this file. Keep line 3 a short public milestone. No ChatGPT schedule. See research/models.md for estimated budgets and open checks.

## ASK-016 — Open
Owner approved both downloads and local testing. Four responses verified, quality gate open. See research/models.md. Both models unloaded. Transient ask-ollama user service left running for testing with cloud disabled.

## 2026-12-15 — CLI alpha preview supersedes previous build gate
Owner requested a build before the research sequence finished. Codex implemented a reversible CLI slice. AGY returned five synthetic test designs via headless CLI. CLI warned plan mode was ineffective with slash commands disabled. Do not rely on that combination. Use explicit permissions for later delegation.
Release build and Clippy passed offline. Node mock exercised request handling and display. No live model test. Ollama inactive, user manifests empty. See README.md for preview and limitations. Next: user feedback, ASK-002 research and approved local model testing. Remote still pending.

## 2026-12-15 — ASK-001 complete, awaiting owner review
Actual workspace /home/redark/Projects/ask contains the five planning files. Intended /home/redark/project/ask absent. Git status reported no repository. No move or initialization. Scope was read-only inventory and official research plus owner-requested state maintenance in PROJECT_STATE.md, TASKS.md and DECISIONS.md only.

- OS release and lscpu: CachyOS x86_64, Intel i5-11400H, AVX2, FMA, AVX-512F/VNNI.
- free -h and df -h . snapshot: 15 GiB RAM, 7.3 GiB available, 15 GiB swap, 225 GiB disk available. No inference feasibility conclusion.
- Version commands: rustc and cargo 1.100.1, active codex-cli 0.177.4 (multiple paths), agy 1.5.30. pacman -Q: antigravity 2.40.0-1, ollama 0.40.22-2.1. llama-cli and llama-server absent from PATH. Service status untested.
- agy --help confirms print, plan, sandbox, timeout, JSON and ACP. See DECISIONS.md for sources and proposed controls. No agent task, account inspection, installation, model download, benchmark, tests or implementation. No model routing or token savings claimed.

## 2026-12-15 — Planning update
Initialized local Git on main. Remote connection pending.
Canonical workspace /home/redark/Projects/ask. Above inventory predates Git setup. Owner requested local Git on the existing project and is creating the remote separately. No remote URL supplied. AGY login --status confirmed Google OAuth sign-in without recording identity. No inference requested.

Next: ASK-002. Verify permitted data, effective permissions and zero-charge usage before delegation. If uncertain, hold AGY execution and report. ASK-002 through ASK-006 are planned, research conclusions pending. Application implementation, downloads and benchmark execution remain gated.
