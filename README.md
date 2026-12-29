# ask · Rust CLI preview

> [!WARNING]
> **Under development.** ASK is not suitable for daily use.

ASK is a local personal assistant for working with your files, applications and system from anywhere on your desktop.

[Current product scope](PROJECT_PLAN.md) · [Roadmap](TASKS.md) · [Known limitations](PROJECT_STATE.md)

## Try ASK offline

Build the CLI and desktop with Rust and the required Linux desktop libraries installed.

```sh
cargo build --locked --release
cargo build --locked --release --manifest-path desktop/Cargo.toml
./desktop/target/release/ask-desktop
```

Try **What's consuming my RAM?**, **Why is my laptop slow?** or **Find my resumes in Documents**. After a search, try **show the second one** for its path or **open number 2** for a local TXT, Markdown or PDF preview. In the desktop app, leave the input empty and use **↑ / ↓** to inspect file types, parent folders and full paths. Press **Esc** during a scan to cancel it.

After a search, try **the Python one**, **second**, **no, the first one**, then **open it**. ASK asks for a number if several names match. **Remove** or `forget file` drops the selection and leaves the search results and files intact. **Clear** drops the session. The optional Hyprland shortcut opens a blank prompt. Choose **Use selection** to explicitly attach highlighted text. General chat requires a local model.

## Desktop file actions · experimental

Start with disposable files in Documents or Downloads. Search first. The number in each command refers to the latest result list. Check the full paths and click the specific action within 30 seconds. Escape cancels. A successful change clears old results.

| Request | What happens |
|---|---|
| `open 1 in viewer` | Review the file and a supported system viewer. TXT, Markdown and PDF support depends on installed viewers. |
| `move 1 to Downloads` | Move a single file to an existing folder. Use `undo move` for a separate reverse preview. |
| `second`, then `create a folder in Downloads named My Stuff`, then `move it there` | Use the selected file and verified new folder. Approve each operation separately. |
| `move 1,2 to Documents/Reports` | Preview up to ten numbered files. Exclude conflicts before approving. A new conflict stops remaining moves. Undo covers only the verified subset. |
| `delete 1` | Review a single recoverable move to the existing home Trash. Use `restore it` to review restoration. |

No overwrite, permanent deletion, directory moves or cross-device copies. Undo and restore depend on the latest in-memory receipts. Clear or closing ASK discards those receipts. Files already in Trash remain there. If an action reports uncertainty, inspect both paths before retrying.

## Search one selected file

Select a full path to a supported source or text file under your home folder. Press **Super + A**, choose **Use selection** and enter `find in this file: deployment`. ASK ranks matches locally and shows the filename and line number. The file must be a plain UTF-8 file up to 64 KiB with no hidden components or links. Only the selected path is read. A no-match answer means none of the search terms matched.

## Actions and Linux diagnostics

In desktop chat or `ask chat`, try these requests.

- **Create a folder named Projects in Downloads** shows the destination. Choose Create or type `y` in a terminal within 30 seconds. Cancel or press Escape in the dialog to decline. Only a new empty folder directly under `~/Downloads` is supported. Use up to 64 Unicode letters or digits, single interior spaces, underscores or hyphens. Avoid leading hyphens. Piped chat cannot approve changes.
- **Open my latest resume** previews a matching file from Documents inside ASK. Use **summarize it** for local excerpts. Tied timestamps require a narrower search. PDF extraction covers up to three pages.
- **Why is my laptop slow?** takes three live samples over about half a second. **Check again** repeats the measurement. Pressure is the share of time at least one task waited for CPU, memory or I/O. A short sample can miss intermittent slowdowns. Grouped memory can include shared pages more than once.

These requests work without Ollama. To inspect an action without writing anything, run `./target/release/ask --preview "create a folder named Projects in Downloads"`.

## Local CLI and desktop preview

Run from the checkout with the existing Rust dependencies installed.

```sh
cargo build --offline --release
./target/release/ask inventory
./target/release/ask route "debug failed script"
./target/release/ask settings menu
./target/release/ask tasks preview ram 18:00
./target/release/ask chat --model auto
```

In chat try `/plan find README.md then select 1 then summarize`. Replace `/plan` with `/run` to attempt the steps. Review the selected workspace file before approving a read. Use `/plan ask QUESTION` to request a model proposal.

