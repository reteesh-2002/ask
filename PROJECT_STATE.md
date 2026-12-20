# Project state

## Current direction · 19 December 2026

Plain-text actions hidden on request. 127 CLI and 31 desktop tests passed. Release binaries rebuilt. Xvfb verified the plain editor view. ASK-058 remains next.

The assistant scope in PROJECT_PLAN.md supersedes all older plans. ASK-058 is ready for a baseline test. No new workflow is claimed verified. The previous [board snapshot](docs/preview-board.js) and preview records remain available. This change affects planning and dashboard data only.

## Previous development records

## Five-phase skeleton · preview 2

Three AGY QA Sentinel preflight requests returned advisory cases, including a truncated search response. Codex implemented and verified the changes. 126 CLI, 31 desktop and 4 specialist tests passed. Formatting, targeted Clippy, release binaries, package checksums, isolated staged checks and Xvfb draft review passed. See [evidence](docs/SKELETON.md).

## Alpha build · 19 December 2026

Ten additional AGY sessions supplied fixture drafts and technical reviews. Codex integrated and tested the Rust changes. 125 CLI, 28 desktop and 4 specialist tests passed. Clippy passed on the CLI binary, backend example, inventory test and desktop and specialist targets. Unsigned Arch package in dist extracted and passed checksum, launcher validation and a [two-file Xvfb check](research/ask050/desktop-smoke.png). No host install or publication.


## ASK-048–057 · 19 December 2026

12 AGY advisory sessions applied plan-master, code-reviewer, security-verifier, runtime-reliability and qa-sentinel instructions. Codex executed the checks. Offline all-target suites passed 121 CLI, 27 desktop and 4 specialist tests. Strict Clippy passed for the CLI binary and all desktop and specialist targets. Root and desktop release builds passed. Three Xvfb toggle cycles and a disposable CLI staging and removal check passed. No live web request, model benchmark, package installation or publishing. See [delivery plan](docs/ASK-048-057.md).

## ASK-045B · 19 December 2026

Replayed the selected BOARD.html path in the release Iced overlay on Xvfb with a synthetic PRIMARY provider. Static title, labels and script references returned locally. 111 CLI and 27 desktop tests passed.

## ASK-046 and ASK-047 · Release review · 19 December 2026

