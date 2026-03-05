import './App.css'

const supportRows = [
  ['Rust', '✅', '✅ (Tier 1)', 'Core long-term alignment.'],
  ['C / C++', '✅', '✅ (Tier 1)', 'WASI-SDK path.'],
  ['Go', '✅', '✅ (TinyGo)', 'Standard Go Wasm still maturing.'],
  ['JavaScript / TypeScript', '✅', '✅ (Javy/QuickJS)', 'TypeScript transpilation required.'],
  ['Python', '✅', '✅ (componentize-py)', 'Legacy implementation center.'],
  ['Ruby', '✅', '✅ (ruby.wasm)', 'WASI-VFS model.'],
  ['C# (.NET)', '✅', '✅ (NativeAOT)', 'Strong ecosystem momentum.'],
  ['Java', '✅', '✅ (TeaVM/Graal)', 'Wasm-oriented JVM constraints.'],
  ['Swift', '✅', '✅', 'Modern Wasm support path.'],
  ['Kotlin', '✅', '✅ (K/Wasm)', 'WasmGC trajectory.'],
  ['Zig', '❌ (planned)', '✅', 'Needs custom grammar integration.'],
  ['PHP', '✅', '✅', 'Precompiled runtimes available.'],
  ['Elixir / Erlang', '✅', '⚠️ Experimental', 'Execution side is experimental.'],
  ['Bash', '✅', '❌', 'Athanor will not execute Bash; long-term scripting target is KILN.'],
  ['Solidity', '✅', '❌', 'Important for contract editing workflows.'],
  ['Haskell', '✅', '✅ (GHC Wasm)', ''],
  ['Lua', '✅', '✅', ''],
  ['Scala', '✅', '✅ (Native)', ''],
  ['Mojo', '🧩 Custom', '⚠️ WIP', 'Custom parser + runtime maturity needed.'],
]

function App() {
  return (
    <div className="app-container">
      <main>
        <div className="logo-container">
          <img src="/logo.svg" className="logo" alt="Athanor logo" />
        </div>
        <h1>Athanor</h1>
        <p className="subtitle">High-Performance Agentic Orchestration</p>

        <div className="card">
          <p>The Great Work Begins.</p>
          <a href="https://github.com/hoytnix/athanor" className="github-link" target="_blank">
            Access the Repository
          </a>
          <p>
            Sovereign development via surgical AST mutation.
          </p>
        </div>

        <div className="info-section">
          <h2>Dialectic Protocols</h2>
          <p>Athanor operates on the Patchiest Protocol, delivering 46x speed improvement and 98% lower costs in agentic code generation.</p>
        </div>

        <section className="polyglot-section">
          <h2>Polyglot Support Matrix (Roadmap)</h2>
          <p className="roadmap-warning">
            Roadmap preview only — current end-to-end implementation maturity is approximately <strong>5%</strong>.
          </p>
          <div className="table-wrap">
            <table className="support-table" aria-label="Polyglot support roadmap">
              <thead>
                <tr>
                  <th>Language</th>
                  <th>Patchiest (ast-grep)</th>
                  <th>Athanor (Wasmtime)</th>
                  <th>Note</th>
                </tr>
              </thead>
              <tbody>
                {supportRows.map(([language, patchiest, athanor, note]) => (
                  <tr key={language}>
                    <td>{language}</td>
                    <td>{patchiest}</td>
                    <td>{athanor}</td>
                    <td>{note}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="legend-note">
            Legend: ✅ planned path, ⚠️ experimental, ❌ intentionally not targeted, 🧩 custom integration required.
          </p>
        </section>
      </main>

      <footer>
        <p>
          &copy; {new Date().getFullYear()} VIDA LIQUAMINE INC. Released under the AGPL-V3 License. |
          <a href="https://tehwiz.com" target="_blank"> A TehWiz Production.</a>
        </p>
      </footer>
    </div>
  )
}

export default App
