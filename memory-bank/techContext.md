# techContext.md

**The Stack**
* **Runtime:** Rust (Cargo) environment utilizing `tokio` for async execution.
* **AI Engine:** Gemini 3.1 Pro via `reqwest` REST integrations (utilizing Advanced Tool Use / Custom Tools).
* **TUI Framework:** `ratatui` for layout and `crossterm` for terminal event loop input capture.
* **Schema Enforcement:** `serde` and `serde_json` for protocol validation and deserialization.
* **Bundling/Transpilation:** `esbuild-py` for node-less, in-memory transmutation of TSX/TS to browser-ready JS.