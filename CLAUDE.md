# Ion: notes for contributors and coding agents

`docs/ARCHITECTURE.md` has the layers, how to add a feature module, and where
things stand. Read it before adding a module or moving code between layers.

## Commands

Run the `cargo` and `nixfmt` commands inside `nix develop`. Cargo builds fail outside it:
cxx-qt needs `QMAKE` pointing at the merged Qt prefix the shell sets up.

- Build and run: `cargo run -p ion-app -- [urls…]`
- Unit tests: `cargo test --workspace`
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Format: `cargo fmt --all` and `nixfmt flake.nix nix/*.nix`
- The CI check: `nix flake check -L`. CI runs it on Linux and macOS, and a local
  run covers only your own system.
- Speed and memory benchmark: `bench/bench.py` (see `docs/performance.md`)

## Conventions

- Logic goes in a Qt-free `crates/ion-*` crate with unit tests. `ion-app` only
  adapts it to QML.
- One QML-facing object per file in `crates/ion-app/src/bridge/`, plus a
  `pub mod` line in `bridge/mod.rs`. `build.rs` finds new bridge files, C++ shims
  and QML files by itself.
- QML colors come from `Theme` tokens, and so do the sizes and durations a theme
  should control, so theming can swap them without touching components. One-off
  layout values can stay inline.
- Prefer `StandardKey` for shortcuts. In key strings on macOS, Qt reads `Ctrl` as
  Cmd and `Meta` as Control.
- C++ only for small shims where a QtWebEngine API is much easier from C++.
