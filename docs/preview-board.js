// Trusted local data. Each row is [ID, title, status, owner, acceptance check, optional progress or evidence].
window.askBoard = {
  updated:"19 Dec 2026", revision:"bc9d9d8", current:4,
  headline:"Five phases · working skeleton",
  note:"One working path per phase. 161 tests passed. Open the four-week plan in docs/SKELETON.md for remaining checks.",
  demo:"Pipe text to ask-desktop --stdin → unique lines → Review → Use as draft → Undo draft",
  milestones:["Foundation","Everyday use","Safe actions","Personal tools","Distribution"],
  groups:[
    [
      ["038","Hardware & model benchmarks","Review","Codex","Compare cold and warm runs, quality, CPU, temperature, memory, swap and latency on installed models.","Offline capabilities report added. Hardware and battery trials remain open."],
      ["039","Global shortcut & text selection","Review","Codex","Run 100 selection cycles across browser, terminal, editor and Electron on Hyprland. Check focus, consent and clipboard integrity.","Press binding verified. Three native startup checks passed. Physical shortcut trials pending."],
      ["039B","Shortcut and tray","Review","Codex","Check Super + A, tray quit and saved enable or disable setting.","One binding active. Noctalia registration, toggle and Quit passed via D-Bus. Physical click pending."],
      ["039C","Super + A toggle","Review","Codex","Open, dismiss and reopen the overlay without affecting desktop chat.","Native Wayland overlay focused and dismissed with synthetic input. Physical key test pending."],
      ["040","Adaptive Iced overlay","Review","Codex","Verify keyboard controls, cancellation, contrast, resizing and live wallpaper palette changes on native Wayland.","690 × 510 floating on Hyprland. Escape and local summary tested under Xvfb."],
      ["041","Background service prototype","Review","Codex","Test local socket permissions, cancellation and standalone CLI fallback. Compare wake time and idle cost with and without askd.","2.56 MiB sampled RSS. Slower p95 than standalone. Keep off by default."]
    ],[
      ["042","Shared Rust core","Review","Codex","Replay identical CLI and overlay requests and compare output and permissions.","Shared Rust file and RAM routes tested in CLI and Iced under Xvfb. Native shortcut checks pending."],
      ["043","Intent routing","Review","Codex","Score typo, Hinglish, ambiguity and follow-up cases. Verify live facts bypass inference.","Tested Hinglish, RAM typo, topic change and clarification without inference. Wider phrase coverage pending."],
      ["044","Text transformations","Review","Codex","Evaluate rewriting, translation, formatting, explanations and summaries with preview and copy.","Offline line actions and JSON buttons. Live translation quality still needs review."],
      ["046A","Document performance","Review","Codex","Compare coverage, calls, elapsed time and exact source matches. Keep full transformations intact.","A4 stopped after 44 trials. A5 pilot tested on 40 grammar and 30 translation lines."],
      ["045B","Selected file inspection","Review","Codex","Selected local path plus explicit question yields source evidence without inference.","Verified BOARD.html in the release overlay with synthetic selection."],
      ["045","Session context","Review","Codex","Resolve references to selected text and recent results. Verify clear resets all references.","Tested latest file, excerpts and Clear with synthetic documents. Selection stays separate."]
    ],[
      ["046","Permissions & structured actions","Review","Codex","Test denied operations, stale confirmations and changed targets.","Terminal and Iced approval tested. Denial, expiry, replay, stale targets and symlinks covered."],
      ["047","Linux diagnostics","Review","Codex","Compare multiple live samples and distinguish measured pressure from possible causes.","Three samples in about 0.5 s. Offline repeat checks passed in CLI and desktop."],
      ["048","Safe editing & undo","Review","Codex","Reject no-op edits, detect changed files and test atomic writes, private undo and opt-in replacement.","Xvfb review and Use as draft passed. Session undo tested. External replacement pending."],
      ["049","Rust migration & isolation","Review","Codex","Remove Python runtime helpers. Verify filesystem scope, symlinks, offline behavior and network consent.","Rust web migration built offline. Consent, IP filters and extraction tested. Live HTTPS and timeout trials pending."]
    ],[
      ["050","Inference backends","Review","Codex","Compare Ollama and llama.cpp on identical workloads before changing defaults.","Both engines scored 2/4 exact on Qwen3 0.6B. Keep Ollama. Longer trials pending."],
      ["051","Document intelligence","Review","Codex","Test scoped full-text ranking and summaries linked to source passages.","Related terms opt-in with citations, spaces and literal fallback tested. No persistent index."],
      ["052","Personal preferences & memory","Review","Codex","Verify opt-in storage, inspection, changes and deletion.","Project and global language preferences added. Private mode and preference tests passed."],
      ["053","Evaluation & alpha build","Review","Codex","Validate the 28 research examples, complete the 214-case suite and run regression checks.","28 exemplars and 186 draft cases. 214 previews checked. Answer scoring pending."]
    ],[
      ["054","Arch packaging","Review","Codex","Test clean installation, uninstall and rollback.","Extracted 1 → 2 → 1 and removed temporary link. Real Arch lifecycle pending."],
      ["055","Desktop integrations","Review","Codex","Verify launcher, file manager, editor and shell workflows with permission checks.","Packaged --stdin and draft review exercised in Xvfb. Physical editor and Wayland checks pending."],
      ["056","Optional extensions","Review","Codex","Evaluate semantic search, automation and additional desktops against measured demand.","Related terms extension runs per query. Semantic indexing and automation deferred."],
      ["057","Stable release","Review","Codex","Complete accessibility, security, documentation and release reviews.","Revision 2 staged checker and checksums passed. Clean build, accessibility and release audit pending."]
    ]
  ],
  activity:[
    ["Skeleton · preview 2","126 CLI, 31 desktop and 4 specialist tests passed. Staged desktop review verified. Physical desktop and Arch lifecycle tests pending."],
    ["ASK-048–057","Combined release roadmap in docs/ASK-048-057.md. CLI 125, desktop 28, specialists 4 tests passed."],
    ["ASK-053","214 prompt previews checked. Context-aware quality scoring pending."],
    ["ASK-046A · Pilot","91 tests passed. Grammar and offline OPUS actions installed. See research/ask046a/specialists.md."],
    ["ASK-046A · A5","See research/ask046a/specialists.md for model sizes, license checks and pilot criteria."],
    ["ASK-046A · A4","Ollama 490 ms vs direct 491 ms warm median at 4 threads and 4096 context. See research/ask046a/runtime.md."],
    ["ASK-046A","Mode selector verified under Xvfb. Nine output lines matched the source. No model downloads."],
    ["ASK-044","Removed page controls. Verified Cancel in the overlay. All five actions previewed on the 160,135-byte report."],
    ["ASK-044","78 tests passed. Multi-part summary, rewrite and Escape cancellation verified on synthetic input."],
    ["Milestone 1","68 CLI and 7 desktop/socket tests passed. See docs/ASK-038-041.md for evidence."],
    ["ASK-041","AGY supplied five socket edge cases for independent validation."],
    ["Planning","Eight reports and the architecture PDF reviewed. Five milestones proposed."],
    ["ASK-037 · Verified","Desktop identity, compact layout and palette reload checked under Xvfb. Native Wayland checks remain open."]
  ]
};
