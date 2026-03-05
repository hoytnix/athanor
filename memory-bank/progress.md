# progress.md

**Current Status**
* **What Works:** 
    * React-TS SPA in `/www` with Vite and `pnpm`.
    * PWA configuration via `vite-plugin-pwa`.
    * Alchemical theme (Gold/Black) with enhanced complex SVG transmutation circle logo.
    * Marketing copy: 46x faster and 98% cheaper.
    * GitHub repository link (`https://github.com/hoytnix/athanor`) integrated as the primary action.
    * AGPL-V3 license information in footer.
    * Netlify deployment configuration (`netlify.toml`).
    * Core package `athanor` refactored from Python to a natively compiled Rust Cargo application to reduce overhead and latency.
    * Full-screen adaptive TUI layout completely rebuilt using `ratatui` and `crossterm` while maintaining identical theme and layout to the legacy Python implementation.
    * Real-time toll action logging and native file handling via Rust standard library logic.
* **What's Left:**
    * Expand `patchiest.py` to handle complex Python type-hint injections.
    * Implement `git_commit` tool for agentic work saving.
* **Known Issues:** Pydantic models for Unions require explicit `TypeAdapter` logic to prevent schema generation errors.