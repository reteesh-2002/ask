# ask · Rust CLI preview

Build with `cargo build --release --locked`. From the repository root:

```sh
./target/release/ask --help
printf '%s\n' 'error: permission denied' | ./target/release/ask --fix --no-context --preview
./target/release/ask setup
./target/release/ask doctor
./target/release/ask models
```

Preview prints the request including your input. Use synthetic data. For answers, start a trusted local Ollama with cloud disabled and use an exact installed model name:

```sh
./target/release/ask --model NAME --explain "What is a pipe?"
```

Requires curl for HTTP. Only the fixed loopback endpoint is contacted. Model metadata filtering cannot enforce server-side network policy. No secret redaction. Input above 4000 bytes is rejected. Responses are buffered and carry a general warning. No automatic execution. No model installation or persistent configuration yet.

After a release build, run `node tests/preview.mjs` with port 11434 free. The test binds a temporary local mock and exits if the port is occupied. It does not measure real inference.
