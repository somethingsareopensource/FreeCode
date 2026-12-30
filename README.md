# FreeCode

A lightweight, GPU-aware, Rust-based, open-source AI coding agent.

FreeCode is an orchestration application, not an AI model. The intended design
connects user-selected remote providers and local inference services to
permission-controlled development tools. No model, provider connection,
project access, or sandbox capability is bundled or implied by this foundation.

## Project status

**Initial development — Phase 2 embedded interface.** The current binary
provides a Rust-managed Wry/Tao desktop window with an embedded, static chat
shell and a UI-only Settings view, plus command-line help/version output,
bounded configuration parsing, basic error reporting, and severity-filtered
logging. It does not yet provide provider integration, agent execution,
filesystem tools, terminal execution, GPU discovery, or sandboxing.

## Principles

- **Provider freedom:** no proprietary or bundled model is required.
- **Rust core:** application and security logic remain in Rust.
- **Embedded UI:** HTML, CSS, and JavaScript are embedded in Rust modules and
  delivered through a Rust-controlled native webview; no Node.js runtime is
  used.
- **Resource bounds:** agent iterations and retained tool output have explicit
  configuration limits; future background work must also be bounded.
- **User control:** planned tool execution and sandbox permissions are enforced
  in Rust, independently of model output.
- **Honest capabilities:** GPU acceleration, providers, and isolation will only
  be reported when confirmed by the corresponding backend.

## Architecture assessment

The repository was initially empty. Stable Rust and Cargo are available in the
development environment. The desktop shell uses Wry for the native webview and
Tao for the window/event loop. On Linux, building requires GTK 3 and WebKitGTK
4.1 development packages. HTML, CSS, and JavaScript are embedded in
`src/ui/layout.rs`; navigation only switches local panels and does not invoke
backend operations.

Provider adapters should remain independent behind a shared Rust interface;
local model execution will be delegated to external inference services. SQLite
and an operating-system credential store are candidates for later phases, not
present capabilities. Cross-platform builds still need verification on macOS
and Windows.

## Build and run

Requires stable Rust 1.92 or newer. Linux builds also need GTK 3 and WebKitGTK
4.1 development packages (for Ubuntu, `libgtk-3-dev` and
`libwebkit2gtk-4.1-dev`).

```sh
cargo test
cargo run -- --help
cargo run
```

`cargo run` opens the desktop interface. The UI is a shell only: it does not
send AI requests, store conversations, or access project files.

## Configuration

Configuration is read from the platform's user configuration directory:

- Linux/macOS: `$XDG_CONFIG_HOME/freecode/config.conf`, or
  `$HOME/.config/freecode/config.conf`
- Windows: `%APPDATA%\freecode\config.conf`, or the roaming AppData directory
  under `%USERPROFILE%`

The file is optional. Unknown keys and invalid values are reported as errors.
Example:

```text
log_level = info
lightweight_mode = false
max_agent_iterations = 12
max_output_bytes = 262144
```

`max_agent_iterations` is limited to 1–64 and `max_output_bytes` to 1 KiB–8 MiB.
These settings establish bounded defaults; agent and output-management
functionality is not implemented yet.

## GPU and local inference

FreeCode does not include model weights or inference code and does not require
a GPU. Future GPU-aware behavior will query configured inference backends and
will distinguish detection from confirmed acceleration. CPU-only systems and
remote providers remain first-class targets.

## Security and sandbox

No command execution or sandbox is implemented in this phase. Future sandbox
work will be labeled **BETA**, display the required experimental-isolation
warning, and fail closed rather than silently executing outside an unavailable
sandbox. Until then, do not treat FreeCode as a code execution environment.

## Roadmap

1. **Foundation:** startup, configuration, logging, errors, basic application
   shell. Complete.
2. **Embedded interface:** Rust-controlled native webview and Rust-embedded UI.
   Basic static shell complete; backend-bound interface behavior is not yet
   implemented.
3. **Providers:** real OpenAI-compatible requests, authentication, and
   streaming.
4. **Local inference:** configurable external endpoints and verified backend
   status.
5. **Agent engine:** bounded orchestration, context collection, and validated
   tool calls.
6. **Development tools:** permissioned filesystem, editing, terminal, and Git.
7. **Experimental sandbox:** explicit limitations, resource controls, and
   isolation tests.
8. **Stability:** memory and startup measurements, cross-platform builds,
   security reviews, and documentation.

Only the capabilities listed in **Project status** are implemented.

## Contributing and license

Contributions should preserve the Rust-only application core, embedded frontend
source requirement, bounded resource usage, provider neutrality, and truthful
security/capability reporting. FreeCode is licensed under the MIT License; see
[`LICENSE`](LICENSE). The Wry and Tao crates are dual-licensed MIT or Apache-2.0;
transitive dependencies retain their respective licenses.