Web access requires starting chat with `ASK_WEB=1` and confirming each `/web URL QUESTION` in a terminal. The public HTTPS destination receives the request for the URL including its query string. Matching runs locally. The preview returns attributed excerpts and rejects redirects. Rust handles HTTPS and extraction. Only public IPv4 destinations and uncompressed text or HTML up to 64 KiB are supported.

Use `ask tasks add ram 18:00` to save a daily report after approval. Run `ask tasks watch` in a terminal to print due reports there. Ctrl-C stops the worker. Inspect with `ask tasks list`, pause with `ask tasks pause ram` or remove with `ask tasks delete ram`. Disk and battery reports are also available.

Build the Rust desktop with `cargo build --release --locked --manifest-path desktop/Cargo.toml` after building the release CLI. Launch `./desktop/target/release/ask-desktop` from this checkout. Each question invokes the CLI independently in private mode. Use the terminal for interactive approvals and slash commands. Run desktop tests with `cargo test --manifest-path desktop/Cargo.toml`.

The desktop reads `$XDG_CONFIG_HOME/gtk-4.0/noctalia.css` (default `~/.config/gtk-4.0/noctalia.css`) every 700 ms. Wallpaper changes appear when Noctalia updates that file. On incomplete updates it retains the last valid palette. At startup it uses a neutral fallback if the file is unavailable.

### New HTML projects in chat

Try `/project 1 create an original falling-block game with keyboard controls`. ASK proposes `~/Downloads/1/index.html` and asks your local model for one HTML document. Review the source and answer `y` or `yes` at the interactive save prompt. Enter declines. ASK requires an existing Downloads directory, a new folder name and a live terminal. Names accept letters, digits, underscores and hyphens. No generated code is run. Structural checks cannot establish playability or safety. Plain coding replies remain display-only.

### Three-phase preview

Start `./target/release/ask chat --model auto` and try these lines individually.

```text
what's consuming my RAM?
/topmem raw
/analyze ram
find resume in Downloads
show the second one
try CV instead
search Documents too
/memory
```

RAM totals group your visible processes by reported name. Shared memory can overlap and unrelated programs can share names. Only /analyze ram asks the model to choose a next step using anonymous group sizes, RSS and available percentage. Rust supplies the wording and measured values.

The search follows the last query in memory. “Show” prints a result path only. Search ignores hidden files and symlinks, recognizes CV and résumé, and ranks backups last. Use /clear to drop chat context. For a separate source-line digest use `/digest @notes.csv` with an explicit workspace path. Up to six chunks of 50 physical lines each are sent to local Ollama, with smaller byte limits per chunk. The model selects up to three lines per chunk. ASK prints the original text with line numbers. Review sensitive data first. PDF input is unsupported.

Preferences are optional. Try `/remember project style technical`, `/remember global model auto`, `/memory` and `/forget project style`. Styles include concise, detailed and technical. Model changes apply to the next chat. Explicit model flags and ASK_MODEL take priority, then project and global preferences, then ordinary settings. Project means the current directory. Saved values persist as owner-only plaintext under the config directory in ask-preferences until forgotten. No chat transcript is saved by ASK. `ask chat --private` bypasses these preference files, while regular CLI settings and Ollama still apply.

Build with `cargo build --release --locked`. From the repository root:

```sh
./target/release/ask --help
printf '%s\n' 'error: permission denied' | ./target/release/ask --fix --no-context --preview
./target/release/ask setup
./target/release/ask doctor
./target/release/ask models
```

### Local tools

In chat, try these one at a time. The CLI also accepts these commands without the leading slash.

```text
/app Mindustry
/open Mindustry
/find snake.html
/find resume in Downloads
/topmem
```

- App discovery matches a desktop name or ID, Flatpak desktop exports, or an AppImage filename stem in ~/Applications or ~/.local/bin. After a package or app check, “open it” uses that name. Only a unique root-owned system desktop entry without group or world write access is eligible for launch. Check the path and enter lowercase y in a terminal to request a launch. Other matches are preview-only.
- Search checks names in the current folder, or specify Downloads, Documents or Desktop under your home folder. It skips hidden entries and symlinks. Limits are four levels, 3,000 entries and 20 results. An empty result cannot rule out a deeper match.
- “What's consuming my RAM?” shows up to five of your processes by resident memory. Shared pages can overlap. No process arguments are displayed. For prior command errors, supply the captured output to `ask --fix`. ASK cannot see your shell history.

