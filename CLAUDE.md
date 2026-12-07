@AGENTS.md

# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

rustyfiles: a Windows file manager (plus dock, shell host, Open/Save dialog, media preview) written in Rust on GPUI. Upstream is `gelenmedya/rustyfiles`; this checkout is the fork branch `custom/commander-keyboard` (Commander-style two-pane keyboard workflow). **Read `docs/custom-release.vi.md` before merging upstream or touching keyboard/focus code**: it lists the custom behaviors that must survive (cursor independent of marks, `[..]` parent row, F3–F8 bar, Tab/Ctrl+Tab focus cycling, conflict dialog keys; the Win11 dock style is parked on branch `feature/dock-win11`) and the files that hold them (`actions.rs`, `workspace.rs`, `folder_view.rs`, `sidebar_tree.rs`, `transfer_view.rs`, `conflict_dialog.rs`, `command_palette.rs`). On conflicts, keep the Commander customizations. All of them sit behind the `commander_mode` setting (Settings → Files → Details view, off by default; off = upstream behavior): the logic lives in `commander.rs`, `commander_workspace.rs`, `folder_view/commander.rs` and `commander_transfer.rs`, and upstream files only hold short `fork`-commented hooks that check `crate::commander::enabled()`. Keep new custom code in those files.

## Build / run / test (Windows, MSVC toolchain; Rust stable, edition 2024)

```
cargo +stable check --locked -p rf-app --bin rustyfiles
cargo build --release --locked -p rf-app --bin rustyfiles --bin directlook   # -> target/release/
cargo build --profile fast -p rf-app        # release w/o LTO, incremental: fast iteration on optimized builds (target/fast/)
cargo run --release -p rf-app --bin rustyfiles
cargo test -p rf-app -p rf-win -p rf-core   # main suites; CI runs `cargo test --workspace`
cargo test -p rf-core sort::                # single module / test by name filter
cargo test -p rf-archive --test <file>      # one integration test file (crates/*/tests/)
```

- CI (`.github/workflows/ci.yml`) also builds `-p rf-dialog`, and ARM64 via `--target aarch64-pc-windows-msvc` (needs clang on PATH for `ring`).
- `.cargo/config.toml` links the C runtime statically (`+crt-static`) and fetches git deps with the git CLI.
- `release` uses thin LTO and `panic = "abort"`; a one-line change relinks for minutes. Use `--profile fast` or dev while iterating; published builds and speed numbers come from `--release`.
- A successful build only proves it compiles; UI behavior must be checked by running the app.
- Isolated test run (does not touch the real settings or the running instance):
  ```
  $env:RUSTYFILES_CONFIG_DIR = "$env:TEMP\rf-test"; $env:RUSTYFILES_MULTI_INSTANCE = "1"
  cargo run -p rf-app --bin rustyfiles -- C:\some\folder
  ```
  Other dev env switches live in `RUSTYFILES_*` (e.g. `NO_DOCK`, `NO_BACKDROP`, `FAKE_UPDATE`, `TRACE_START`, `PREVIEW_TRACE`); grep `crates/rf-app/src` for them.
- UI automation / screenshots: `tools/ui.ps1` (dot-source: `Start-RF`, `Send-Keys`, `Shot-Screen`, `Stop-RF`), `tools/run-shot.ps1`, `tools/shot.ps1`.
- No `rustfmt` on the tree: don't reformat files you didn't change.

## Architecture

Cargo workspace (`Cargo.toml`); dependency direction is `rf-core` ← `rf-win` ← `rf-app`.

- **rf-core**: platform-independent model (entries, natural sort, filters, navigation history, rename, open rules, thumbnail cache keys). Pure logic, most unit tests live here.
- **rf-win**: Windows platform layer (fast enumeration, Shell COM, context menus, icons/thumbnails, file ops, watcher, audio, networking...). Every function may block: **never call it on the UI thread**.
- **rf-app**: the GPUI app. Two binaries: `rustyfiles` (`src/main.rs` → `rf_app::main()`) and `directlook` (Quick Look-style viewer, `src/bin/directlook.rs`). Big subsystems are subfolders: `folder_view/`, `dock/`, `shell/`, `look/`, `snip/`, `organizer/`. `workspace.rs` owns panes/tabs/focus; `actions.rs` registers key bindings and actions; `settings.rs` is the persisted config.
- **rf-dialog**: cdylib COM server (`rustyfiles_dialog.dll`) that replaces the system Open/Save dialog inside other apps.
- **rf-shellguard**: watchdog exe (`rustyfiles-shellguard`) for the shell-host mode.
- **rf-player** / **rustdecoder**: media preview (FilmCraft decoders, WASAPI, D3D11; own GPU video engine).
- **rf-archive**, **rf-nearby** (mDNS + QUIC file transfer, "Ferry"), **rf-jxl** (JPEG XL encoder for the thumbnail cache), `tools/gpustress`.
- **macOS** (`macos/` Swift + `crates/rf-mac` UniFFI bridge) is excluded from the workspace and built only on a Mac.
- Patched deps: `vendor/velopack` (updater, trusts Windows cert store) and the `gpui-pre-windows` fork (hybrid GPU/CPU renderer) via `[patch.crates-io]`. Windows API features are centralized in the workspace `windows` dependency; add new features there.
- Design notes per feature are in `docs/design/*.md`.

## Conventions

- UI text is authored in **Turkish** via `t!("...")`, with the English in `crates/rf-app/src/i18n_en.rs`; other languages come from `scripts/i18n_*.py`. If you can't write Turkish, write the English and flag it.
- Code comments explain *why*, in plain English. New settings are off by default and get their own switch in Settings.
- Commit titles: short plain English, under 72 chars. One change per PR.
