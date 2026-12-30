@AGENTS.md

# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

rustyfiles: a Windows file manager (plus dock, shell host, Open/Save dialog, media preview) written in Rust on GPUI. Upstream is `gelenmedya/rustyfiles` (git remote `upstream`; `origin` is the owner's fork `thanhdng2000/RustyFiles`, so AGENTS.md's `git fetch https://github.com/gelenmedya/rustyfiles main` is `git fetch upstream main` here); this checkout is the fork branch `custom/commander-keyboard` (Commander-style two-pane keyboard workflow). **Read `docs/custom-release.vi.md` before merging upstream or touching keyboard/focus code**: it lists the custom behaviors that must survive (cursor independent of marks, `[..]` parent row, F3–F8 bar, Tab/Ctrl+Tab focus cycling, conflict dialog keys; the Win11 dock style is parked on branch `feature/dock-win11`) and the files that hold them (`actions.rs`, `workspace.rs`, `folder_view.rs`, `sidebar_tree.rs`, `transfer_view.rs`, `conflict_dialog.rs`, `command_palette.rs`). On conflicts, keep the Commander customizations. All of them sit behind the `commander_mode` setting (Settings → Files → Details view, off by default; off = upstream behavior): the logic lives in `commander.rs`, `commander_workspace.rs`, `commander_icons.rs`, `folder_view/commander.rs` and `commander_transfer.rs` (and `rf-win/src/icon_font.rs`), and upstream files only hold short `fork`-commented hooks that check `crate::commander::enabled()`. Keep new custom code in those files. Since upstream moved the settings into `crates/rf-settings` (merge of 2026-12-22), the `commander_mode` field and the settings readers Commander mode changes (icons, list text size, `text_rem`) live there, and ask through the fork file `rf-settings/src/commander_hooks.rs`, which `commander::sync` feeds. Upstream now has look-alike features of its own, all off by default: a ".." row (`parent_row`), Total Commander keys (`tc_keys`), Tab's round (`tab_focus_cycle`); with Commander mode on, Commander's code runs first. Fork names that met upstream's carry a `commander_` prefix (`commander_parent_row`, `commander_sidebar_key`...).

