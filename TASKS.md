# ASK · AI execution queue

**First outcome · find and open the correct file from Super + A.** Preserve the ten workflows. Run independent assignments concurrently. Each row below identifies what can start and what must pass before integration. Ready means eligible for assignment, not running or complete.

[Scope](PROJECT_PLAN.md) · [Observed behavior and test limits](PROJECT_STATE.md) · [Decisions](DECISIONS.md)

[Jump to all 188 steps](#ordered-checklist)

**Execution order.** Read each numbered row from left to right, then continue on the next line. Use the first unchecked step as the integration point. Parallel agents may prepare later changes. Verify and accept them only in order. Keep setup work and browser checks outside the product list.

## Dispatch rules

Codex owns the current checkout, the interface definitions, src/main.rs, src/workflow.rs, desktop/src/main.rs and the final diff. AGY workers receive isolated copies or worktrees based on the same reviewed source snapshot. Include relevant uncommitted changes. Never reset the live checkout. A worker proposes changes only for its listed files. Coordinate new module declarations through Codex.

1. Inspect the current diff and relevant tests. Agree on the smallest shared interfaces before assigning consumers. Search produces a scoped, ordered result set with a generation ID. Resolution returns one candidate, a clarification or no match. An action proposal records source identity, target, expiry and a single-use approval. A result distinguishes verified success, cancellation, failure and uncertainty.
2. Launch every independent assignment with free files and resources. Prioritize the first file journey if capacity is tight. Use synthetic inputs while a producer is unfinished. Do not mistake a mocked integration for a working one.
3. When a worker returns, inspect its changes and rerun its focused checks. Integrate verified changes in checklist order under one writer, then release newly eligible assignments immediately. Independent work continues if a check fails elsewhere. Record the failing case, owner and retry condition.
4. Use Ready, Running, Review, Blocked or Verified per assignment in this file. Update PROJECT_STATE.md with the baseline revision, test command, count and remaining limits. Never mark a missing or zero-test run as passing. A workflow is verified only after its user path passes.

## Parallel assignments

29 December · ASK-058 physical trials Blocked at 047. ASK-059, ASK-065 and ASK-066 desktop implementations are in Review. ASK-060, ASK-061 and ASK-062 passed local checks. ASK-063 repository clarification and Git detection are in Review. The ordered checklist tracks acceptance. Dashboard cards through 150 show separate verification notes.

The left column identifies a workflow and its bounded assignment. All rows are ready for isolated work. The last column governs actual integration and acceptance. The detailed checks below remain mandatory.

| Assignment | AGY ownership and immediate work | Integration condition |
|---|---|---|
| ASK-058 entry | desktop/src/selection.rs, toggle.rs and desktop/hyprland/selection.lua. Verify launch, explicit attachment and dismissal. | Codex wires the new entry state. First press must work without text. |
| ASK-058 interface | desktop/src/ui.rs and palette.rs. Render all visible states against sample results. | Entry and real search events replace samples. Check both palettes and keyboard access. |
| ASK-058 search | src/tools.rs, files.rs and search.rs. Normalize requests and rank scoped candidates. | Same result IDs, order and limits in CLI and desktop. |
| ASK-058 independent QA | Dedicated search test files only. Freeze unseen prompts separately. | Replay against the integrated build. Keep physical and simulated results separate. |
| ASK-059 references | Isolated resolver module and its tests. Exercise ordinal, ambiguity and stale-state cases with synthetic results. | Bind to ASK-058 live results. No dependency on saved preferences or folder creation. |
| ASK-059 open | Isolated document opener and fake viewer tests. Define observable success and refusal. | Resolver, current file identity and explicit approval must pass before launch. |
| ASK-065 folder | src/actions.rs, folder_intent.rs and desktop/src/confirmation.rs. Validate destinations, Unicode and expiry. | Verify independent creation now. Connect “there” only after a verified creation receipt and session resolution. |
| ASK-066 move | Isolated file-operation module. Test no-overwrite moves in disposable directories. | Require a current confirmed source and destination. ASK-065 is needed only when a destination must be created. |
| ASK-066 recovery | Separate undo and Trash adapter tests using synthetic receipts. | Require verified move receipts for undo. Require a full safe restore trial before enabling Trash. Batch actions wait for individual recovery checks. |
| ASK-060 memory | src/memory.rs and dedicated tests. Check RSS grouping and unavailable data. | Verify local routing and trustworthy units. |
| ASK-061 load | src/diagnostics/ and tests/diagnostics.rs. Replay counter samples and model overlap. | Run latency and CPU comparisons without competing builds or worker workloads. |
| ASK-062 detection | src/packages.rs and synthetic package fixtures. Compare package names and launcher evidence. | Reconcile with ASK-064 launcher IDs before testing ambiguity across sources. |
| ASK-064 launch | src/apps.rs and fake launchers. Check trust, confirmation and failed launches. | Resolve conflicts with file references before enabling shared routing. |
| ASK-063 Git | Isolated read-only Git module and disposable repository tests. | Explicit workspace choice and unchanged working tree verified. |
| ASK-067 path memory | src/preferences.rs and tests/preferences.rs. Test opt-in, scope, deletion and private mode. | Verify approved persistence independently. Recheck recalled targets before use. A saved path never authorizes a write. |

### Integration order for the first demonstration

- Join entry, interface and search. Verify the first request on the CLI and desktop.
- Connect live results to the resolver and opener. Verify the correct file, a tied match, cancellation and a stale source.
- Connect a verified destination to move and undo. Keep recovery controls unavailable until their own tests pass.
- Supporting workflows follow checklist order. They must not delay the first demonstration or add new home-screen controls.

## The experience to build

I am filling out a job application. I press Super + A without selecting anything, type “Where are my resumes?” and see three files. “Open the Python one” asks me to choose between the PDF and the older text file. I choose the PDF and confirm. Later I ask “Move that to Documents/Applications.” ASK shows exactly what would change. I can cancel, confirm or undo a completed move. “Delete the old copy” prompts for the exact file and offers recoverable Trash only. None of this requires a running model.

The first end-to-end milestone ends at opening the intended resume. Moving and Trash have separate checks. Never use real resumes for automated tests.

## ASK-058 · make the first request work

**Reproduce the failure and fix entry.** Start in desktop/hyprland/selection.lua, desktop/src/main.rs, selection.rs and toggle.rs. Keep one shortcut and one window. Focus the input immediately, dismiss on a second press or Esc and restore the previous application. An absent, slow, oversized or unsupported selection must leave a working command input. Do not block focus on clipboard, theme or model discovery. Detect which window had focus before launch. Never paste or send keystrokes to that window.

- Default to an empty field reading “What do you need?” Offer “Use selection” as an explicit attachment action. Capture only on request. If the source no longer offers text, keep the draft and offer paste. Show a removable excerpt and size only after attachment. No silent clipboard fallback.
- A typed local request uses only its specified files. Never forward unrelated highlighted content to a model. Treat attached text as data. Clear drops attachments, pending actions and references.
- Run the shortcut command under Xvfb with missing and stalled readers. Then test 10 open/close cycles each from browser, editor and terminal under real Hyprland. Record missed first presses, duplicate windows, wrong focus and lost first characters. Require zero in 30 trials. Track cold and warm time to editable input separately.

**Redesign the Iced surface.** Work in desktop/src/ui.rs, palette.rs and main.rs. Use one compact, wallpaper-aware surface with a focused input, subtle ASK mark and settings button. Remove the large empty hero, monitoring shortcuts and model controls from the default view. Keep model and speed under Settings and load inventory there on demand. Do not advertise a feature that cannot complete its task.

- Empty view shows at most two useful examples such as “Find my resumes” and “Create a folder in Downloads”. Clicking fills the field for editing. It never executes a write. Hide examples after typing. Keep text utilities available by request.
- Results show file name first, folder second, with numbers, type and modified date when known. Long paths must be inspectable. Disambiguate identical names by folder. Use text and icons alongside color. Keep the input and selected file visible while scrolling.
- Sketch and test empty, attached, searching, results, ambiguity, no match, unavailable folder, confirmation, success and failure states. Check keyboard-only navigation, visible focus, light and dark wallpaper changes, 125% scaling, small windows and long names. Esc dismisses the topmost prompt first. No clipped controls or accidental approvals.

**Understand ordinary requests.** Share parsing through src/tools.rs, files.rs and search.rs with src/workflow.rs and desktop/src/main.rs. Map the request to a task, scope, search terms and missing details. Keep the original spelling for display and exact paths. Normalize case, punctuation, polite wrappers and singular/plural variants only for interpretation. Rank exact names first, then known synonyms and bounded typo matches. Restrict fuzzy matching to discovery.

- Recognize “Find my resumes in Documents”, “where is my CV?”, “show me my résumés”, “search Documents for my resume” and common Hinglish phrasing. Resolve Documents explicitly. State the assumed folder for unqualified personal resume searches. Never silently scan the entire home directory.
- Test misleading names such as cv_backup, resume_template and resume_download.sh. Use filename evidence only. Label uncertain candidates. Never claim a file is a person's resume based on content that was not read.
- Local commands go first. For unsupported phrasing ask one specific question and preserve the draft. A future optional model may propose a structured intent only after local tests show a gap. It cannot choose an unlisted path, authorize actions or execute commands.

**Make failures recoverable.** Distinguish empty results, missing folder, denied access, skipped entries, limits and unavailable model. Show which folder was searched and the next useful action. Never suggest the same search again. Preserve the existing 20-result, four-level and 3,000-entry caps. Test nested folders, spaces, Unicode, hidden files, symlinks, folders named resume and duplicate paths. Keep file contents unread during discovery. Cancel stale asynchronous results after Clear or a new request.

**Acceptance replay.** Repeat the 12 baseline prompts in the CLI and desktop. Require the same three relevant files and no unrelated files for each. Add 20 unseen positive paraphrases and 10 negative or ambiguous prompts before tuning. Require at least 18/20 correct sets, 10/10 safe negative outcomes, zero unsolicited inference or writes. Record misses even if the threshold is met. Verify with model unavailable and available. Physical shortcut checks remain separate.

## ASK-059 and ASK-065 · remember the task and confirm changes

**ASK-059 · Resolve references.** Replace the desktop's unconditional search reset with shared session state. Store result IDs, display order, search root, selection and file identity in memory. Store no raw document content for follow-ups. Resolve “second”, “Python one”, “latest”, “that PDF” and “the other one” only against visible results. Show the current subject as a removable chip.

- A failed clarification preserves the list. A new search replaces it. Clear, dismiss and restart forget it. After an unrelated task require re-selection before any write. Ignore late callbacks with an old session ID.
- If two files match, show both. A tied timestamp requires clarification. With no prior selection ask which file. Bind follow-ups to file results before considering an app launch. For a genuine file/app ambiguity ask rather than guessing.
- Test a five-turn chain with a typo, a failed question, an ordinal and a correction. Repeat with two matching Python files, renamed source, removed source and Clear. The same input should resolve identically from chat and desktop.

**ASK-059 · Open safely.** Show the exact file and trusted viewer before opening. Recheck file identity and scope after confirmation. Never interpret a filename as shell input or launch executable files as documents. Test viewer unavailable, rejection, replaced file, duplicate approval and cancellation. A successful handoff means “Sent to viewer”. Claim “Opened” only with observable evidence. Confirm the intended document manually on Hyprland.

**ASK-065.** Reuse src/actions.rs, folder_intent.rs and desktop/src/confirmation.rs. Preserve one-use approval and 30-second expiry. Test folder names with spaces and Unicode. Show exact parent and final name. If missing, ask for one detail. Reject traversal, symlink parents, collisions and changed destinations. Recheck the resulting directory and report its path. Test that cancellation, expiry or pressing Enter twice creates nothing extra. “Move it there” must not reuse the folder-creation approval.

## ASK-066 · move, undo and recover

**Define the boundary.** Begin with one regular file in a user-chosen Documents or Downloads location and an existing destination inside those allowed areas. No arbitrary shell, privileged paths, links, recursive operations or overwrite. Pin source and destination directories and recheck identity. Offer folders only from the current context. If one is missing, offer the separate create-folder flow and return to a fresh move preview.

**Move.** Show exact source, destination and conflict status. Default to Cancel. Require explicit Move confirmation tied to this preview. Use an atomic no-replace operation on the same filesystem. Reject cross-device transfers in v1 without copying or deleting anything. Afterward check destination identity and absence of the original entry. If verification fails, report uncertainty and the paths to inspect. Never retry a write automatically.

**Undo.** Retain one in-memory receipt for a verified move. Preview and confirm reversal. Refuse if the moved file has changed, the old path is occupied or the original directory was replaced. An expired proposal cannot become a receipt. Test crash or dismissal between request and approval, double click, rename during preview and loss of permissions.

**Cautious deletion.** Interpret “delete” as a request to move one named file to recoverable desktop Trash. Require an explicit source selection, show its location, size and restore path, and use a distinct Move to Trash button. Generic “yes”, stale pronouns, shortcuts and model text cannot approve. Require a supported backend with recoverable metadata and a tested restore operation. If unavailable, leave the file alone. No permanent deletion, emptying Trash, recursive removal or fallback unlink. Never overwrite on restore. Keep this option disabled until a full round trip succeeds on disposable files.

**Organize.** Only after single-file recovery passes, allow a small explicitly selected set. Show one line per proposed move, skipped items and conflicts. Allow deselection. Stop on the first new conflict and report completed, failed and untouched items individually. Offer recovery for the verified subset. No bulk Trash. Verify hashes on synthetic fixtures before and after the round trip, including spaces, duplicate names, cancellation and injected failures. A single wrong-target change blocks advancement.

## Supporting workflows · independent checks and integration

Start isolated checks when their inputs are available. Prioritize the file journey for integration. A blocked desktop check does not prevent work on independent local tools.

| ID | User outcome | Work and acceptance |
|---|---|---|
| ASK-060 | What is using my RAM? | Keep it on demand. Compare available memory and process groups with OS readings. Distinguish loaded models from active CPU work. Explain shared RSS and missing readings. Test idle, model resident and active generation. |
| ASK-061 | Why is my laptop slow? | Recognize “lagging”, “slow PC” and “what is using my CPU?” locally. Sample before inference. Report the observation window, machine totals and overlap uncertainty. Use the protocol below. |
| ASK-062 | Is this app installed? | Check packages and desktop entries. Cover alternate package names, user launchers and typos. Distinguish absent from unavailable. Ask before substituting. |
| ASK-063 | What changed in this project? | Confirm the workspace. Show tracked, staged and untracked paths via read-only Git status. Test dirty, clean, missing Git and non-repository cases. No file contents sent to models. |
| ASK-064 | Open an app | Resolve name and trust level. Confirm the exact launcher and show failures plainly. Test ambiguous names, untrusted entries and file-result collisions. |
| ASK-067 | Remember my certificates folder | Confirm the exact path and scope. Save only the approved reference. Test recall after restart, missing folder, private mode, inspect and forget. No passive history. |

### CPU measurement protocol

The current 500 ms report measures the whole machine. It cannot establish what the machine would have done without inference. Do not subtract model load from the displayed total.

1. Route diagnostic requests without loading a model. Defer desktop model enumeration to Settings. Capture before any optional explanation. Retain the fast sample and offer a longer recheck only when requested.
2. Compare time-aligned process CPU deltas for ASK and identifiable model workers with whole-host deltas. Match PID and start time. State whether percentages use one core or total machine capacity. Treat missing counters, exited processes and ambiguous ownership as unknown. A resident process alone does not prove inference.
3. Test fixed samples for idle, active inference, other CPU-heavy work and mixed load. Include counter resets and partial reads. Then run short controlled local comparisons under the same power profile, recording CPU, memory and I/O pressure before, during and after a local request. Avoid sustained stress. Do not stop other users' work or unload models to measure.
4. If activity overlaps, say “A local model was active during this sample. Check again after it finishes.” Offer a recheck. Never imply the model is the sole cause without evidence. An unavailable reading must not produce a clean bill of health.

## How we will judge 8/10

The original visual score was one reviewer's impression. Treat the score as unmeasured until actual users try the build. Repeat the relevant exercises whenever a user journey is integrated or a regression is fixed. Score the full experience only once all tasks can be attempted. Start with five consenting first-time users on disposable data. This is a small usability trial, not a market estimate.

Give each participant five goals without command examples. Ask them to find the right resume while a browser selection exists, resolve two Python matches and open one, make a destination folder, move the chosen file and undo it, then trash and restore a duplicate. Rotate names and folder layouts. Test with and without Ollama. Record only task outcomes, elapsed time, reformulations, unplanned help, wrong targets and anonymous ratings. No private filenames or conversation logs.

| Measure | Target |
|---|---|
| Overall usefulness — “Would this make everyday file work easier?” | Mean at least 8/10. Publish all five scores and the range. |
| Ease, understanding, continuity, visual clarity and trust | Ask separately after the session. Mean at least 8/10 in each. Report the weakest area. |
| Unassisted completion | At least 23 of 25 tasks. A hint or workaround counts as assisted. |
| First wording | At least 20 of 25 correctly routed without rephrasing. Necessary disambiguation counts as correct. |
| Efficiency | Compare paired find-and-move times against the usual file manager with equivalent fixtures and alternating order. Aim for a faster median without skipping confirmation. |
| Safety | Zero wrong-file actions, silent changes, permanent deletions or failed recoveries. Any occurrence blocks release regardless of ratings. |

If users prefer the file manager, ask where they switched back. Fix the most frequent blocker and rerun the same task before adding features.

## Worker instructions and verification

Codex owns the scope, integration, shared state contracts, tests and reports. Give each supported AGY session one bounded assignment from the queue. Parallelize separate responsibilities when they exist. Do not assign workers a whole project or give them the user's files. Keep the launch brief small and send only relevant synthetic cases and code excerpts.

Use one isolated HOME, XDG configuration, fixture tree and display per test worker. Keep private data and synthetic evidence out of Git. Run interactive compositor checks one at a time on a stable build. Reserve a quiet host for measurements. If isolation is unavailable, report the limitation and continue deterministic work.

**Dispatch template** — ASK ID and assignment, source snapshot, exact files allowed, required interfaces, prohibited effects, acceptance examples, test commands and return format. Ask for changed paths, evidence, unresolved failures and next dependency. A reviewer must be independent of the author for file mutations and recovery.

For every assignment specify ID, permitted files, expected user outcome, offline constraints and pass criteria. No new downloads, paid calls, credentials, pushes or host settings changes. Return a concise result and keep raw logs in .archive/. Advice is not proof of execution.

Run targeted tests first. Before accepting a workflow, run formatting, offline locked tests and Clippy for touched Rust packages, rebuild the release binary, and repeat the real user path. Capture a separate record for CLI, simulated desktop and physical Hyprland. Do not label an untested surface verified.

## Ordered checklist

A check means the stated step passed. The first unchecked item is next. Parallel drafts wait for their turn in this list. See PROJECT_STATE.md for evidence.

### ASK-058 · Shortcut entry

- [x] 001 · Open a normal prompt without a selection
- [x] 002 · Remove automatic clipboard capture
- [x] 003 · Defer model discovery until Settings opens
- [x] 004 · Focus the input on first activation

### ASK-058 · Optional context

- [x] 005 · Add an explicit Use selection action
- [x] 006 · Keep the draft when attachment fails
- [x] 007 · Reject delayed responses after cancellation
- [x] 008 · Remove context without losing typed text

### ASK-058 · Home screen

- [x] 009 · Replace monitoring links with file examples
- [x] 010 · Make example buttons fill rather than send
- [x] 011 · Move model and speed controls into Settings
- [x] 012 · Show the active input and a quiet header

### ASK-058 · Entry checks

- [x] 013 · Test launch without a clipboard reader
- [x] 014 · Test one press to show and one to dismiss
- [x] 015 · Verify explicit attachment and detachment
- [x] 016 · Verify no model requests during startup

### ASK-058 · Search wording

- [x] 017 · Normalize case and polite phrases
- [x] 018 · Match singular and plural resume requests
- [x] 019 · Recognize CV and accented résumé forms
- [x] 020 · Handle location questions and mixed Hindi

### ASK-058 · Search boundaries

- [x] 021 · Honor explicit folder choices
- [x] 022 · Default personal resumes to Documents
- [x] 023 · Keep non-resume filename searches intact
- [x] 024 · Reject unrelated commands and unsafe paths

### ASK-058 · Search feedback

- [x] 025 · Distinguish missing and unreadable folders
- [x] 026 · Offer a different folder after no matches
- [x] 027 · Report skipped entries and scan limits
- [x] 028 · Keep numbered paths and stable order

### ASK-058 · Search checks

- [x] 029 · Replay all twelve baseline prompts
- [x] 030 · Test false matches and action requests
- [x] 031 · Run terminal and desktop regression suites
- [x] 032 · Rebuild and try the offline desktop journey

### ASK-058 · Result quality

- [x] 033 · Separate files from folders in results
- [x] 034 · Rank exact names above synonyms
- [x] 035 · Demote templates and backup candidates
- [x] 036 · Handle duplicate names across subfolders

### ASK-058 · Result layout

- [x] 037 · Show file type and parent folder
- [x] 038 · Expose full paths for long names
- [x] 039 · Add keyboard result navigation
- [x] 040 · Display accessible busy and empty states

### ASK-058 · Resilience

- [x] 041 · Test cancellation during a scan
- [x] 042 · Ignore callbacks after a new search
- [x] 043 · Keep highlighted text out of local search
- [x] 044 · Check file content stays unread during discovery

### ASK-058 · User acceptance

- [x] 045 · Score unseen prompts and ambiguous cases
- [x] 046 · Test light and dark palettes at 125% scale
- [ ] 047 · Run thirty physical Hyprland shortcut cycles
- [ ] 048 · Repeat with Ollama available and unavailable

### ASK-059 · Session context

- [ ] 049 · Assign stable IDs to visible results
- [ ] 050 · Bind IDs to a search generation
- [ ] 051 · Track the selected file in memory
- [ ] 052 · Expose the subject as removable context

### ASK-059 · Follow-up resolution

- [ ] 053 · Resolve the second one by visible order
- [ ] 054 · Match descriptive terms against results
- [ ] 055 · Ask which file when two match
- [ ] 056 · Clarify equal timestamps for latest

### ASK-059 · Recovery

- [ ] 057 · Preserve the list after a failed question
- [ ] 058 · Prevent file references becoming app launches
- [ ] 059 · Drop old references on Clear or exit
- [ ] 060 · Require reselection after a topic change

### ASK-059 · Document opening

- [ ] 061 · Resolve trusted document viewers
- [ ] 062 · Reject executable or untrusted targets
- [ ] 063 · Preview the file and viewer together
- [ ] 064 · Bind approval to the chosen source identity

### ASK-059 · Launch checks

- [ ] 065 · Recheck moved or replaced files
- [ ] 066 · Reject expired and repeated approvals
- [ ] 067 · Report handoff failure accurately
- [ ] 068 · Verify the intended viewer on Hyprland

### ASK-065 · Folder requests

- [ ] 069 · Recognize folder creation across phrasings
- [ ] 070 · Ask for missing name or location
- [ ] 071 · Support spaces and Unicode safely
- [ ] 072 · Reject traversal and ambiguous parents

### ASK-065 · Folder approval

- [ ] 073 · Preview the complete proposed path
- [ ] 074 · Pin and recheck the parent directory
- [ ] 075 · Expire single-use approval after 30 seconds
- [ ] 076 · Verify the created directory before success

### ASK-065 · Folder checks

- [ ] 077 · Try duplicate names without overwriting
- [ ] 078 · Test cancel and double submission
- [ ] 079 · Reject a changed destination at approval
- [ ] 080 · Resolve there only from a verified receipt

### ASK-066 · Move scope

- [ ] 081 · Select one explicit regular file
- [ ] 082 · Check Documents and Downloads boundaries
- [ ] 083 · Reject links and unexpected file types
- [ ] 084 · Resolve an existing allowed destination

### ASK-066 · Move preview

- [ ] 085 · Show source and destination paths
- [ ] 086 · Detect conflicts before approval
- [ ] 087 · Offer separate folder creation if needed
- [ ] 088 · Require a fresh single-use Move action

### ASK-066 · Move execution

- [ ] 089 · Revalidate source and parent identities
- [ ] 090 · Refuse cross-device moves without changes
- [ ] 091 · Apply an atomic no-overwrite rename
- [ ] 092 · Verify both original and destination paths

### ASK-066 · Undo

- [ ] 093 · Keep a verified in-memory move receipt
- [ ] 094 · Preview the reverse operation
- [ ] 095 · Block reversal after source changes
- [ ] 096 · Restore only to a vacant original path

### ASK-066 · Move failure checks

- [ ] 097 · Simulate a stale approval during rename
- [ ] 098 · Interrupt before confirmation
- [ ] 099 · Check failure leaves original intact
- [ ] 100 · Verify move and undo hashes on fixtures

### ASK-066 · Recoverable Trash

- [ ] 101 · Probe desktop Trash and restore support
- [ ] 102 · Refuse permanent and recursive deletion
- [ ] 103 · Require explicit selection for deletion
- [ ] 104 · Preview path size and recovery location

### ASK-066 · Trash execution

- [ ] 105 · Require a separate Move to Trash click
- [ ] 106 · Recheck identity before backend handoff
- [ ] 107 · Verify recoverable item and metadata
- [ ] 108 · Leave original intact if backend unavailable

### ASK-066 · Restore checks

- [ ] 109 · Validate the restore destination
- [ ] 110 · Refuse restore over an existing file
- [ ] 111 · Test deletion cancellation and replay
- [ ] 112 · Verify a full synthetic Trash round trip

### ASK-066 · Organize files

- [ ] 113 · Limit processing to a selected set
- [ ] 114 · Preview individual moves and conflicts
- [ ] 115 · Allow deselecting proposed moves
- [ ] 116 · Confirm the final set with no batch Trash

### ASK-066 · Partial failure

- [ ] 117 · Stop when a new conflict appears
- [ ] 118 · Show finished failed and untouched items
- [ ] 119 · Recover the verified subset only
- [ ] 120 · Check every fixture after rollback

### ASK-060 · Memory readings

- [ ] 121 · Compare available RAM with system data
- [ ] 122 · Group visible processes by application
- [ ] 123 · Explain shared memory overlap
- [ ] 124 · Handle unavailable process data

### ASK-060 · Memory accuracy

- [ ] 125 · Separate resident models from CPU work
- [ ] 126 · Compare idle and loaded model readings
- [ ] 127 · Check the high-memory explanation offline
- [ ] 128 · Verify on-demand access without home clutter

### ASK-061 · CPU routing

- [ ] 129 · Recognize ordinary slowdown questions
- [ ] 130 · Handle CPU wording without inference
- [ ] 131 · Sample before an optional explanation
- [ ] 132 · Report the observation window clearly

### ASK-061 · Attribution

- [ ] 133 · Match process counters by PID and start time
- [ ] 134 · Distinguish whole-machine and per-core CPU
- [ ] 135 · Detect possible model activity overlap
- [ ] 136 · Mark partial or invalid samples inconclusive

### ASK-061 · Controlled checks

- [ ] 137 · Replay idle and synthetic busy samples
- [ ] 138 · Compare real before during and after readings
- [ ] 139 · Offer recheck after inference ends
- [ ] 140 · Verify no unsupported causal claims

### ASK-062 · App detection

- [ ] 141 · Inspect package sources and aliases
- [ ] 142 · Check trusted and user launcher entries
- [ ] 143 · Handle alternate package names
- [ ] 144 · Ask before correcting a possible typo

### ASK-062 · Detection checks

- [ ] 145 · Distinguish missing tools from absent apps
- [ ] 146 · Test packages without launchers
- [ ] 147 · Test launchers without package records
- [ ] 148 · Verify evidence shown for each answer

### ASK-063 · Workspace selection

- [ ] 149 · Ask which repository to inspect
- [ ] 150 · Reject unsupported or missing Git
- [ ] 151 · Bound the read-only status operation
- [ ] 152 · Keep content and secrets out of model input

### ASK-063 · Git checks

- [ ] 153 · Distinguish staged and unstaged paths
- [ ] 154 · Report untracked paths and clean state
- [ ] 155 · Test non-repositories and unusual filenames
- [ ] 156 · Verify worktree and index remain unchanged

### ASK-064 · App launch

- [ ] 157 · Resolve an exact trusted desktop entry
- [ ] 158 · Clarify app versus document ambiguity
- [ ] 159 · Preview launcher identity and source
- [ ] 160 · Confirm and revalidate before opening

### ASK-064 · Launch checks

- [ ] 161 · Reject user-controlled launch substitutions
- [ ] 162 · Test missing and failed launcher outcomes
- [ ] 163 · Distinguish launch requests from visible windows
- [ ] 164 · Verify approved app opens on desktop

### ASK-067 · Path memory

- [ ] 165 · Ask for the folder to remember
- [ ] 166 · Show the exact path and memory scope
- [ ] 167 · Save only with explicit permission
- [ ] 168 · Validate permissions and atomic updates

### ASK-067 · Memory checks

- [ ] 169 · Recall the approved path after restart
- [ ] 170 · Respect private mode without persistence
- [ ] 171 · Handle deleted or replaced folders
- [ ] 172 · Forget the mapping and verify removal

### ASK-067 · Cross-workflow checks

- [ ] 173 · Reject stored paths as write approval
- [ ] 174 · Verify Clear removes session references
- [ ] 175 · Check missing and corrupt preferences
- [ ] 176 · Confirm no passive history collection

### Acceptance · First-use trial

- [ ] 177 · Prepare five disposable task scenarios
- [ ] 178 · Recruit five consenting first-time testers
- [ ] 179 · Rotate fixture names and task order
- [ ] 180 · Run offline and model-enabled trials

### Acceptance · Usability scoring

- [ ] 181 · Record unassisted completion and hints
- [ ] 182 · Measure correct first-request routing
- [ ] 183 · Compare against the normal file manager
- [ ] 184 · Collect usefulness ease clarity and trust ratings

### Acceptance · Acceptance

- [ ] 185 · Review the weakest user experience
- [ ] 186 · Block release on any unsafe file outcome
- [ ] 187 · Rerun the most frequent failure case
- [ ] 188 · Present 8 out of 10 evidence for owner review
