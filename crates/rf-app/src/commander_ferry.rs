//! Fork custom, Commander mode: a received-files folder of its own for each trusted Ferry device, and its HEIC photos turned into
//! JPG on arrival (docs/superpowers/specs/2026-12-29-commander-ferry-device-inbox-design.md). With the mode off nothing here
//! answers and Ferry is upstream's.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::settings::Settings;
use rf_settings::CommanderFerryDevice;

/// The settings' devices while Commander mode is on (empty with it off). Ferry's own threads ask it (`inbox_for`), and they have
/// no `App` to read the settings from.
static DEVICES: Mutex<BTreeMap<String, CommanderFerryDevice>> = Mutex::new(BTreeMap::new());

/// Called with every change of the settings (`Settings::apply_side_effects`).
pub(crate) fn sync(s: &Settings) {
    let mut devices = DEVICES.lock().unwrap_or_else(|e| e.into_inner());
    *devices = if s.commander_mode { s.commander_ferry_devices.clone() } else { BTreeMap::new() };
}

/// The device's own values, when Commander mode is on and it has any.
pub(crate) fn device(id: &str) -> Option<CommanderFerryDevice> {
    DEVICES.lock().unwrap_or_else(|e| e.into_inner()).get(id).cloned()
}

/// The device's own folder, when it has one on a drive that is there: a folder on an unplugged drive gives `None`, so the files
/// still land in the shared folder.
pub(crate) fn inbox_for(id: &str) -> Option<PathBuf> {
    let dir = PathBuf::from(device(id)?.inbox.trim());
    if dir.as_os_str().is_empty() {
        return None;
    }
    // (the drive list, not the disk: a sleeping network drive must not hold Ferry's threads or the window)
    if rf_win::commander_heic::reachable_now(&dir) {
        Some(dir)
    } else {
        log::warn!("ferry: {} is not reachable; the shared folder takes this device's files", dir.display());
        None
    }
}

/// Where a transfer from device `id` goes: its own folder, else `shared` (the Received files folder).
pub(crate) fn inbox_or(id: &str, shared: PathBuf) -> PathBuf {
    inbox_for(id).unwrap_or(shared)
}

/// Which device each running transfer comes from: `Ferry`'s own record keeps the name only.
static SENDERS: Mutex<BTreeMap<u64, String>> = Mutex::new(BTreeMap::new());

/// A transfer from device `id` began (asked or taken without asking).
pub(crate) fn note_sender(transfer: u64, id: &str) {
    SENDERS.lock().unwrap_or_else(|e| e.into_inner()).insert(transfer, id.to_string());
}

fn take_sender(transfer: u64) -> Option<String> {
    SENDERS.lock().unwrap_or_else(|e| e.into_inner()).remove(&transfer)
}

/// The conversions due once a transfer's arrival is marked: its paths and whether the originals go to the Recycle Bin.
static PENDING: Mutex<BTreeMap<u64, (Vec<PathBuf>, bool)>> = Mutex::new(BTreeMap::new());

/// A transfer ended: when it arrived whole from a device with "Convert HEIC to JPG" on, its conversion waits for the arrival's
/// marking (`after_marking`), so the Mark of the Web is written before an original moves and the JPGs get it too.
pub(crate) fn finished(transfer: u64, ok: bool, paths: &[String]) {
    let Some(id) = take_sender(transfer) else { return };
    let Some(dev) = device(&id).filter(|d| d.heic_to_jpg && ok) else { return };
    let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).insert(transfer, (paths, dev.delete_heic));
}

fn take_pending(transfer: u64) -> Option<(Vec<PathBuf>, bool)> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).remove(&transfer)
}

/// Whether `transfer`'s photos are about to be converted (the arrival toast then opens their folder, not a file that moves).
pub(crate) fn converts(transfer: u64) -> bool {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&transfer)
}

/// On the arrival's own marking thread, once it marked what came: the conversion of `transfer`, if one is due, and the Mark of
/// the Web (`referrer`) on the JPGs it made. Blocks.
pub(crate) fn after_marking(transfer: u64, referrer: &str) {
    let Some((paths, delete)) = take_pending(transfer) else { return };
    for jpg in convert_arrived(&paths, delete) {
        if let Err(e) = rf_win::fileinfo::mark_downloaded(&jpg, referrer) {
            log::info!("ferry: cannot mark {}: {e}", jpg.display());
        }
    }
}