**After every change, update this file and `HANDOFF.md` without being asked** (the owner's standing rule, 2026-12-17). `HANDOFF.md` is in Vietnamese, newest entry first: what changed, how it was checked, what was not tried, which build is installed. This file only takes what stays true: rules, commands, behavior. Both belong to the fork branch; keep them out of pull requests to upstream.

The iPhone app (once `ios/` and `crates/rf-ios` on the branches `feature/ios-ferry` / `feature/ios-receive`) left this repository on 2026-12-30: it is **DFiles**, `F:\GMPIT INS\Tools\DFiles`, private repo `thanhdng2000/DFiles`, with an Android version beside it; the old branches' history is in `F:\GMPIT INS\Tools\DFiles-history-from-RustyFiles.bundle`. Do phone-app work there. What stays here is the desktop's side of Ferry (`crates/rf-nearby`, whose protocol DFiles carries a copy of: a change to it is a change to the phones too).

Commander mode decisions of the owner, not to be undone in a merge:
- Keep the owner's Commander changes as the priority whenever merging upstream.
- F5 / F6 to the other pane start at once, with no Yes / No box; a held key counts as one copy. The question for a name that is already there (Replace / Skip / Keep both / Choose) **stays**, and opens with **Replace** highlighted (Enter = Replace), whatever upstream's `conflict_in_dialog` answer in Settings says (2026-12-30; `commander::conflict_first`; cloud folders, which offer no Replace, keep upstream's).
- Ctrl+N opens a new tab, as Ctrl+T does, and never a window ("New window" stays in the menus).
- The small path bar above each pane is hidden.
- Icons, font and text size are Windows Explorer's.
- Nothing runs in the background: no tray icon, and closing the last window ends the app, whatever "Run in the background" says (`commander::stays_in_background`, hooked in `settings.rs` `sync_tray` and `last_window.rs`).
- DirectLook has no tray icon either and always quits together with rustyfiles, even with its system-wide Space key on (`commander::look_icon`, `commander::look_leaves`). The Dock is left alone.
- Win+E opens Home in a new tab of the open window, never a new window (2026-12-18): File Explorer's "Open File Explorer to" and "Open folders from other programs in a new window" are ignored (`commander::win_e_home`, `commander::win_e_in_a_tab`; hooks in `workspace.rs` `win_e_place` / `route_ipc_shown`, `shell/keylayer.rs`, `lib.rs`). The key layer ignores injected keys, so a synthetic Win+E reaches File Explorer: test with `rustyfiles.exe --win-e` (the same handover).
- The `[..]` row shows the pane's full folder path right after "[..]", left-aligned; too long a path is cut at the START ("…\Reports\Final", `text_ellipsis_start`) so the open folder's name always shows (2026-12-18, the owner's choice after trying right-aligned and end-cut; `folder_view/commander.rs` `render_commander_parent_row`, `parent_row_path`). Commander mode only, like the row itself.
- The command bar's Sort and View menus also stand in the address row, between the search and the Status Center (2026-12-22; `commander_workspace.rs` `commander_address_buttons`). Commander mode only; the command bar keeps its own.
- F7 (key and bar button) makes a folder named for the minute, `yyyymmdd_hhmm` (" (2)" when taken), with its rename box open and left open: never confirmed for the user, Enter is theirs (2026-12-23; `commander::NewStampedFolder`, `folder_view/commander.rs` `create_stamped_folder`). Ctrl+Shift+N and the New menu keep upstream's "New folder". Archives, FTP and devices fall back to upstream's.
- Updates come from the fork's own Releases (`installer.rs` `REPO`), tagged `v<upstream version>-commander.N` and always pre-releases. Upstream's update channels (Stable / Canary = betas / Nightly) would drop them, so a `-commander` version is taken on every channel and pre-releases are always asked for (`commander::fork_release`, hooks in `installer.rs` `ChannelSource` / `manager`; 2026-12-23). Keep the `-commander.N` tag form, right after upstream's numbers with no beta part (`v1.3.6-commander.1` for a merge of 1.3.6-beta.1): installed copies take a fork release only when its pre-release part starts with `commander`.
- The fork's `themes/` holds only the owner's 17 picks, flat by id (`charcoal-theme--charcoal`, `vscode-2026-theme--vs-code-light-2026`...; 2026-12-23): upstream's own themes and `themes/zed/` are deleted on purpose. In an upstream merge, a modify/delete conflict under `themes/` stays deleted, and new upstream themes are not taken. `themes.json` is upstream's list (the store reads upstream's copy, `themes_market::MANIFEST_URL`), so the `themes_market` tests that read the repo's theme files fail here. The app itself loads themes from `%APPDATA%\rustyfiles\themes`, not from the repo.
- Each trusted Ferry device has its own received-files folder (2026-12-29; `commander_ferry.rs`, `rf-win/src/commander_drives.rs` for the plugged-in check, `settings.commander_ferry_devices` keyed by device id). The row sits under each card of Settings → Add-ons → Ferry → Trusted devices, Commander mode only. Files taken without asking reach the device folder through `rf-nearby`'s default method `NearbyListener::inbox_for` (the macOS bridge keeps its default). The HEIC → JPG conversion that came with it was removed at the owner's request the same day (also the trial of the bundled `heifer` decoder as a DLL): do not bring it back unless asked.
- A received Ferry file or folder whose name is already taken in the folder it comes into gets the time the transfer came after its name, `IMG_0001_20261229_182045.JPG`, in place of Ferry's " (2)"; " (2)" follows only if the stamped name is taken too (2026-12-29; Commander mode only). `rf-nearby` asks the listener through the fork's default method `NearbyListener::taken_suffix` (`transfer.rs` `targets_stamped`, `free_name_if`); rustyfiles answers in `commander_ferry::taken_suffix`. The phone app (DFiles, now a repository of its own) and the Mac bridge keep the default (the number).
- The default app icon (windows, taskbar, shortcuts) is File Explorer's, read at run time from `explorer.exe` (`commander::app_icon`); an icon chosen in Settings wins. Never copy Microsoft's icon into the repo or the binary.

## Build / run / test (Windows, MSVC toolchain; Rust stable, edition 2024)

```
cargo +stable check --locked -p rf-app --bin rustyfiles
cargo build --release --locked -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher   # what CI ships -> target/release/
cargo build --profile fast -p rf-app        # release w/o LTO, incremental: fast iteration on optimized builds (target/fast/)
cargo run --release -p rf-app --bin rustyfiles
cargo test -p rf-app -p rf-win -p rf-core   # main suites; CI runs `cargo test --workspace`
cargo test -p rf-core sort::                # single module / test by name filter
cargo test -p rf-archive --test <file>      # one integration test file (crates/*/tests/)
```

- CI (`.github/workflows/ci.yml`) also builds `-p rf-dialog`, and ARM64 via `--target aarch64-pc-windows-msvc` (needs clang on PATH for `ring`).
- `.cargo/config.toml` links the C runtime statically (`+crt-static`) and fetches git deps with the git CLI.
- `directlook.exe` is now `rf-launcher`'s small stub (DirectLook runs in `rustyfiles.exe --directlook`): `-p rf-app --bin directlook` no longer exists and cargo stops at it. Check cargo's own exit code, not a pipe's (`| tail` hides a failed build), and the exe's time before installing.
- `release` uses thin LTO and `panic = "abort"`; a one-line change relinks for minutes. Use `--profile fast` or dev while iterating; published builds and speed numbers come from `--release`.
- A successful build only proves it compiles; UI behavior must be checked by running the app.
- Isolated test run (does not touch the real settings or the running instance):
  ```
  $env:RUSTYFILES_CONFIG_DIR = "$env:TEMP\rf-test"; $env:RUSTYFILES_MULTI_INSTANCE = "1"
  cargo run -p rf-app --bin rustyfiles -- C:\some\folder
  ```
  Other dev env switches live in `RUSTYFILES_*` (e.g. `NO_DOCK`, `NO_BACKDROP`, `FAKE_UPDATE`, `TRACE_START`, `PREVIEW_TRACE`); grep `crates/rf-app/src` for them.
- **Tests run in the background** (the owner's standing rule, 2026-12-18: "các tác vụ test cần phải chuyển qua chế độ chạy ngầm"): the owner works on the same desktop, so no test opens windows, moves the mouse or sends keys there. Use `cargo test`, `rustyfiles.exe --win-e`-style handovers checked through windows and the log, or `tools/hidden-shot.ps1` (runs an isolated copy on a never-shown desktop and saves a PrintWindow picture: `-Exe target\release\rustyfiles.exe -Out x.png -CfgDir <dir with settings.toml> -AppData <empty dir>`; open the folders through `session_tabs` / `session_panes` in that settings file, as no keys can reach it); ask before anything visible.
- UI automation / screenshots: `tools/ui.ps1` (dot-source: `Start-RF`, `Send-Keys`, `Shot-Screen`, `Stop-RF`), `tools/run-shot.ps1`, `tools/shot.ps1`.
- Debug builds of rf-app overflow the stack when a folder opens (Commander mode on or off): use `--profile fast` or `--release` to look at the interface.
- Tests that fail here and are not the fork's (2026-12-29, after the 1.3.5 merge; the same after the 1.3.6-beta.1 merge of 2026-12-30): in rf-app the two `themes_market` tests (the deleted themes, see above), `preview::tests::the_pane_asks_for_a_programs_and_shortcuts_own_icon_at_256_px` (this machine's `.txt` thumbnail provider) and `archive_view::tests::a_chinese_zip_shows_its_names_in_any_region` / `a_letter_with_a_backslash_in_it_is_no_folder` (the machine's code page is Korean, 949); in rf-win `datefmt::tests::a_chosen_pattern_keeps_the_month_name`, and the timing tests `look::hook::tests::hook_work_under_one_ms` and `sta::tests::a_timed_out_call_that_has_not_started_yet_is_skipped` when the whole suite runs. `commander_mode` has its place in `settings_spec.rs` (`PLACEMENT` and `LABELS`, Files → layout): a new fork setting needs both, or the settings tests fail; a fork row drawn outside the settings pages also needs its file in the test's `page_sources` (as `commander_ferry.rs`).
- The build stamp on Settings → About is the commit, with a `+` when tracked files had changes: commit before a release build that will be installed.
- Installing over the owner's copy (`%LOCALAPPDATA%\rustyfiles\current`): after every successful release build, without asking (the owner's standing rule, 2026-12-17: "tự động thay exe khi build xong"). Close the app, run `target/release/Update-RustyFiles.vbs` (it makes the backup), compare SHA-256, start the app again; steps in `HANDOFF.md`. Never close the app while a copy or move runs (`%APPDATA%\rustyfiles\jobs\*.jrn`). Exception: when the workspace version is a plain release (`1.3.5`) and a `v1.3.5-commander.N` release is coming, do not install the local build: semver puts `1.3.5` above `1.3.5-commander.N`, and Check for updates would never offer the release (2026-12-29).
- No `rustfmt` on the tree: don't reformat files you didn't change.

## Architecture

Cargo workspace (`Cargo.toml`); dependency direction is `rf-core` ← `rf-win` ← `rf-app`.

- **rf-core**: platform-independent model (entries, natural sort, filters, navigation history, rename, open rules, thumbnail cache keys). Pure logic, most unit tests live here.
- **rf-win**: Windows platform layer (fast enumeration, Shell COM, context menus, icons/thumbnails, file ops, watcher, audio, networking...). Every function may block: **never call it on the UI thread**.
- **rf-app**: the GPUI app. Two binaries: `rustyfiles` (`src/main.rs` → `rf_app::main()`) and `directlook` (Quick Look-style viewer, `src/bin/directlook.rs`). Big subsystems are subfolders: `folder_view/`, `dock/`, `shell/`, `look/`, `snip/`, `organizer/`. `workspace.rs` owns panes/tabs/focus; `actions.rs` registers key bindings and actions; `settings.rs` applies the settings (`SettingsExt`); their fields, defaults and file are in `rf-settings`.
- **rf-dialog**: cdylib COM server (`rustyfiles_dialog.dll`) that replaces the system Open/Save dialog inside other apps.
- **rf-shellguard**: watchdog exe (`rustyfiles-shellguard`) for the shell-host mode.
- **rf-player** / **rustdecoder**: media preview (FilmCraft decoders, WASAPI, D3D11; own GPU video engine).
- **rf-archive**, **rf-nearby** (mDNS + QUIC file transfer, "Ferry"), **rf-jxl** (JPEG XL encoder for the thumbnail cache), **rf-convert** (the file converter's core, pure Rust, no Windows code), `tools/gpustress`.
- **rf-glass** (the "Glass" backdrop; re-exported as `rf_win::glass`), **rf-elevate** (helper for the admin-rights jobs, behind one Settings switch, off by default), **rf-launcher** (builds `rustyfiles-launcher`, the `rustyfiles.exe` stub at the install root in place of Velopack's), **rf-linux** (Linux platform layer; an empty stub on Windows).
- **macOS** (`macos/` Swift + `crates/rf-mac` UniFFI bridge) is excluded from the workspace and built only on a Mac.
- **rf-ui** (upstream's own widget library since 1.3.5, in place of gpui-component: `rf_ui::{h_flex, v_flex, tooltip, IconAssets}`; the fork's `commander_icons::Assets` wraps `rf_ui::IconAssets` and is what `lib.rs` `run_ui` loads).
- Patched deps via `[patch.crates-io]`: every gpui crate comes from `gelenmedya/rf-gpui` (upstream's GPUI fork, pinned rev; what it changes is in its FORK.md), and `vendor/velopack` (updater, trusts the Windows cert store). Windows API features are centralized in the workspace `windows` dependency; add new features there.
- Design notes per feature are in `docs/design/*.md`.

## Conventions

- UI text is authored in **Turkish** via `t!("...")`, with the English in `crates/rf-app/src/i18n_en.rs`; other languages come from `scripts/i18n_*.py`. If you can't write Turkish, write the English and flag it.
- Code comments explain *why*, in plain English. New settings are off by default and get their own switch in Settings.
- Commit titles: short plain English, under 72 chars. One change per PR.
