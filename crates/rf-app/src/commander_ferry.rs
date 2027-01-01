//! Fork custom, Commander mode: a received-files folder of its own for each trusted Ferry device
//! (docs/superpowers/specs/2026-12-29-commander-ferry-device-inbox-design.md; its HEIC to JPG part was taken out at the owner's
//! request on 2026-12-29). With the mode off nothing here answers and Ferry is upstream's.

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
    if rf_win::commander_drives::reachable_now(&dir) {
        Some(dir)
    } else {
        log::warn!("ferry: {} is not reachable; the shared folder takes this device's files", dir.display());
        None
    }
}

/// Commander mode: a received file or folder whose name is taken in the folder it comes into gets the time the transfer came after
/// its name, "IMG_0001_20261229_182045.JPG", in place of Ferry's " (2)" (the owner's choice, 2026-12-29). Off, `None`: the number.
pub(crate) fn taken_suffix() -> Option<String> {
    crate::commander::enabled().then(|| stamp(chrono::Local::now().naive_local()))
}

/// "_yyyymmdd_hhmmss". Pure.
fn stamp(t: chrono::NaiveDateTime) -> String {
    t.format("_%Y%m%d_%H%M%S").to_string()
}

/// The device's "Replace a file that is the same" switch: what a file of its does in `folder` (`rf_win::commander_received`); off,
/// `None`: [`taken_suffix`].
pub(crate) fn received_name(id: &str, folder: &Path, name: &str, size: u64) -> Option<rf_nearby::ReceivedName> {
    use rf_nearby::ReceivedName as R;
    use rf_win::commander_received::{Place, place, stamp_now};
    device(id).filter(|d| d.replace_same)?;
    Some(match place(folder, name, size, std::time::SystemTime::now(), &stamp_now()) {
        Place::Free => R::Keep,
        Place::Replace => R::Replace,
        Place::Rename(name) => R::Other(name),
    })
}

/// Is `folder` the own folder of a device with that switch on? The file organizer moves its files on from there, and the names they
/// meet are in the folders it moves them to.
pub(crate) fn replaces_same_in(folder: &Path) -> bool {
    use rf_core::organize::safety::norm;
    let folder = norm(folder);
    DEVICES.lock().unwrap_or_else(|e| e.into_inner()).values().any(|d| d.replace_same && !d.inbox.trim().is_empty() && norm(Path::new(d.inbox.trim())) == folder)
}

/// Where a transfer from device `id` goes: its own folder, else `shared` (the Received files folder).
pub(crate) fn inbox_or(id: &str, shared: PathBuf) -> PathBuf {
    inbox_for(id).unwrap_or(shared)
}

/// `map` without device `id`. Pure.
fn without(map: &BTreeMap<String, CommanderFerryDevice>, id: &str) -> BTreeMap<String, CommanderFerryDevice> {
    map.iter().filter(|(k, _)| k.as_str() != id).map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// Forget on a trusted device: its own folder goes with it.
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

/// The rows under a trusted device's card on Ferry's page, with Commander mode on: its folder, and what a name already there gets.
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
    let on = dev.replace_same;
    let id = peer_id.to_string();
    rows.push(card(
        p,
        L::Copy,
        t!("Aynı dosyanın üzerine yaz"),
        Some(t!("Adı, türü ve boyutu aynı olan dosyanın yerine yenisi geçer. Aynı adlı farklı bir dosyaya geldiği zaman eklenir: anh1_20270101_1329.jpg")),
        switch(key("same"), p, on, move |_, cx| edit(&id, cx, move |d| d.replace_same = !on)),
    ));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    // (one test at a time touches the shared snapshot)
    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn a_taken_name_gets_the_date_and_the_second() {
        let t = chrono::NaiveDate::from_ymd_opt(2026, 12, 29).unwrap().and_hms_opt(18, 20, 5).unwrap();
        assert_eq!(stamp(t), "_20261229_182005");
    }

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

    #[test]
    fn forget_drops_the_device() {
        let mut map = BTreeMap::new();
        map.insert("a".to_string(), CommanderFerryDevice { inbox: "F:\\A".into(), ..Default::default() });
        map.insert("b".to_string(), CommanderFerryDevice::default());
        let left = without(&map, "a");
        assert_eq!(left.keys().collect::<Vec<_>>(), vec!["b"]);
    }

    #[test]
    fn only_a_device_with_the_switch_on_has_the_rule() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("rf-same-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let inbox = dir.to_string_lossy().into_owned();
        std::fs::write(dir.join("anh1.jpg"), b"1234").unwrap();
        let mut s = settings(true, "dev-f", &inbox);
        sync(&s);
        assert_eq!(received_name("dev-f", &dir, "anh1.jpg", 4), None, "off by default");
        assert!(!replaces_same_in(&dir));
        s.commander_ferry_devices.get_mut("dev-f").unwrap().replace_same = true;
        sync(&s);
        use rf_nearby::ReceivedName as R;
        assert_eq!(received_name("dev-f", &dir, "anh1.jpg", 4), Some(R::Replace));
        assert_eq!(received_name("dev-f", &dir, "anh2.jpg", 4), Some(R::Keep));
        let Some(R::Other(name)) = received_name("dev-f", &dir, "anh1.jpg", 5) else { panic!("another size") };
        assert!(name.starts_with("anh1_2") && name.ends_with(".jpg") && name.len() == "anh1_20270101_1329.jpg".len(), "{name}");
        assert_eq!(received_name("dev-other", &dir, "anh1.jpg", 4), None);
        assert!(replaces_same_in(Path::new(&format!("{}\\", inbox.to_uppercase()))));
        s.commander_mode = false;
        sync(&s);
        assert!(!replaces_same_in(&dir), "the mode off");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn settings_round_trip_keeps_the_devices() {
        let mut s = settings(true, "dev-d", "F:\\Photos");
        s.commander_ferry_devices.get_mut("dev-d").unwrap().replace_same = true;
        let text = toml::to_string(&s).unwrap();
        let back = Settings::parse_lenient(&text).unwrap();
        assert_eq!(back.commander_ferry_devices, s.commander_ferry_devices);
    }
}
