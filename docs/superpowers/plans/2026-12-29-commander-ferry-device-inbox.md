# Commander Ferry: per-device inbox and HEIC to JPG — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** In Commander mode each trusted Ferry device has its own received-files folder and an optional HEIC→JPG conversion whose originals are kept in a `HEIC` folder or sent to the Recycle Bin.

**Architecture:** The settings hold a map keyed by device id. `rf-nearby` asks its listener for a device's inbox through a new default trait method; the app answers from a snapshot kept in sync with the settings (only while Commander mode is on). After a transfer finishes, a background job converts the HEIC files that arrived.

**Tech Stack:** Rust, GPUI app (`rf-app`), `rf-nearby`, `rf-win::look::decode` (WIC), `rf-convert` (JPEG encode, EXIF), `kamadak-exif` (already in rf-win).

**Spec:** `docs/superpowers/specs/2026-12-29-commander-ferry-device-inbox-design.md`

## Global Constraints

- Commander mode only: every new behavior checks `crate::commander::enabled()`; off = upstream's Ferry exactly.
- New fork code goes in new fork files (`crates/rf-app/src/commander_ferry.rs`, `crates/rf-win/src/commander_heic.rs`); upstream files get short `// fork` hooks only.
- Defaults: no device folder (shared inbox), conversion off, originals kept.
- JPEG quality 95; EXIF kept with the place (`Metadata::Keep`), orientation reset to 1 with the pixels turned upright (what `prepare_exif` + `decode_whole` already do).
- Kept originals go to a folder named exactly `HEIC` beside the JPG; deleted originals go to the Recycle Bin (`rf_win::fileops::delete(paths, false)`), never deleted for good.
- An original is touched only after its JPG was written.
- Nothing blocks the UI thread: decode, encode, moves run on `cx.background_executor()`.
- UI text Turkish in `t!`, English pair in `i18n_en.rs`. No `cargo fmt`. No new dependency.
- The macOS bridge (`crates/rf-mac/src/ferry.rs` `impl NearbyListener for Bridge`) must compile unchanged: the trait change is a default method.

## Review Focus

- A device folder on a drive that is gone (USB unplugged): the transfer must still land somewhere: fall back to the shared inbox, log a line.
- HEIC files inside a sent folder (iPhone sends an album as a folder): converted too, the `HEIC` folder made inside that subfolder.
- `IMG_1.heic` and `IMG_1.jpg` both arrive: the JPG made from the HEIC is `IMG_1 (2).jpg`, the sent JPG untouched.
- No HEIF codec on the PC: no JPG, the `.heic` stays where it landed (not moved, not deleted), one log line.
- Forget a device, then pair it again: its old folder setting is gone (Forget dropped it).

---

### Task 1: Settings field and the device snapshot

**Files:**
- Modify: `crates/rf-settings/src/lib.rs` (field + default + struct), `crates/rf-app/src/settings_spec.rs` (`PLACEMENT`, `LABELS`), `crates/rf-app/src/settings_reset.rs` if the reset test asks for it
- Create: `crates/rf-app/src/commander_ferry.rs` (add `mod commander_ferry;` in `lib.rs` with a `// fork` comment)

**Interfaces:**
- Produces in rf-settings:
  ```rust
  #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
  #[serde(default)]
  pub struct CommanderFerryDevice { pub inbox: String, pub heic_to_jpg: bool, pub delete_heic: bool }
  // in Settings, `#[serde(default)]`, after `commander_mode`:
  pub commander_ferry_devices: std::collections::BTreeMap<String, CommanderFerryDevice>,
  ```
- Produces in `commander_ferry.rs`:
  - `pub(crate) fn sync(s: &Settings)` — stores the map in a `static DEVICES: Mutex<BTreeMap<..>>` when `s.commander_mode`, else clears it. Called from `Settings::apply_side_effects` right after `crate::commander::sync(...)` (`// fork` hook).
  - `pub(crate) fn device(id: &str) -> Option<CommanderFerryDevice>` — from the snapshot (None with the mode off).
  - `pub(crate) fn inbox_for(id: &str) -> Option<PathBuf>` — the device's non-empty `inbox`, only when that folder's drive root exists (`Path::ancestors().last()` exists), else None.

