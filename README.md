# ask · Rust CLI preview

Build with `cargo build --release --locked`. From the repository root:

```sh
./target/release/ask --help
printf '%s\n' 'error: permission denied' | ./target/release/ask --fix --no-context --preview
./target/release/ask setup
./target/release/ask doctor
./target/release/ask models
```

Preview prints the request including your input. Use synthetic data. For answers, start a trusted local Ollama with cloud disabled with qwen3:0.6b installed. The CLI selects --model first, then ASK_MODEL, then the saved preference, then qwen3:0.6b. No automatic downloads or fallback.

```sh
./target/release/ask "How do I check RAM usage?"
./target/release/ask --model qwen3:1.7b --explain "What is a pipe?"
./target/release/ask settings model qwen3:0.6b
```

Requires curl for HTTP. Only the fixed loopback endpoint is contacted. Model metadata filtering cannot enforce server-side network policy. No secret redaction. Input above 4000 bytes is rejected. Answers stream with a warning. Command mode buffers output. Interactive estimates (~) use one token per four bytes. The final generated count comes from Ollama on stderr. A length cutoff returns failure. Qwen3 thinking is disabled for these requests. No automatic execution. No model installation or persistent configuration yet.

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

Code requests use up to 2048 generated tokens in balanced mode or 1024 in low mode. Use --code to bypass keyword detection. --output implies code and creates a new file only after successful generation. The model does not choose the path. Review the file before using it. Basic HTML boundary checks cannot validate behavior. --preview shows the request without writing.

Chat retains up to four recent exchanges in memory, dropping old context to fit the input budget. Use /clear to reset or /exit to leave. ASK does not write a chat log.

### Reviewed CSS editing (Linux preview)

For sheets containing only body, canvas and #score rules, `/edit @snake.html theme arcade` previews a built-in full replacement. “Improve the colors, layout and visual design”, “improve the design” and “redesign” also select this preset on matching sheets. Review all removed declarations before accepting. Other requests still use the model.

Start `./target/release/ask chat` from the project folder. Use `/edit @snake.html improve contrast and center the score`. Only this explicit command reads a file. Use one relative path without spaces, hidden components or links. Supports simple flat CSS or one plain HTML style block. Only the CSS and request go to local Ollama. CSS cannot redraw canvas graphics.

Review the whole replacement. Enter lowercase y to apply, or press Enter to discard. Piped sessions only preview. Approved edits replace the file without creating a backup. Avoid concurrent edits. The last file check and rename are separate operations. Validation is heuristic. Oversized input, comments, imports, nested rules and selector changes may be rejected. Chat replies are buffered for checks. Use /help for commands.