Built both releases offline. CLI 110 tests, desktop 27 including socket tests. Strict CLI binary and desktop Clippy passed. Six AGY CLI drafts completed in isolated copies. Codex reviewed, shortened the comparison and test code, integrated and verified. No named AGY skill invoked. See [release evidence](docs/ASK-046-047.md#release-evidence).

## ASK-046 and ASK-047 · 19 December 2026

Five AGY plan-mode sessions returned source reviews. Codex checked findings against current code. Workflow ready. No application changes or release tests in this pass.

## ASK-039C · 18 December 2026

Release rebuilt. All 19 desktop tests and Clippy passed. Three isolated D-Bus/Xvfb cycles kept chat alive and captured synthetic text once per opening with tray off.

## ASK-039B · 18 December 2026

Restored the selection binding in the user Hyprland Lua config. Reload showed one Super + A binding and no errors. Noctalia registered the test window and removed and restored its tray icon. A D-Bus Quit ASK event exited the test window. 80 CLI and 19 desktop tests passed, including saved tray settings.

## ASK-042, ASK-043 and ASK-045 · 18 December 2026

Shared file search, RAM routing and follow-ups now run in CLI chat and the Iced desktop. Both release builds passed offline tests and Clippy (79 CLI and 19 desktop including socket tests). Replayed RAM and synthetic resume conversations under Xvfb. CLI synthetic PDF preview and Clear passed. Native Hyprland shortcut still needs a separate check.

## ASK-046A · A5 pilot

Built local Harper and two OPUS helpers via one optional Rust binary. 77 CLI, 10 desktop/socket and 4 helper tests passed, targeted Clippy clean. Xvfb verified grammar output and language menu. [Synthetic results](research/ask046a/specialists.md#local-pilot-after-approval).

## ASK-046A · Specialist review

Reviewed translation, English correction and summarization candidates. [Sources and test plan](research/ask046a/specialists.md). No installations or model tests in A5.

## ASK-046A · CPU and runtime trials

44/48 requests completed on the same Granite GGUF. CPU package reached 100°C and the run stopped. Temporary servers exited. Both benchmark unit tests and targeted Clippy passed. [Results](research/ask046a/runtime.md).

## ASK-046A · Mode preview

[Performance preview](docs/ASK-046A.md) built and tested. Balanced auto summary ran 6 calls in 20.7 s. Deep budget was 97 groups, timing unmeasured. 87 tests passed. No thread changes.

## ASK-044 · Whole-selection preview

Rebuilt both releases. 74 CLI and 9 desktop/socket tests passed, Clippy clean. A simulated model checked all five actions across 1,200 multilingual rows. CLI previews covered 160,135 bytes for each action, without running the entire report. Xvfb verified cancellation on 24,600 synthetic bytes. Live Hindi probes lost details or altered meaning. Translation quality remains open.

## ASK-044 · Large selections

Release rebuilt. Xvfb with a substituted reader opened 160,135 bytes as 42 pages. Local highlights reduced the report to 1,275 bytes of source material. Live auto summary returned two matching excerpts in 4.6 seconds. CLI accepted 1 MiB and rejected one extra byte. 72 CLI and 8 desktop/socket tests passed. Clippy passed. Actual browser selection transfer still needs confirmation.

## ASK-044 · Selection transformations

Rebuilt CLI and desktop. 71 CLI and 7 desktop/socket tests passed, plus Clippy for CLI and desktop. A synthetic 4,211-byte summary matched the source across three batches in about 19 seconds. Preview accepted 16,384 bytes and rejected 16,385. Qwen corrected grammar retaining 16 GB and 180 seconds. Escape stopped an active synthetic selection request under Xvfb. Longer inputs may be slow and lose context between parts.

## ASK-039 · Shortcut reliability

Super + A now dispatches on press. Selection reads run off the UI thread. Three native launches with a 1.5 second synthetic reader mapped in 40, 74 and 41 ms. Hyprland reported one non-repeating press binding and no config errors. Physical key timing remains unverified.

## ASK-038–041 · 17 Dec 2026

[Preview and open checks](docs/ASK-038-041.md) · 68 CLI and 7 desktop/socket tests passed. Desktop and benchmark Clippy passed. Codex implemented the Rust prototypes. One sandboxed AGY text review returned five socket test ideas. No skill invocation verified. Temporary Ollama instances stopped. Xvfb exercised Escape and two synthetic summaries. The minimal input produced an unhelpful answer. A release note produced a faithful but verbose [summary](research/ask038/answer.png). Native floating geometry verified separately. No persistent shortcut or service installed.

## Workboard · 2026-12-17

[BOARD.html](BOARD.html) tracks the proposed ASK-038 through ASK-057 roadmap following the eight reports and architecture PDF review. ASK-037 is the last committed app revision.

## ASK-037 · Desktop identity

The Rust desktop uses an original angular wordmark and waveform, numbered local tools and a left-aligned activity log. Verified the release with Xvfb, light and dark palette reload, compact layout, stats, desktop tests and Clippy.

## ASK-036 · Rust desktop

The Iced release replaces the Python desktop. See README.md for launch instructions. Two sandboxed AGY text reviews covered palette test cases and process cancellation. Codex implemented the Rust changes. No AGY skill use was reported. Xvfb verified a live switch to a synthetic light palette, a malformed rewrite, compact resizing and a local stats request. The two weather prompts from the screenshot now explain that live weather is unavailable. No web service was added. Native Wayland testing remains open.

## Prior previews

ASK-031 through ASK-035 have local preview builds. See TASKS.md for remaining acceptance work.

Seven sandboxed AGY sessions supplied drafts for inventory, benchmark, plan grammar, web extraction, schedule timing, desktop styling and subprocess handling. Codex integrated and verified the changes. No individual AGY skill invocation was verified.

Verification included 67 passing Rust tests, 50 planner examples, four offline Python web tests, a temporary scheduler with a duplicate worker attempt and 20 CLI/GTK stdout comparisons using a mock backend under Xvfb. Disconnect, cancel and clear passed. Sample GTK RSS was about 78 MiB with software rendering vs 320 MiB with graphics initialization. These are virtual X11 samples. All three desktop shortcuts returned live local data. Settings were exercised in a temporary home. No active schedules, services or changes to routing defaults were requested or left behind.

ASK-030 project creation preview · Qwen generated HTML and confirmed save passed in a temporary HOME.

AGY drafted parser tests. Codex implemented and tested the project flow. The live fixture contained keyboard input, score and restart handlers. No generated code was executed and gameplay is unverified. No user project was created.

CSS chat follow-up fixed · 57 tests passed · release rebuilt.

AGY drafted the clarification regression test. Codex corrected its chat invocation and tested the complete conversation using a synthetic HTML file. One Qwen call proposed three colors in 4.4 seconds. No rendering or changes to user files. Preview-only and declined requests no longer count as failures.

ASK-027.5 to ASK-029 preview built · 55 tests passed · local commits only.

Baseline 65b56dd, grouped memory 00525f1, preferences be2253c and ranked search with line digests c6670f8. Three parallel sandboxed AGY sessions supplied grouping, storage and ranking drafts. Codex integrated, tested and refined them. No remote configured. Personal files and generated results remain untracked.

Granite selected five verified source lines over two synthetic CSV chunks. Offline RAM fallback passed. In a four-request synthetic advisory probe Granite selected windows twice, even for a single process, while Qwen chose inspect twice. The validator rejects inapplicable choices and the revised schema excludes windows for single processes. The sample is too small to change defaults. No PDF runtime support or automated routing promotion.

ASK-027 preview built · 49 tests passed · local app discovery, file search and process memory.

Four sandboxed AGY sessions supplied search, RSS parsing, desktop parsing and CLI test drafts. Codex integrated and corrected the chat fixture. No individual AGY skill invocation verified. Formatting, Clippy, offline tests and release build passed. Live checks found Mindustry and returned five RSS rows. Decline and piped approval were tested with the real binary. An isolated build substituted a dummy launcher to test the affirmative path. No application was opened. Flatpak and AppImage discovery tested with fixtures.

ASK-026 package follow-ups · pacman checks now retain the current package across short follow-ups and suggest unique cached spelling matches. AGY drafted the chat regression test. Codex verified the reported transcript locally.

ASK-026 preview built · on-demand Ollama, summaries, package checks and chat formatting.

Three sandboxed AGY print sessions supplied package, UI and CLI test drafts. Codex integrated and verified. No individual AGY skills confirmed. Live release checks found VS Code through pacman and summarized a synthetic note. A temporary build using a separate loopback port and unit verified cold startup, disabled startup, offline preview and reuse. Only the test unit was stopped. No downloads or new permanent services.

ASK-025 preview built · 30 tests passed · live tool selection verified.

Three sandboxed AGY print sessions drafted intent normalization, aggregate Linux readers and offline tests. Codex integrated and tested the release. No individual AGY skill use verified. Granite initially selected RAM for transfer counters. Added direct handling and conflicting-keyword rejection. Live auto replay returned uptime and network readings for two novel phrasings plus three offline responses, zero failures. Temporary loopback Ollama stopped after testing. Defaults unchanged. No downloads. Model selection outside the tested phrasings remains experimental.

Code cutoff previews added · offline tests and Clippy passed · release rebuilt.

Code requests now target a shorter response. Token-limit errors show incomplete code on stderr without writing the target or adding partial answers to chat history. Mocked both Ollama endpoints. Live Gemma completion remains unverified.

Replayed all three reported RAM phrasings offline with zero model requests. Checked available and total GiB against /proc/meminfo. The matcher handles common typos and wording variants while leaving how-to and purchasing questions on the assistant path.

Four parallel sandboxed AGY print sessions supplied the scorer, Linux readers, CLI tests and edit schema. Codex integrated the changes and personally ran formatting, Clippy, the offline suite, release build and live smoke tests. No skill invocation inside AGY was verified. The release supports offline stats, session model choice, opt-in auto routing and structured CSS previews. A real two-turn auto session switched once. A temporary CSS test initially proposed extra padding. After restricting the schema and validator it proposed the requested color alone. No game files changed.

See research/ask024/README.md for benchmark caveats and remaining evaluation. Defaults unchanged. No installations or publication. No AGY jobs left running.

Reviewed the supplied architecture research and obtained AGY feedback. See research/ask024-review.md, PROJECT_PLAN.md and TASKS.md. No implementation or new inference trials in this review. ASK-023 results remain in research/ask023/report.md.

2026-12-16 — AGY designed the protocol, contributed Linux questions and formatted aggregate results. Codex ran local Ollama trials and verified the interactive report in research/ask022/report.html. No defaults changed. Previous Gemma installation verified.

2026-12-16 — huihui_ai/gemma3-abliterated:1b-q4_K_M (7f4e77b1e9cd, 806 MB) verified by Ollama and listed in ASK. See research/models.md for results.

2026-12-16 — Owner approved both community downloads. Ollama verified SHA-256 for huihui_ai/qwen3-abliterated:0.6b-v2-q4_K_M (027f06ec2683) and huihui_ai/qwen3-abliterated:1.7b-v2-q4_K_M (6bd3771e56ee). Use --model or ASK_MODEL. Default unchanged. Community model quality untested.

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

## Workspace cleanup

Moved standalone demos, the existing Snake backup, empty legacy web directory, Arch staging directories and revision 1 archive into ignored `.archive/preview-cleanup/`. Revision 2 remains in dist. Both checksums, offline Cargo checks for all three manifests and dashboard data syntax passed. No tracked application files removed.
