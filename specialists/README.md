# Optional local specialists

Run `cargo build --release --locked --manifest-path specialists/Cargo.toml` from ASK. The release CLI looks for the helper in this checkout. The main CLI and Iced app build independently. Grammar needs no ONNX files. Translation uses Rust SentencePiece and greedy CPU decoding with one intra-op thread. Python is not used at runtime.

Use Super + A → Grammar or Translate → English → Hindi / Hindi → English. In a terminal, pipe text to `target/release/ask --selection Grammar`, `--selection en-hi` or `--selection hi-en`. These explicit actions bypass Ollama, including in Instant mode. The existing free-form Translate to LANGUAGE prompt still uses the model. Nothing is auto-applied. The 1 MiB input ceiling and configured ASK thermal guard apply through the CLI.

## Installed artifacts

Assets live outside Git under `~/.local/share/ask/specialists`. To reproduce, copy these files from each pinned revision into the respective en-hi or hi-en directory. Keep the base filenames and omit the onnx subdirectory.

- [English to Hindi](https://huggingface.co/Xenova/opus-mt-en-hi/tree/7aad72006a1588a9c3485ed6203aed99eebbc872)
- [Hindi to English](https://huggingface.co/Xenova/opus-mt-hi-en/tree/99853100ed9d932987a6816e8cf7b1b6742a6116)
- Each uses config.json, source.spm, vocab.json, onnx/encoder_model_quantized.onnx and onnx/decoder_model_quantized.onnx. The plain decoder recomputes the prefix. No merged decoder or past-state cache.
- Extract libonnxruntime.so.1.32.0, LICENSE and ThirdPartyNotices.txt into the assets root from the [ONNX Runtime 1.32.0 Linux x86-64 cp311 wheel](https://pypi.org/project/onnxruntime/1.32.0/#files), SHA256 5a34fc4dfeb5a7b4a74c95dcba1e773d722abda720b474edf1b0c419dc6d163d. Verify installed files against [SHA256SUMS](SHA256SUMS) from the assets root. Keep this directory private to your account.

## Limitations

[Trial evidence](../research/ask046a/pilot/) includes synthetic inputs, first outputs and guarded translations. Harper checks American English, skips likely code, paths, URLs and lines longer than 8192 bytes, and returns up to 100 suggestions. OPUS handles short segments independently. Decimal and negative instruction checks are partial. They cannot detect most meaning errors. Verify all output before use.