- [ ] **Step 1: Tests in `commander_ferry.rs`**: `a_device_without_a_folder_uses_the_shared_inbox` (empty inbox → `inbox_for` None), `the_mode_off_forgets_the_devices` (sync with `commander_mode=false` → `device` None), `a_folder_on_a_missing_drive_falls_back` (inbox `"Q:\\x"` where `Q:\` does not exist → None; skip when it exists), and `settings_round_trip_keeps_the_devices` (TOML with one device parses back equal).
- [ ] **Step 2:** `cargo test -p rf-app --lib commander_ferry` → fails (not defined).
- [ ] **Step 3:** Implement field, default (empty map), spec placement `p("commander_ferry_devices", Some(<Ferry's page, same as "ferry_inbox">), Child)` and a `LABELS` entry `("commander_ferry_devices", "Cihaza göre Gelen dosyalar", Shown::Name)` (English "Received files per device"), `sync`, `device`, `inbox_for`.
- [ ] **Step 4:** `cargo test -p rf-app --lib commander_ferry settings_spec settings_reset` → pass.
- [ ] **Step 5:** Commit "Commander mode keeps a received-files folder per Ferry device".

### Task 2: The device's folder is where its files land

**Files:**
- Modify: `crates/rf-nearby/src/lib.rs` (trait), `crates/rf-nearby/src/transfer.rs:368`, `crates/rf-app/src/ferry.rs` (`Listener`, `Ev::Receiving`, `answer`)

**Interfaces:**
- Consumes: `commander_ferry::inbox_for`.
- Produces: `NearbyListener::inbox_for(&self, peer_id: &str) -> Option<String> { None }` (default method, doc: "the folder for this device's files taken without asking; None: `Config::inbox`"). `transfer.rs` auto-accept branch uses `inner.listener.inbox_for(&hello.id).unwrap_or_else(|| inner.cfg.inbox.clone())`.
- Produces in `commander_ferry.rs`: `pub(crate) fn inbox_or(id: &str, shared: PathBuf) -> PathBuf`.

- [ ] **Step 1: Test in rf-nearby** `a_listener_without_inbox_for_gives_none` (a test listener struct implementing only the required methods; `inbox_for("x")` is None) — proves the default exists. Test in `commander_ferry.rs` `inbox_or_prefers_the_devices_folder`.
- [ ] **Step 2:** `cargo test -p rf-nearby inbox_for` and `-p rf-app --lib inbox_or` → fail.
- [ ] **Step 3:** Implement. In `ferry.rs`: `Listener::inbox_for` returns `commander_ferry::inbox_for(peer).map(to_string_lossy)` (`// fork`); `Ev::Receiving` and `answer` compute `dest` as `commander_ferry::inbox_or(&offer.from_id, inbox_of(s))` (`// fork`) so the toast and tracker name the right folder.
- [ ] **Step 4:** `cargo test -p rf-nearby` and `cargo check -p rf-app --bin rustyfiles` pass; `grep -n "impl NearbyListener" crates/rf-mac/src/ferry.rs` unchanged.
- [ ] **Step 5:** Commit "Ferry files from a device go to its own folder in Commander mode".

### Task 3: HEIC to JPG with the originals kept or binned

**Files:**
- Create: `crates/rf-win/src/commander_heic.rs` (add `pub mod commander_heic;` in `rf-win/src/lib.rs` next to `icon_font`, `// fork`)
- Modify: `crates/rf-app/src/commander_ferry.rs`, `crates/rf-app/src/ferry.rs` (`Ev::Finished` hook)

**Interfaces:**
- Produces in rf-win:
  - `pub fn heic_files(paths: &[PathBuf]) -> Vec<PathBuf>` — every `.heic`/`.heif` (any case) among `paths` and inside folders among them, recursively, no links followed.
  - `pub fn to_jpg(source: &Path) -> anyhow::Result<PathBuf>` — `look::decode::decode_whole`, BGRA→RGBA, EXIF via `exif::Reader::new().read_from_container(&mut BufReader)` → `.buf()` → `rf_convert::prepare_exif(.., Metadata::Keep)`, `rf_convert::encode_picture_with(.., PictureFormat::Jpeg, &PictureOptions { quality: 95, metadata: Metadata::Keep, ..Default::default() }, exif)`, `rf_convert::write_new(dir, &rf_convert::target_name(source, "jpg"), &bytes)`.
  - `pub fn put_aside(source: &Path) -> anyhow::Result<PathBuf>` — moves into `<dir>/HEIC/` (created), a taken name gets " (2)" the way `write_new` names.
- Produces in rf-app: `pub(crate) fn after_arrival(from_id: &str, paths: Vec<String>, cx: &mut App)` — with the device's `heic_to_jpg` on, spawns the background job: for each HEIC, `to_jpg`; on Ok, `put_aside` (keep) or collect for `rf_win::fileops::delete(&binned, false)` (delete); on Err, `log::warn!` and leave the file. Called from `Ev::Finished` when `result.ok` (`// fork`); needs the sender's id, so `Ferry.incoming` keeps `from_id` beside the name (store `(name, id)` in a fork-side `HashMap<u64, String>` in `commander_ferry` filled at `Receiving`/`answer`, removed at `Finished`).

- [ ] **Step 1: Tests in rf-win `commander_heic.rs`**: `heic_files_finds_them_in_folders_any_case` (temp tree with `a.HEIC`, `sub/b.heif`, `c.jpg` → two paths), `put_aside_makes_the_heic_folder_and_never_overwrites` (two moves of same name → `HEIC/x.heic`, `HEIC/x (2).heic`), `to_jpg_keeps_a_taken_name_and_turns_upright` (always runs: `to_jpg` on a copy of the `look/rot6.jpg` sample in a temp folder that already holds `rot6.jpg` → result `rot6 (2).jpg`, width/height swapped against the stored pixels, EXIF orientation 1), and `a_real_heic_becomes_a_jpg` (`#[ignore = "needs the HEIF codec and a sample"]`, reads `RF_HEIC_SAMPLE`).
- [ ] **Step 2:** `cargo test -p rf-win commander_heic` → fail.
- [ ] **Step 3:** Implement rf-win functions, then `after_arrival` and the hooks.
- [ ] **Step 4:** `cargo test -p rf-win commander_heic` and `cargo test -p rf-app --lib commander_ferry` pass.
- [ ] **Step 5:** Commit "Commander mode turns a device's HEIC photos into JPG".

### Task 4: The rows on the trusted devices' cards

**Files:**
- Modify: `crates/rf-app/src/commander_ferry.rs` (`pub(crate) fn device_rows(peer_id: &str, p: &Palette, cx: &App) -> Vec<AnyElement>`), `crates/rf-app/src/ferry.rs` (trusted loop: after each `card(...)`, `if crate::commander::enabled() { v.extend(commander_ferry::device_rows(&peer.id, p, cx)) }`; Forget button also calls `commander_ferry::forget(&id, cx)`), `crates/rf-app/src/i18n_en.rs`

**Interfaces:**
- Consumes: Task 1 settings; the same `card`, `button`, `switch` helpers and folder picker as the shared "Gelen dosyalar" row (`ferry.rs` ~930–950).
- Produces: `pub(crate) fn forget(id: &str, cx: &mut App)` (removes the map entry via `settings::update`).
- Rows (Turkish / English):
  - "Bu cihazdan gelen dosyalar" / "Files from this device": path or the shared folder's path with "(ortak) / (shared)"; buttons Varsayılan (only when set) and Değiştir….
  - "HEIC fotoğrafları JPG'ye çevir" / "Convert HEIC photos to JPG", description "Kalite 95, tarih ve konum korunur" / "Quality 95; date and place are kept"; switch.
  - With the switch on: "HEIC asılları" / "The HEIC originals", a two-choice select: "HEIC klasöründe tut" / "Keep in a HEIC folder", "Geri Dönüşüm Kutusu'na gönder" / "Send to the Recycle Bin".

- [ ] **Step 1: Test** `forget_drops_the_device` (settings update path through a pure helper `fn without(map, id) -> map`) and `every_new_text_has_its_english` is covered by the existing i18n test.
- [ ] **Step 2:** run → fail.
- [ ] **Step 3:** Implement the rows and hooks.
- [ ] **Step 4:** `cargo test -p rf-app --lib commander_ferry i18n` pass; `cargo check` pass; hidden screenshot of Settings → Add-ons with Commander on (`tools/hidden-shot.ps1`, a settings.toml with two `commander_ferry_devices` entries — the trusted list itself needs paired devices, so check the rows render on the owner's real machine after install instead, and say so).
- [ ] **Step 5:** Commit "Ferry's trusted devices have their own folder and HEIC switch"; update CLAUDE.md (owner decision bullet) and HANDOFF.md.