### Personal Linux assistant

ASK can start local Ollama on demand after a refused connection. This needs a working systemd user session and `/usr/bin/ollama`. The transient `ask-ollama` unit binds to loopback with cloud disabled and stays available for later prompts. Set `ASK_AUTOSTART=0` to opt out. Existing servers keep their own configuration. Local readings, package checks and previews do not require Ollama.

```sh
./target/release/ask "is vscode installed?"
./target/release/ask package bash
./target/release/ask --preview summarize @notes.txt
./target/release/ask summarize @notes.txt
```

In chat try `/package bash` or `/summarize @notes.txt`. Pacman checks installed names and providers. In a package conversation, “is NAME” changes the subject and “is it installed?” checks again. A different topic or /clear forgets the package. Spelling suggestions use cached repository names and never install anything. Other installation methods are outside its scope. Summaries send the file text to the selected local model without conversation history. Review for secrets first. Use a relative path with no hidden components or links and a UTF-8 txt, md, csv, rst or log file up to 3,200 bytes (1,400 in low mode). File preview shows the path without reading it. Chat highlights headings and code fences on color terminals. Set `NO_COLOR=1` for plain output.

### Local readings and model choice

Run `./target/release/ask stats` or ask “How much RAM is available?” offline. Disk space covers the current directory’s filesystem. CPU is sampled over 120 ms. Battery health compares full and design capacity where available. Use `--no-context` to skip inferred readings for “Why is my laptop slow?”. Direct readings still work.

Try `ask uptime`, `ask processes` or `ask network`. Network reports cumulative bytes across non-loopback interfaces, including virtual interfaces. These counters can overlap or reset. Process count includes visible processes in all states. Used RAM is total minus available. In chat, ask “again” to sample the previous reading or “what about total?” after RAM. `/clear` forgets the topic. No readings enter model history.

For unfamiliar wording try `/measure tell me the time elapsed since this device booted`. Recognized questions work offline. Otherwise ASK sends just the question and fixed tool instructions to local Ollama for classification. Rust reads the selected metric. The model cannot provide values, paths or executable commands through this interface. Check the metric label because model selection can be wrong. Ordinary AI replies are unverified.

In chat, use `/stats`, `/model`, `/model qwen3:1.7b` or `/model auto`. The session selection expires on exit. Experimental `--model auto` requests Granite 3.1 MoE 1B for everyday chat and Qwen3 1.7B for code, edits and diagnostics. It requires idle Ollama and requests immediate release after each answer. For repeated turns with one model, choose it directly.

Preview prints the request including your input. Use synthetic data. For answers, start a trusted local Ollama with cloud disabled with qwen3:0.6b installed. The CLI selects --model first, then ASK_MODEL, then the saved preference, then qwen3:0.6b. No automatic downloads or fallback.

```sh
./target/release/ask "How do I check RAM usage?"
./target/release/ask --model qwen3:1.7b --explain "What is a pipe?"
./target/release/ask settings model qwen3:0.6b
```

Requires curl for HTTP. Only the fixed loopback endpoint is contacted. Model metadata filtering cannot enforce server-side network policy. No secret redaction. Input above 4000 bytes is rejected. Answers stream with a warning. Command mode buffers output. Interactive estimates (~) use one token per four bytes. The final generated count comes from Ollama on stderr. A length cutoff returns failure. Qwen3 thinking is disabled for these requests. No automatic execution. Model installation is separate.

After a release build, run `node tests/preview.mjs` with port 11434 free. The test binds a temporary local mock and exits if the port is occupied. It does not measure real inference.

## Temperature settings

Run `./target/release/ask settings`. Use `settings thermal monitor`, `settings thermal off` (default) or a numeric Celsius threshold such as `settings thermal 90`. Saved under the user config directory in ask/thermal. Monitoring samples Linux package or Tctl sensors during generation. A threshold blocks or disconnects this request when reached or if readings are unavailable. It cannot control hardware temperatures or ensure the server stops immediately.

## CPU and memory settings

