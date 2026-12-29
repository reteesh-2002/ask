# ASK · first-use review · 21 December 2026

**Would I keep the shortcut?** For a quick memory check, yes. To find a resume while applying for a job, I would switch back to the file manager. I had to know the right mode, guess the exact wording and remember a result number.

## First five minutes

The normal window looks clean. Its three examples are system overview, memory by process and model inventory. They make ASK look like a system monitor. I would show “Find my resumes”, “What's using my RAM?” and “Create a folder” instead. Model choice and speed can stay in settings.

The command bound to Super + A opened a selection error when nothing was highlighted. It offered “Use normal mode” but still asked what to do with the missing text. With unrelated text highlighted, my file search returned a technical Ollama error. Starting from normal mode made a bigger difference than changing anything about the model.

| Task | Result of the offline desktop trial |
|---|---|
| 058 | “Find my resumes in Documents” missed all three synthetic files and suggested searching Documents again. “find resume in Documents” found both Resume files and a CV. Missing Desktop returned “root is not a directory”. |
| 059 | “show the second one” immediately after search displayed the correct path. “open the Python one” looked for an app, although two Python files were visible. The next ordinal request lost the search. |
| 060 | Grouped memory usage, available RAM and a shared-page caveat appeared. Useful without a model. |
| 061 | Two short intervals produced an honest “no clear bottleneck” answer. No sustained slowdown was tested. |
| 062 | Correctly reported the installed Git package and version. Typo handling remains open. |
| 063 | Asking about project changes in a synthetic Git working directory fell through to the unavailable model. No repository picker appeared. |
| 064 | A synthetic user launcher was recognized and restricted to preview. A trusted system launch was not exercised. |
| 065 | ASK showed the exact Reports folder, asked for approval and created it in the disposable Downloads directory. Verified on disk. |
| 066 | “organize my downloads” gave a model error instead of asking which files to organize. No moves tested. |
| 067 | “remember my certificates folder” gave a model error instead of asking for a path. No memory was saved. |

## Evidence and limits

The desktop release ran under Xvfb with a disposable HOME. The test drove the same --selection entry point used by the shortcut and the normal window. A substitute selection reader returned empty or unrelated text. A substitute curl returned exit 7 to simulate unavailable inference. The restricted PATH can affect external tools. This did not test physical key delivery, real Wayland focus, live inference, persistence or a successful external app launch. AGY QA Sentinel supplied suggested checks only. Codex ran the trials.

## Workspace

TASKS.md is the active roadmap. Previous dashboards, research, standalone benchmark tools, old documents, local packages and test evidence are in the ignored .archive directory. The test inventory still requires the datasets under tests/fixtures/benchmarks. The remaining targets passed 160 tests and all three release builds. Counts exclude archived example targets. No application behavior changed during this review.

## Planning follow-up · 21 December 2026

The next build remains ASK-058. The roadmap now prioritizes everyday file operations and an 8/10 first-user target. No application change or live file action in this planning pass.

A release CLI chat replay used an isolated home, three synthetic files named Cloud Resume.txt, Python Resume.txt and Python CV.txt, an unrelated Meeting notes.txt and a curl stub returning exit 7. Each request used a fresh session. The score counts filenames in stdout, not ranking accuracy. No model inference was needed.

| Exact input | Relevant names returned | curl attempted |
|---|---:|---|
| find resume in Documents | 3 | No |
| find resumes in Documents | 0 | No |
| Find my resumes in Documents | 0 | No |
| find my resume | 3 | No |
| find my CV | 3 | No |
| find my résumé | 3 | No |
| find my resuem | 3 | No |
| show me my resumes | 0 | Yes |
| where is my resume? | 0 | Yes |
| could you find my resume in Documents? | 0 | Yes |
| search Documents for my resume | 0 | Yes |
| Documents mein mera resume dhundo | 0 | Yes |

Five complete matches in twelve prompts, two empty local searches and five curl attempts. No unrelated filename appeared. This small scenario is a regression baseline, not a general model accuracy score.

