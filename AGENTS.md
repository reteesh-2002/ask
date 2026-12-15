# Agent operating instructions

Project: ask. Canonical workspace: /home/redark/Projects/ask.

Read PROJECT_STATE.md, TASKS.md, DECISIONS.md and PROJECT_PLAN.md before work. The owner retains final authority. Codex is the local orchestrator: plan, delegate, inspect diffs, verify tests and update state. AGY (Google Antigravity) is the intended execution agent. Use only documented, authorized interfaces and respect Google terms, permissions, quotas and rate limits. Do not automate unsupported interfaces, bypass quotas, rotate accounts or expose credentials. If no supported delegation interface exists, stop and report the blocker; use owner-approved manual task handoff. Do not claim delegation occurred without evidence.

Use GPT-6.2 for architectural reasoning and review, GPT-5.6 for focused routine work only when available and useful; model routing is not assumed available and token savings must be measured rather than presumed. Keep prompts scoped, reuse files, avoid recursive agent loops, and do not incur unauthorized API charges.

Each task must specify ID, objective, permitted files, constraints, acceptance criteria and evidence. Preserve existing files and inspect Git status before changes. Do not overwrite unrelated changes, access unrelated personal files or run destructive commands. Request approval before installations, downloads, paid operations, irreversible actions or scope expansion. Never report unrun tests as passing. Update project state and decisions after verified work.

Current gate: research and design only. No application code, dependency installation or model downloads until owner approval. Resume from PROJECT_STATE.md and TASKS.md. The handover is not a live connection to the originating ChatGPT session.
