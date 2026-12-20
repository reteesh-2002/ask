# ASK · five-phase skeleton

> Historical preview plan. Follow the [active assistant scope](../PROJECT_PLAN.md) and [current queue](../TASKS.md).

A working path in each phase is the first milestone. An acceptance check stays open until its specific evidence exists. Packaging early lets us test the same binaries across phases. [Board](../BOARD.html) · [Full scope](ASK-048-057.md)

| Phase and tasks | Working path | Next acceptance check |
|---|---|---|
| 1 · 038–041 | Offline capabilities report, shortcut, overlay and socket prototype | Measure first press, focus, dismissal and resource use on AC and battery across 100 real shortcuts |
| 2 · 042–045, 046A | Selection and editor input, deterministic line operations and JSON actions alongside model and specialist routes | Test with Ollama stopped and running. Score typos, Hinglish, translation meaning and long selections |
| 3 · 046–049 | Local diagnostics and proposals, terminal CSS undo, desktop single-block review and one draft undo | Test stale targets and cancellation. External editor replacement requires a target-aware adapter. Check live opt-in web timeouts |
| 4 · 050–053 | Explicit-file citations, related terms, preference controls, CPU pilot and 214 prompt previews | Review generated fixtures. Replay with context, measure relevance and score answers independently of routing |
| 5 · 054–057 | Desktop entries, editor stdin, packaged companions and offline package checker | Test real install, upgrade, downgrade and removal on disposable Arch. Review permissions, accessibility, licenses and release evidence |

## Four-week refinement plan

Proposed cadence. Each week ends with a runnable build and an updated board. Move unfinished checks forward with their evidence.

1. **Everyday use.** Log missed shortcuts by app, repeated launches, focus and cancellation. Fix reproductions before changing the default backend. Check both wallpaper palettes.
2. **Edits and recovery.** Exercise draft review, keyboard navigation, Clear, undo, no-op edits and stale destinations. Prototype one editor adapter with explicit approval and an unchanged-source check. Keep copy available.
3. **Quality and performance.** Score the 28 source examples with context first. Review the other 186 drafts, then expand replay. Record unsupported cases, model errors, latency, memory and bilingual review separately. Use measured misses to decide whether embeddings justify their cost.
4. **Distribution.** Rebuild from clean sources, exercise the package lifecycle and run the same workflows outside the checkout. Resolve release blockers before any publication decision.

## Evidence and limits

126 CLI, 31 desktop and 4 specialist tests passed. The staged checker ran with an empty PATH for the ASK subprocess and a disposable HOME. It exercised companion discovery, deduplication, malformed JSON, related and literal search, source preservation, deleted files and launcher validation. The package selector switched between extracted revisions 1, 2 and 1 and was removed without touching a synthetic setting. This simulated switching installations without a package manager.

The Xvfb session piped First, Second, First to the packaged desktop, ran unique lines, opened [Review](../research/skeleton/review.png) and clicked [Use as draft](../research/skeleton/draft.png). The draft retained two lines and exposed Undo and Copy. Editor input and session drafts have distinct labels. Review shows one contiguous changed region. No external application text was modified. Optional synonym lookup uses a small fixed vocabulary. Embeddings, continuous monitoring and unattended automation are outside this build.