“Why is my laptop slow?” measured two local intervals over 500 ms. “What's consuming my RAM?” also stayed local. “Why is this computer lagging?” and “What is using my CPU?” attempted curl. The latter two therefore need local routes. No controlled inference comparison was performed. Code review found unconditional desktop search reset on a non-file route and model inventory initialization at startup. Neither proves active inference.

All 15 tests in approval, diagnostics and search_context passed. Four AGY planning sessions used focused excerpts of plan-master, qa-sentinel, runtime-reliability and code-reviewer. Their suggestions informed focus, unseen phrasing, sample validity and recovery cases. Codex ran the tests and wrote the roadmap. Evidence resides under the ignored .archive/plan-2026-12-21 directory.

## Execution plan revision

The active queue is dependency-based. The first demonstration joins ASK-058 and ASK-059. Independent implementation and tests can be dispatched concurrently across all ten IDs. No implementation worker is running from this planning pass.

Four parallel AGY CLI planning sessions received the installed plan-master, qa-sentinel, code-reviewer and runtime-reliability skill instructions. Their advisory results informed task boundaries, fixture isolation, recovery checks and measurement isolation. Codex rejected proposed dependencies between persistent memory and session selection, and between folder creation and opening existing files. Private planning output is in .archive/dispatch-n9YcTi. No application changes or new runtime test results in this pass.

## Local execution dashboard

The ignored .archive/dashboard/index.html renders separate run graphs using runs.js and a Rust command tracker. Browser checks passed at four widths, including a real 60-second refresh, filters and a blocked step. Independent command tests verified simultaneous successful and failing jobs. The planning graph was reconstructed from the existing AGY reports. ASK-058 remains queued. No permanent service was installed. Command status is automatic only for wrapped processes. Manual work needs explicit updates.

AGY 1.5.30 listed Gemini Helium High and resolved the saved legacy alias to that model during the planning run. Idea Council was inspected only. See AGENTS.md for the execution policy.

## ASK-058 · steps 001–032 verified

The execution canvas mirrors the numbered checklist in TASKS.md. A Chromium replay verified 188 unique product steps in 47 rows, ordered from left to right. Setup jobs are retained separately. The tracker advanced a copied fixture from 032 to 033 without changing the real queue.

Six parallel AGY Helium High sessions supplied a dependency review, candidate test prompts, privacy, startup and recovery checks, and a proposed Rust parser. The parser draft omitted plurals and excluded “show”. Codex revised the grammar, implemented the desktop changes and ran the checks. The generated prompts require independent review before the unseen trial.

- 001–016. The release shortcut command opened without clipboard or model calls under Xvfb. A second invocation closed it. A synthetic selection was read only on request. Detaching it and failing to read it both preserved the draft. The example filled the input without executing. Delayed selection generation checks passed in the desktop suite. Physical focus behavior remains unverified.
- 017–028. CLI tests covered singular and plural, accents, aliases, explicit roots, typo handling, Hinglish, other filenames, negative commands, missing and empty folders. Search regression tests covered limits, ordering, hidden entries and symlinks.
- 029–032. All 12 baseline prompts returned three intended synthetic files in CLI chat, one-shot tests and the desktop overlay with inference unavailable. The earlier chat baseline was 5/12. An immediate ordinal follow-up worked. This measures those prompts only. cargo test --offline --locked --all-targets passed 127 root and 33 desktop tests. Targeted Clippy and both release builds passed. The desktop replay used Xvfb with simulated clipboard and curl. Raw evidence is local in .archive/line-work.

## ASK-058 · 033–046 verified · 25 December 2026

Files precede folders. Exact names and literal tokens beat aliases, templates and backups rank lower, and duplicate paths remain distinct. Arrow navigation keeps a wrapped absolute path, file type and parent visible. An initial Xvfb run caught clipped names and lost input focus. The corrected build accepted a second search. Cancel and Clear invalidate the scan and its receiver. Rust tests checked stale responses, unrelated selection exclusion and unchanged access time on a synthetic file.

Five AGY Gemini Helium High sessions supplied adversarial ranking and UI feedback and three prompt sets. Code Reviewer and QA Sentinel were requested as roles. Skill execution was not independently confirmed. Codex implemented and verified locally. Release builds and formatting passed. 130 CLI and 34 desktop tests passed. Xvfb light and dark screenshots at 125% showed wrapped paths and visible controls. Dashboard navigation and refresh checks passed.