Try `./target/release/ask --profile low --preview "Check RAM"` or persist with `./target/release/ask settings profile low`. Low requests one inference thread, 2048 context tokens, 256 output tokens and 30 seconds of keep-alive. It overrides thread choices and preserves the selected model. Balanced requests 4096/512 tokens and two minutes of keep-alive. Use `settings profile balanced` to restore it. Balanced defaults to up to two threads. Use `settings threads 1`, `settings threads auto` or a one-time `--threads 1`. These are backend requests, not system CPU or temperature caps.

Bare permission-denied errors with --fix receive a local clarification without inference. Preview still displays the candidate request.

## Code and chat

```sh
./target/release/ask "create a snake game in html" --output snake.html
./target/release/ask --code "Write a Python function that reverses a string"
./target/release/ask chat
```

Code requests use up to 2048 generated tokens in balanced mode or 1024 in low mode. On token cutoff, ASK labels incomplete code on stderr and leaves the output file untouched. Use --code to bypass keyword detection. --output implies code and creates a new file only after successful generation. The model does not choose the path. Review the file before using it. Basic HTML boundary checks cannot validate behavior. --preview shows the request without writing.

Chat retains up to four recent exchanges in memory, dropping old context to fit the input budget. Use /clear to reset or /exit to leave. ASK does not write a chat log.

### Reviewed CSS editing (Linux preview)

Use `/edit @page.html css` to ask the selected model for a new palette across up to eight existing color declarations. Alternatively enter `/edit @page.html` and reply `css` or `/cancel`. Inspect contrast before accepting. This shorthand leaves dimensions, layout and scripts unchanged.

Every accepted edit request goes to the selected local model. No preset is substituted. Validation failures leave the file unchanged.

Start `./target/release/ask chat` from the project folder. Use `/edit @snake.html change background-color to a darker shade`. Only this edit command proposes file changes. Use one relative path without spaces, hidden components or links. Supports simple flat CSS or one plain HTML style block. Only the CSS and request go to local Ollama. CSS cannot redraw canvas graphics.

Review each proposed value. Only existing supported properties can change, including colors, dimensions and spacing. Model output is constrained to exact selector, property and old value combinations. Enter lowercase y to apply, or press Enter to discard. Piped sessions only preview. Approved edits replace the file without a backup file. Type `/undo` within the same terminal chat and confirm with `y` within 30 seconds. Only the last approved CSS edit is retained in memory. Clearing or exiting chat removes it. ASK refuses to restore a file changed since the edit. Avoid concurrent edits. The last file check and rename are separate operations. Validation is heuristic. Oversized input, comments, imports, nested rules and selector changes may be rejected. Chat replies are buffered for checks. Use /help for commands.

## Local Arch alpha

From the repository root, try the Rust desktop against two explicit files.

```sh
desktop/target/release/ask-desktop --files "$PWD/README.md" "$PWD/TASKS.md"
```

Enter `find in these files: alpha` or choose **Summarize files**. Up to five supported files can be selected. The local actions return source lines. The package includes an **Inspect with ASK** file-manager entry.

For selected JSON, enter `format json` or `minify json`. This parses and serializes the value locally. Key order, duplicate keys and numeric spelling may change. In terminal chat use `/remember project language hinglish` and inspect with `/memory`.

Build from this checkout with cached crates using `cd packaging/arch && makepkg`. The local archive is unsigned. See [test coverage](tests/fixtures/benchmarks/README.md).

## Additional local commands

- Run `target/release/ask capabilities` for a local JSON report without contacting Ollama. PATH and sibling flags describe discovery only. The checkout uses separate build directories.
- Pipe editor text into `desktop/target/release/ask-desktop --stdin`. Try **Format JSON** on a JSON object or enter **unique lines**, **trim lines**, **sort lines** or **word count**. These operations work offline. Text output normalizes line endings and filters control characters.
- After a successful change, choose **Review → Use as draft**. Compare the changed block, copy the result to your editor or undo the last draft. Only ASK's session changes. Clear discards the draft and undo. The editor retains control of its own document.
- Open text files with `--files` and choose **Related terms**. Try `related in files: rollout` to include deployment and release. The small built-in vocabulary is opt-in per query. **Find passages** stays literal. No index is kept.
- Verify an extracted trusted preview 2 package with `cargo run --locked --offline --example staged_check -- /absolute/path/to/extracted-root`. Requires desktop-file-validate. This tests layout and offline workflows independently of the checkout, without installing.
