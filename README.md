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
