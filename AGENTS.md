# Agent operating instructions

## Product boundary · applies to Codex and every delegated worker

Read the active scope at the top of PROJECT_PLAN.md and TASKS.md first. ASK is a local OS personal assistant. Every product change must name a current workflow ID, a user-visible outcome and a way to verify it. A necessary reliability, privacy or safety fix may support that workflow. Pass these limits to every worker. Schedule by dependencies in TASKS.md. Dispatch independent ready assignments concurrently across workflow IDs. There is no fixed worker count. Keep one writer per file, isolate each worker and reserve shared integration files for Codex. Respect available resources and service limits. Only block work that depends on a failed check. Do not assign durations or calendar slots unless requested.

Do not revive historical plans, expand text utilities or start unrelated product tracks on your own. Record off-scope ideas separately and wait for an explicit owner decision to change the scope. Routine maintenance and direct owner instructions remain allowed.

Project: ask. Canonical workspace: /home/redark/Projects/ask.

Owner permits relevant installed Antigravity skills. Check availability and scope before delegation. Consider code-reviewer for diffs, qa-sentinel for verification and runtime-reliability for resource tests. Keep existing approval gates. Record actual skill use and evidence separately from discovery.

Read PROJECT_STATE.md, TASKS.md, DECISIONS.md and PROJECT_PLAN.md before work. The owner retains final authority. Codex is the local orchestrator: plan, delegate, inspect diffs, verify tests and update state. AGY (Google Antigravity) is the intended execution agent. Use only documented, authorized interfaces and respect Google terms, permissions, quotas and rate limits. Do not automate unsupported interfaces, bypass quotas, rotate accounts or expose credentials. If no supported delegation interface exists, stop and report the blocker; use owner-approved manual task handoff. Do not claim delegation occurred without evidence.

Use GPT-6.2 for architectural reasoning and review, GPT-5.6 for focused routine work only when available and useful; model routing is not assumed available and token savings must be measured rather than presumed. Keep prompts scoped, reuse files, avoid recursive agent loops, and do not incur unauthorized API charges.

Each task must specify ID, objective, permitted files, constraints, acceptance criteria and evidence. Preserve existing files and inspect Git status before changes. Do not overwrite unrelated changes, access unrelated personal files or run destructive commands. Request approval before installations, downloads, paid operations, irreversible actions or scope expansion. Never report unrun tests as passing. Update project state and decisions after verified work.

Current gate: owner approved building a testable preview. Keep downloads, paid operations and publication gated. Resume from PROJECT_STATE.md and TASKS.md.

## Workspace discipline

Use TASKS.md as the only active queue and PROJECT_STATE.md for evidence. Keep the ten workflow IDs stable. Record decisions in DECISIONS.md. The owner wants the live graph at .archive/dashboard/index.html. Keep this local tool ignored. Do not recreate BOARD.html, a research tree or duplicate planning documents in the project root.

Follow the 188 numbered checklist steps in TASKS.md in order. Allow parallel drafting, but integrate and verify a contiguous prefix only. Never mark downstream tasks finished ahead of the first outstanding step. Use .archive/dashboard/track progress running at start, and progress queued N "evidence" to accept through N and stop. Keep worker commands and setup out of the product rows.

For each worker run inspect .archive/dashboard/runs.js if present. Reuse an existing queued graph or append a new graph before work. Never replace finished graphs. Read the local tracker instructions in .archive/dashboard/USAGE.txt. Wrap each AGY command, test and build using .archive/dashboard/track run. For manual steps use track set on start, handoff, completion or blocker. Record only short public task descriptions, never prompts, paths to personal files, credentials or model output. Update before ending a turn. The page refreshes from disk every 60 seconds without timed AI calls. Mark a command finish separately from verification. When the local tool is absent, report this and maintain TASKS.md normally.

Prefer explicit AGY --model gemini-helium-high for supported focused execution after checking availability. Check the resolved model before reporting it. Use independent workers or one native swarm for a given assignment, never duplicate both. Idea Council is for explicit owner-requested decision reviews only.

Keep new temporary scripts, generated reports, screenshots, experiments, downloaded notes and obsolete files under the Git-ignored .archive/ directory, grouped by purpose. Keep required test fixtures in tests/fixtures and application assets with their consumers. Standard Cargo build outputs stay in ignored target directories. Keep private data out of evidence. Verify that a checkout without .archive can still build and test.
