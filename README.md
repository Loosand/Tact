# Tact

Native, lightweight mechanical keyboard typing sound utility written in Rust (`CPUI` + `kira` + procedural DSP).

- **Pure-CPU Native UI**: Built with [CPUI](https://cpui.io) — zero WebView, zero Electron, zero GPU context, ~3.5 MB Release binary and ~14–21 MB physical memory footprint (`footprint` on macOS).
- **Live 65% Vector Mini Keyboard**: Real-time keystroke depression & accent glow visualizer at the top of the menu bar popover, with click-to-audition individual keys.
- **Zero-Asset Procedural DSP & Live Switch Tuner**: Eight copyright-clean synthesized switch/keyboard profiles (`WOB Rainy 75 PRO`, `MCHOSE K99`, `Creamy Keyboard`, `Wallhack K-001`, `Aula F75 Max`, `Thock`, `Clicky`, `Typewriter`) with `key-down` / `key-up` separation, stabilizer cavity resonance for large keys (`Space` / `Enter` / `Backspace`), micro pitch/volume jitter, QWERTY spatial panning, and per-profile real-time `Click` / `Thock` / `Release` sliders.
- **Mechvibes V1 / V2 Compatible**: Locally import Mechvibes folders or `.zip` archives via file picker or drag-and-drop (`config.json` V1/V2 single & multi).
- **Power-Aware Audio**: Suspends the `cpal` audio stream smoothly after 30 seconds of idle typing and wakes in milliseconds on the next keystroke.
- **macOS Native Polish**: `NSStatusItem` menu bar app (`Tact.app` bundle with `LSUIElement = true`) and optional Launch at Login (`SMAppService`).
- **Privacy & Security by Construction**:
  - Zero network requests.
  - Read-only `CGEventTap` (`kCGEventTapOptionListenOnly`) inspecting only physical hardware keycodes and repeat/modifier flags — never reading translated characters or text.
  - Automatic silence in macOS Secure Input (password fields) and automatic pressed-key state reset across app/space switches, sleep/wake, and screen lock.
  - `#![deny(unsafe_code)]` across all business crates (`tact-core`, `tact-audio`, `tact-ui`, `tact`); OS FFI is strictly isolated in `tact-platform` with `// SAFETY:` invariants.

## Workspace Layout

- `crates/tact-core` — Unified `PhysicalKey`, core traits (`SoundSource`, `KeyListener`, `TrayHost`), `EventDispatcher`, and local TOML `ConfigStore`.
- `crates/tact-audio` — `kira` audio worker with 30s idle suspension, procedural DSP synthesizer, and Mechvibes V1/V2 parser + `miniz_oxide` `.zip` importer.
- `crates/tact-platform` — Isolated OS FFI boundary (macOS `CGEventTap`, Accessibility/Input Monitoring checks, Secure Input, `NSStatusItem` tray host, `SMAppService` Login Item).
- `crates/tact-ui` — Pure-CPU `cpui` menu bar popover, 65% mini keyboard visualizer, and Switch Tuner interface.
- `crates/tact` — Binary entry point (`tact`).

## Quick Start (macOS)

```bash
# Build Tact.app (with LSUIElement=true and ad-hoc signature) and launch it
./scripts/bundle-macos.sh
open target/release/Tact.app

# Or run directly from Cargo
cargo run --release

# Audition built-in DSP profiles from the terminal
cargo run -- --preview thock
cargo run -- --preview clicky
cargo run -- --preview typewriter

# Import a local Mechvibes folder or .zip pack and audition it
cargo run -- --import /path/to/pack-or-zip
cargo run -- --preview pack:<pack-id>

# Run headless global CGEventTap listener in terminal
cargo run -- --headless

# Run formatting, clippy, and unit tests
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