/// Turns every HEIC photo among `paths` (folders too) into a JPG beside it; each original that got its JPG goes to a `HEIC`
/// folder beside it, or with `delete` to the Recycle Bin. One that cannot be read (no HEVC codec on this PC) is left as it is.
/// Gives the JPGs made. Blocks.
pub(crate) fn convert_arrived(paths: &[PathBuf], delete: bool) -> Vec<PathBuf> {
    let mut made = Vec::new();
    let mut binned = Vec::new();
    for heic in rf_win::commander_heic::heic_files(paths) {
        match rf_win::commander_heic::to_jpg(&heic) {
            Ok(jpg) => {
                made.push(jpg);
                if delete {
                    binned.push(heic);
                } else if let Err(e) = rf_win::commander_heic::put_aside(&heic) {
                    log::warn!("ferry: {} stays beside its JPG: {e:#}", heic.display());
                }
            }
            Err(e) => log::warn!("ferry: {} was not turned into a JPG (is the HEVC codec installed?): {e:#}", heic.display()),
        }
    }
    if !binned.is_empty()
        && let Err(e) = rf_win::fileops::delete(&binned, false)
    {
        log::warn!("ferry: the converted HEIC photos could not go to the Recycle Bin: {e:#}");
    }
    made
}

/// `map` without device `id`. Pure.
fn without(map: &BTreeMap<String, CommanderFerryDevice>, id: &str) -> BTreeMap<String, CommanderFerryDevice> {
    map.iter().filter(|(k, _)| k.as_str() != id).map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// Forget on a trusted device: its own folder and HEIC choices go with it.
pub(crate) fn forget(id: &str, cx: &mut gpui::App) {
    let id = id.to_string();
    if cx.global::<Settings>().commander_ferry_devices.contains_key(&id) {
        crate::settings::update(cx, move |s| s.commander_ferry_devices = without(&s.commander_ferry_devices, &id));
    }
}

/// Changes device `id`'s values (an entry made when it has none; one left with nothing set is dropped).
fn edit(id: &str, cx: &mut gpui::App, change: impl FnOnce(&mut CommanderFerryDevice) + 'static) {
    let id = id.to_string();
    crate::settings::update(cx, move |s| {
        let mut dev = s.commander_ferry_devices.remove(&id).unwrap_or_default();
        change(&mut dev);
        if dev != CommanderFerryDevice::default() {
            s.commander_ferry_devices.insert(id, dev);
        }
    });
}

/// The rows under a trusted device's card on Ferry's page, with Commander mode on: its folder, "Convert HEIC photos to JPG" and,
/// with that on, where the originals go.
pub(crate) fn device_rows(peer_id: &str, shared_inbox: &Path, p: &crate::theme::Palette, cx: &gpui::App) -> Vec<gpui::AnyElement> {
    use crate::settings_view::{button, card, switch};
    use crate::t;
    use gpui::{IntoElement, ParentElement, Styled};
    use rf_ui::{IconName as L, h_flex};
    if !crate::commander::enabled() {
        return Vec::new();
    }
    let dev = cx.global::<Settings>().commander_ferry_devices.get(peer_id).cloned().unwrap_or_default();
    let own = !dev.inbox.trim().is_empty();
    let shown = if own { dev.inbox.clone() } else { format!("{} {}", shared_inbox.display(), t!("(ortak)")) };
    let key = |what: &str| gpui::ElementId::Name(format!("cf-{what}-{peer_id}").into());
    let mut rows = Vec::new();
    let id = peer_id.to_string();
    let reset = {
        let id = id.clone();
        move |_: &mut gpui::Window, cx: &mut gpui::App| edit(&id, cx, |d| d.inbox.clear())
    };
    let pick = {
        let id = id.clone();
        move |_: &mut gpui::Window, cx: &mut gpui::App| {
            let (tx, rx) = futures::channel::oneshot::channel::<Option<PathBuf>>();
            let title = t!("Bu cihazdan gelen dosyaların klasörünü seçin");
            rf_win::sta::run(move |owner| {
                let _ = tx.send(rf_win::dialogs::pick(owner, title, rf_win::dialogs::Pick::Folder));
            });
            let id = id.clone();
            cx.spawn(async move |cx| {
                if let Ok(Some(path)) = rx.await {
                    let _ = cx.update(|cx| edit(&id, cx, move |d| d.inbox = path.to_string_lossy().into_owned()));
                }
            })
            .detach();
        }
    };
    rows.push(card(
        p,
        L::FolderDown,
        t!("Bu cihazdan gelen dosyalar"),
        Some(shown.as_str()),
        h_flex()
            .gap_2()
            .children(own.then(|| button(key("reset"), p, t!("Varsayılan"), reset)))
            .child(button(key("pick"), p, t!("Değiştir…"), pick))
            .into_any_element(),
    ));
    let on = dev.heic_to_jpg;
    let toggle = {
        let id = id.clone();
        move |_: &mut gpui::Window, cx: &mut gpui::App| edit(&id, cx, move |d| d.heic_to_jpg = !on)
    };
    rows.push(card(
        p,
        L::Image,
        t!("HEIC fotoğrafları JPG'ye çevir"),
        Some(t!("Kalite 95; çekim tarihi ve konum korunur. Windows'ta HEIF ve HEVC uzantıları yüklü olmalı.")),
        switch(key("heic"), p, on, toggle),
    ));
    if on {
        let delete = dev.delete_heic;
        let toggle = move |_: &mut gpui::Window, cx: &mut gpui::App| edit(&id, cx, move |d| d.delete_heic = !delete);
        rows.push(card(
            p,
            L::Trash,
            t!("HEIC asıllarını Geri Dönüşüm Kutusu'na gönder"),
            Some(t!("Kapalıyken asıllar JPG'nin yanındaki HEIC klasörüne taşınır.")),
            switch(key("delete"), p, delete, toggle),
        ));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    // (one test at a time touches the shared snapshot)
    static SERIAL: Mutex<()> = Mutex::new(());

    fn settings(on: bool, id: &str, inbox: &str) -> Settings {
        let mut s = Settings::default();
        s.commander_mode = on;
        s.commander_ferry_devices.insert(id.into(), CommanderFerryDevice { inbox: inbox.into(), ..Default::default() });
        s
    }

    #[test]
    fn a_device_without_a_folder_uses_the_shared_inbox() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        sync(&settings(true, "dev-a", ""));
        assert!(device("dev-a").is_some());
        assert_eq!(inbox_for("dev-a"), None);
        let here = std::env::temp_dir().to_string_lossy().into_owned();
        sync(&settings(true, "dev-a", &here));
        assert_eq!(inbox_for("dev-a"), Some(PathBuf::from(here)));
    }

    #[test]
    fn the_mode_off_forgets_the_devices() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        sync(&settings(false, "dev-b", &std::env::temp_dir().to_string_lossy()));
        assert_eq!(device("dev-b"), None);
        assert_eq!(inbox_for("dev-b"), None);
    }

    #[test]
    fn a_folder_on_a_missing_drive_falls_back() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let Some(letter) = ('D'..='Z').rev().find(|l| !Path::new(&format!("{l}:\\")).exists()) else { return };
        sync(&settings(true, "dev-c", &format!("{letter}:\\Phone")));
        assert_eq!(inbox_for("dev-c"), None);
    }

    #[test]
    fn inbox_or_prefers_the_devices_folder() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let here = std::env::temp_dir();
        sync(&settings(true, "dev-e", &here.to_string_lossy()));
        assert_eq!(inbox_or("dev-e", PathBuf::from("F:\\Shared")), here);
        assert_eq!(inbox_or("dev-unknown", PathBuf::from("F:\\Shared")), PathBuf::from("F:\\Shared"));
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rf-commander-ferry-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Kept: the JPG beside, the original in the HEIC folder; a file that cannot be read stays where it landed.
    #[test]
    fn arrived_heic_files_become_jpg_and_the_originals_go_aside() {
        let dir = temp("arrive");
        std::fs::create_dir_all(dir.join("album")).unwrap();
        let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rf-win/tests/data/look/rot6.jpg");
        std::fs::copy(&sample, dir.join("album").join("IMG_1.heic")).unwrap();
        std::fs::write(dir.join("broken.heic"), b"not a picture").unwrap();
        let made = convert_arrived(&[dir.join("album"), dir.join("broken.heic")], false);
        assert_eq!(made, vec![dir.join("album").join("IMG_1.jpg")]);
        assert!(dir.join("album").join("HEIC").join("IMG_1.heic").exists());
        assert!(!dir.join("album").join("IMG_1.heic").exists());
        assert!(dir.join("broken.heic").exists(), "an unreadable photo is left as it is");
        assert!(!dir.join("HEIC").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_transfer_remembers_its_sender_until_it_ends() {
        note_sender(77, "dev-f");
        assert_eq!(take_sender(77).as_deref(), Some("dev-f"));
        assert_eq!(take_sender(77), None);
    }

    /// The conversion waits for the arrival's marking (it runs after it, on that thread): a failed transfer leaves nothing behind.
    #[test]
    fn a_finished_transfer_hands_its_conversion_to_the_marking() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let mut s = settings(true, "dev-g", "");
        s.commander_ferry_devices.get_mut("dev-g").unwrap().heic_to_jpg = true;
        sync(&s);
        note_sender(91, "dev-g");
        finished(91, true, &["F:\\x.heic".to_string()]);
        assert_eq!(take_pending(91), Some((vec![PathBuf::from("F:\\x.heic")], false)));
        note_sender(92, "dev-g");
        finished(92, false, &["F:\\y.heic".to_string()]);
        assert_eq!(take_pending(92), None);
        assert_eq!(take_sender(92), None);
        assert!(converts(93) == false);
    }

    #[test]
    fn forget_drops_the_device() {
        let mut map = BTreeMap::new();
        map.insert("a".to_string(), CommanderFerryDevice { inbox: "F:\\A".into(), ..Default::default() });
        map.insert("b".to_string(), CommanderFerryDevice::default());
        let left = without(&map, "a");
        assert_eq!(left.keys().collect::<Vec<_>>(), vec!["b"]);
    }

    #[test]
    fn settings_round_trip_keeps_the_devices() {
        let s = settings(true, "dev-d", "F:\\Photos");
        let text = toml::to_string(&s).unwrap();
        let back = Settings::parse_lenient(&text).unwrap();
        assert_eq!(back.commander_ferry_devices, s.commander_ferry_devices);
    }
}
