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
    let root = dir.ancestors().last().map(Path::to_path_buf).unwrap_or_default();
    if dir.is_absolute() && root.exists() {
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

    #[test]
    fn settings_round_trip_keeps_the_devices() {
        let s = settings(true, "dev-d", "F:\\Photos");
        let text = toml::to_string(&s).unwrap();
        let back = Settings::parse_lenient(&text).unwrap();
        assert_eq!(back.commander_ferry_devices, s.commander_ferry_devices);
    }
}