CLI and Xvfb desktop returned the three expected synthetic files for all 12 baseline prompts. CLI positive scores before tuning each set were 3/20, 4/20 and 18/20. Final replays scored 20/20, 18/20 and 20/20. “Old and new” and “tucked away” requested clarification. All 30 negative CLI previews avoided discovery. General prompts were previewed only. Local evidence lives in .archive/search33/.

047 blocked on physical trials. Hyprland lists Super+A and its Lua config loads the project binding. Run ten real open/close cycles each from browser, editor and terminal. Check first character, missed presses, duplicate windows and focus restoration. Record cold and warm timings separately. Model-on/off verification remains pending. No new file mutation or opening features.

## 27 December · numbered result routing fix

The reported “open number 7” reached the app launcher. Both chat surfaces now resolve numbered previews by display order. The CLI regression covers equal timestamps, invalid indices, folders, summary, correction and Clear. The release overlay displayed the seventh synthetic PDF under Xvfb with no inference. Evidence in .archive/open7/pdf.png. No user document accessed. The ordered checklist remains at physical test 047.

## 29 December · ASK-059 local preview · baseline 3b629f5

Seven parallel AGY CLI calls requested Gemini Helium High for phrase parsing, basename matching, QA scenarios, UI state, identity review, viewer planning and folder clarification. Drafts only. Codex implemented the shared Rust resolver and desktop selection control. External viewer and new folder behavior remain pending.

Offline locked cargo test --all-targets passed 132 root tests and cargo test --manifest-path desktop/Cargo.toml --release passed 35. Both release builds succeeded. CLI and Xvfb used synthetic files for a typo, duplicate Python matches, missing match, ordinal, correction and PDF. Remove cleared context without deleting the PDF. Stale IDs and replaced files were rejected. CLI transcript matched byte for byte with server absent and an isolated Ollama server running without models. This does not cover loaded inference or physical shortcut cycles. Evidence in .archive/context59. Keep 047 blocked and later steps unaccepted.

## 29 December · local build through task 150 · baseline 3b629f5

Ten parallel AGY CLI assignments requested Gemini Helium High. Workers produced isolated source drafts. Codex reviewed, adapted and integrated the Rust code. Git clarification belongs in local system routing, so the unrelated project-generation rewrite was excluded. The memory report retained the lighter existing grouping approach. The CLI and Iced releases built locked and offline. Root cargo test --all-targets passed 138 tests and desktop cargo test --release passed 51. Evidence and synthetic fixture logs are in .archive/to150.

- 047–048 remain open for physical trials. A synthetic CLI search and preview returned identical transcripts with the server stopped and Qwen3 0.6B resident. The temporary local server was stopped afterward.
- 049–068. Existing reference and stale identity checks passed. The test viewer launched in Hyprland. Its child PID and mapped Zenity window title matched. Manual content verification and a PDF handoff remain unconfirmed. ASK's internal PDF preview remains available.
- 069–120. Xvfb exercised Create, move to the new directory with fresh approval, undo, Trash, restore and batch move with undo. SHA-256 fixture checks passed after each reversal. Cancellation, expiration, repeated approvals, stale sources, parent replacement, destination conflicts, subset rollback and exclusion have automated coverage. New file actions are desktop-only. Metadata checks narrow but cannot remove a concurrent source substitution race between the last check and rename. Check both paths on uncertain results. No personal documents used.
- 121–140. Measured 6,268,400 KiB available from /proc/meminfo and 5.98 GiB from ASK. Named model processes used 3.9% of whole-machine capacity just after loading, 16.9% during the synthetic request and zero measured ticks afterward. One short sample is not a performance benchmark. CPU, RAM and pressure windows and model overlap are reported locally.
- 141–150. Verified installed Git, a launcher-only fixture, rg/ripgrep, a Firefox typo suggestion, missing or unsupported Git tests, and a repository clarification without reading the repository. Git status inspection beyond this prompt remains future work.

The dashboard preserves acceptance order. Thirty physical Super+A cycles from the browser, editor and terminal, physical model-state repeats and manual viewer confirmation cannot be certified from automated test runs.
