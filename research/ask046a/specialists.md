# ASK-046A A5 · Specialist review

17 Dec 2026 · Research only. No weights installed, inference performed or defaults changed for A5. Prices in memory and latency remain unmeasured. File sizes below use decimal MB for one quantized encoder and one merged decoder. Tokenizers, configuration, runtime libraries and working memory are additional.

## Recommended order

1. **English corrections** — prototype [Harper](https://github.com/Automattic/harper) through [harper-core](https://docs.rs/harper-core/latest/harper_core/). Rust, Apache-2.0, offline. Offer a separate grammar-check action with span-level suggestions. Keep generative Rewrite for changes in tone or style. Protect code, URLs and filenames. Never auto-apply suggestions.
2. **English to Hindi** — test [OPUS-MT en-hi](https://huggingface.co/Helsinki-NLP/opus-mt-en-hi) first because the existing live probe lost meaning and time markers. [Quantized ONNX files](https://huggingface.co/Xenova/opus-mt-en-hi/tree/main/onnx) total 51.3 + 58.6 = 109.9 MB. The original model card lists Apache-2.0. [Hindi to English](https://huggingface.co/Helsinki-NLP/opus-mt-hi-en) requires [another pair](https://huggingface.co/Xenova/opus-mt-hi-en/tree/main/onnx) of 50.9 + 58.2 = 109.1 MB. No assumption of Hinglish quality. Verify conversion provenance and redistribution conditions before packaging.
3. **Summarization** — retain Instant and Balanced. [DistilBART CNN 6-6](https://huggingface.co/sshleifer/distilbart-cnn-6-6) lists Apache-2.0. [ONNX pair](https://huggingface.co/Xenova/distilbart-cnn-6-6/tree/main/onnx) is 129 + 155 = 284 MB. Its [1,024-position configuration](https://huggingface.co/sshleifer/distilbart-cnn-6-6/blob/main/config.json) still calls for splitting long reports. Generated claims require factual review. No demonstrated advantage for ASK yet.

## Alternatives and integration limits

- [IndicTrans2 En-Indic distilled](https://huggingface.co/ai4bharat/indictrans2-en-indic-dist-200M) supports Indian languages. [Files](https://huggingface.co/ai4bharat/indictrans2-en-indic-dist-200M/tree/main) list MIT and a 1.1 GB checkpoint. Access requires agreement and its example uses custom model code. Defer pending an independently verified Rust-compatible artifact.
- [Grammar Synthesis Small](https://huggingface.co/pszemraj/grammar-synthesis-small) lists both CC-BY-NC-SA-4.0 and Apache-2.0. Its [ONNX pair](https://huggingface.co/Xenova/grammar-synthesis-small/tree/main/onnx) is 35.8 + 59.3 = 95.1 MB. Defer until license scope is clear.
- For ONNX, [ort](https://docs.rs/ort/latest/ort/) provides Rust bindings to a native runtime. It adds a non-Rust inference dependency. Keep optional and separate from the Ollama path. Verify encoder and decoder inputs, tokenizer parity, decoder start ID, cached attention tensors and termination on CPU. Pin revisions and checksums. No Python service or remote model code. If all dependencies must be Rust, hold ONNX integration.

## Proposed admission tests

- Compare the same 30 synthetic sentences on Granite, Qwen and OPUS. Include Hindi and Hinglish review separately. Check AM/PM, negation, decimal values, names, commands, dates and units. Human bilingual review for meaning. Reject any critical reversal. Do not promote on exact strings alone.
- Compare Harper and current Rewrite on 20 erroneous and 20 clean sentences including technical paths. Record missed errors, spurious edits and all protected-span changes. Require zero protected-span changes.
- For summaries, evaluate coverage of beginning, middle, end and contradictions on ten documents. Reject unsupported facts. Compare against the current source-excerpt method.
- Separate load from warm latency. Compare median and p95, peak RSS, swap delta, CPU and temperature using one and two threads first. Defer sustained inference following A4's thermal stop. Keep an offline fallback. No install or download without approval.

## Local pilot after approval

[Setup](../../specialists/README.md) · [Grammar](pilot/grammar.png) · [Language menu](pilot/languages.png)

- Harper flagged 18 of 20 seeded error lines and none of 20 clean lines, in 0.57 s for the batch. The first suggestion for “adress” was “a dress”. The app only offers suggestions.
- First 15-line English to Hindi batch took 4.10 s. Reverse took 3.85 s. Both include process startup. Real semantic errors included changing an invoice deadline and translating a train departure as getting up. English AM and PM markers are expanded for hours 1–11. Results are drafts.
- Both models dropped the fractional part of 2.5. Guarded reruns retained the source sentence in those cases and for one suspect negative instruction. Compare [English input](pilot/en-hi.txt), [first output](pilot/en-hi.out), [guarded output](pilot/en-hi.checked) and [Hindi input](pilot/hi-en.txt), [first output](pilot/hi-en.out), [guarded output](pilot/hi-en.checked).
- Optional pilot only. Paired same-input LLM comparison, independent bilingual grading and sustained profiling remain open. Keep general model defaults.
