# ask — product and technical plan

## Active scope · personal assistant

**Press Super + A anywhere, ask for help with this laptop, and get a verified answer or a controlled action.** The terminal and desktop should share the same behavior. The test for value is what ASK can do using the user's actual machine, files, applications or explicitly supplied context.

### Admission rule

Name the everyday task, the local evidence or capability it requires, and the observable result. Link the change to one of the ten workflows on [the roadmap](TASKS.md). If it cannot meet these conditions, park it. The owner decides any expansion. Ten verified workflows trigger a product review, never automatic expansion.

### Operating rules

- Use Rust for tool selection checks, permissions, execution and verification. A small local model may interpret language. Treat its output as untrusted. Never pass generated shell commands to an executor.
- Keep core workflows usable without Ollama. Ask a focused question when the target is ambiguous. Never invent machine state or claim success based on a model response.
- Use narrowly scoped, requested context. Clear discards session references. No passive clipboard or activity tracking, cloud fallback or silent persistent memory.
- Show the target and effect before acting. Require confirmation for launches and writes, revalidate the target, handle cancellation and verify what actually happened. Offer recovery for reversible changes.
- Keep the native Rust desktop, adaptive theme and shortcut. Optimize for the existing CPU laptop.

### Paused

Translation, grammar, rewriting, general chatbot features, speculative infrastructure, model collecting and release engineering have no independent milestones. Keep working utilities available through natural requests on selected text. Hide dedicated writing controls from the default overlay. Never treat selected content itself as a tool request. Only resume investment when needed by an approved workflow or explicitly requested by the owner.

## First milestone · one complete job

From another application, press Super + A, ask for resumes in Documents, choose the Python one and open the intended file after confirmation. A user should never have to know which model, tool or mode handles the request. Prior selections must stay separate from the user's instructions.

The first release decision depends on completing this journey offline with real keyboard input, accurate matching, safe cancellation and a verified outcome. Passing tests for individual components is supporting evidence. Use [the execution queue](TASKS.md) for dependencies and parallel assignments and [observations](PROJECT_STATE.md) for the baseline.

## Product target · 21 December 2026

An everyday user should prefer ASK for finding, opening, moving and recovering files without learning commands. Put one focused input first. Use the wallpaper palette, keyboard navigation and clear file previews. Keep advanced model controls and diagnostics out of the primary flow. Judge progress through unassisted completion, natural requests, continuity, visual clarity and trust. The [roadmap](TASKS.md) defines the proposed 8/10 trial and mandatory recovery checks.
