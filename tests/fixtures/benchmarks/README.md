# Alpha inventory

28 research exemplars and 186 AGY drafts cover 214 identifiers across 28 categories. Generated expectations still need review. Run `cargo test --offline --test benchmark_inventory -- --nocapture`.

The preview test passes each input as a single argument after -- to the fixed ASK binary in private preview mode with empty PATH and disposable HOME. It checks exit status, output and an empty working directory. It omits context and performs no answer scoring. 199 model envelopes, 15 other previews, zero rejections. These counts describe routing without context. They are not accuracy measurements.

The separate JSON test exercises pretty printing, minification and malformed input. Context-aware replay, timing, model quality and human ratings remain open.
