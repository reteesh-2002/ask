# CPU pilot · 19 December 2026

Both engines used the Qwen3 0.6B GGUF identified in weights.txt, one CPU thread, context 2048, temperature zero and identical raw prompts per round. The initial 8-token run scored zero exact answers. The second round changed both the instruction and the cap to 24, so it cannot isolate the effect of either change. Both engines returned the correct ticket numbers and included equations for both sums despite the digits-only instruction. Each scored 2/4 exact.

Warm wall-clock medians over three requests were 335 ms for Ollama and 354 ms for llama.cpp. The first request includes loading on Ollama only. This tiny pilot cannot establish a winner, memory use, sustained performance or battery cost. Keep Ollama.

To repeat the second round, run isolated local servers one at a time. Use Ollama with OLLAMA_NO_CLOUD=1, OLLAMA_NUM_PARALLEL=1 and OLLAMA_HOST=127.0.0.1:11495 with the matching installed qwen3:0.6b. Run the bundled /usr/lib/ollama/llama-server with LD_LIBRARY_PATH=/usr/lib/ollama and arguments `--offline --no-webui --no-warmup -m "$GGUF" --host 127.0.0.1 --port 11496 -ngl 0 -np 1 -t 1 -tb 1 -c 2048`. Use `cargo run --offline --example backends -- ollama` or `cargo run --offline --example backends -- llama` from the repository. Stop each test server afterwards.
