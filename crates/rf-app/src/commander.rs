//! Commander mode: the fork's two-pane keyboard workflow (Settings › Files › Details view › "Commander mode", off by default).
//!
//! On: a `[..]` row heads each folder, the keyboard cursor moves apart from the marks (Space marks, Esc clears), F3–F8 act on the
//! panes and a bar at the bottom shows them, Tab / Shift+Tab / Ctrl+Tab walk the sidebar and both panes, a copy question answers
//! to ←/→ + Enter, and a folder asked for from outside comes to the tab that already shows it. Off: every one of these is
//! upstream's behaviour, so the switch is the way to compare with the original build.
//!
//! WHY one module and a flag: this fork merges upstream often. The behaviour lives here and in the `commander_*.rs` files next to
//! the upstream file each one extends (as child modules, so they can reach that file's private parts); the upstream files keep only
//! short hooks that ask [`enabled`]. A merge then touches few upstream lines. List of hooks: `docs/custom-release.vi.md`.

use std::sync::atomic::{AtomicBool, Ordering};

use gpui::KeyBinding;

use crate::actions::*;
use crate::t;

gpui::actions!(
    rustyfiles,
    [
        /// Ctrl+Tab in a pane: the keyboard to the folder tree (or the sidebar), the pane stays the one the tree opens folders in.
        FocusFolderTree,
        /// F3: the file in the app picked with Open with › Always; Quick Look when none is set.
        ViewFile,
        /// F6: move to the other pane, or rename with a single pane.
        MoveOrRename,
        /// F7: a new folder named for the minute it is made ("20261223_1138"), its name left open until Enter.
        NewStampedFolder,
    ]
);

/// The sidebar's key context; the sidebar takes the keyboard only in Commander mode.
pub const SIDEBAR_CTX: &str = "Sidebar";
static ON: AtomicBool = AtomicBool::new(false);

/// Whether Commander mode is on. A plain flag (kept in step by `Settings::apply_side_effects`), so code without a `cx` can ask.
pub fn enabled() -> bool {
    ON.load(Ordering::Relaxed)
}

pub(crate) fn sync(on: bool) {
    ON.store(on, Ordering::Relaxed);
    // The settings' readers (rf-settings) cannot call this crate: they ask through these hooks.
    rf_settings::commander_hooks::set_enabled(on);
    rf_settings::commander_hooks::register(crate::commander_icons::text_px, crate::commander_icons::interface_scale);
}

/// The file list's key context: upstream's, plus `commander` while the mode is on (the mode's keys are bound in
/// `FolderView && commander`).
pub fn folder_context() -> &'static str {
    context_for(enabled())
}

fn context_for(on: bool) -> &'static str {
    if on { "FolderView commander" } else { FOLDER_CTX }
}

/// Whether the app stays in the notification area (tray icon, process kept) once its last window closes. The owner's rule
/// (2026-12-17): in Commander mode nothing runs in the background, closing the last window ends the app, whatever "Run in the
/// background" says. Off: upstream's setting decides.
pub fn stays_in_background(run_in_background: bool) -> bool {
    background_for(run_in_background, enabled())
}

fn background_for(run_in_background: bool, on: bool) -> bool {
    run_in_background && !on
}

/// Whether DirectLook leaves with rustyfiles. The owner's rule (2026-12-17): in Commander mode it always does, even when it serves
/// the Space key in Explorer and on the desktop (`LookSettings::stays_alone`), which then waits for the next start of rustyfiles.
pub fn look_leaves(stays_alone: bool) -> bool {
    look_leaves_for(stays_alone, enabled())
}

fn look_leaves_for(stays_alone: bool, on: bool) -> bool {
    on || !stays_alone
}

/// Whether DirectLook may put its own icon in the notification area, which it does as soon as rustyfiles has none. In Commander
/// mode there is no icon at all. DirectLook is a process of its own: the mode comes from the settings it has read, not `enabled()`.
pub fn look_icon(own_setting: bool, commander_mode: bool) -> bool {
    own_setting && !commander_mode
}

/// The app icon in use: the one chosen in Settings, else in Commander mode File Explorer's (the owner's rule, 2026-12-17), else the
/// program's own (`None`). Read from the user's own explorer.exe when it is needed: Microsoft's picture is not shipped with the app.
pub fn app_icon(chosen: Option<&str>, commander_mode: bool) -> Option<String> {
    match chosen.map(str::trim).filter(|c| !c.is_empty()) {
        Some(c) => Some(c.to_string()),
        None if commander_mode => {
            let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
            Some(std::path::Path::new(&windows).join("explorer.exe").to_string_lossy().into_owned())
        }
        None => None,
    }
}

/// Where Win+E opens. The owner's rule (2026-12-18): in Commander mode always Home, in a new tab of the window that is open (one
/// window), whatever File Explorer's "Open File Explorer to" and Settings' "Open folders from other programs in a new window" say.
/// `None`: upstream decides. The mode is passed in because a fresh process has not read its settings yet.
pub(crate) fn win_e_home(commander_mode: bool) -> Option<&'static str> {
    commander_mode.then_some(rf_core::history::HOME_SHELL_PARSING)
}

/// Whether Win+E takes a new tab of an open window although "Open folders from other programs in a new window" is on.
pub(crate) fn win_e_in_a_tab() -> bool {
    enabled()
}

/// A shortcut shown in a label: upstream's, or the one the mode binds instead.
pub fn key_label(upstream: &'static str, commander: &'static str) -> &'static str {
    if enabled() { commander } else { upstream }
}

/// The big answer the copy conflict dialog lights when it opens, the one Enter gives: in the mode always Replace (index 0 of
/// `conflict_dialog::BIG`), whatever Settings' "ask in the dialog" answer says, as it was before upstream added that setting (the
/// owner's wish, 2026-12-30). Cloud folders offer no Replace: there, and with the mode off, `None` leaves upstream's choice.
pub(crate) fn conflict_first(folder_conflict: bool) -> Option<usize> {
    conflict_first_when(enabled(), folder_conflict)
}

fn conflict_first_when(on: bool, folder_conflict: bool) -> Option<usize> {
    (on && !folder_conflict).then_some(0)
}

/// A key of the copy conflict dialog (`conflict_dialog.rs`) as its handler should read it. In the mode the answers sit in a row, so
/// ← / → move like ↑ / ↓, and a held Enter (the Enter that started the copy, still down) answers nothing: "" is a key that does nothing.
pub fn dialog_key(key: &str, held: bool) -> &str {
    if !enabled() {
        return key;
    }
    match key {
        "enter" if held => "",
        "left" => "up",
        "right" => "down",
        _ => key,
    }
}

/// The mode's keys. Bound after the defaults (see `actions::bind`): a binding of the focused list's own context ties in depth with a
/// global one, and the later binding wins the tie. With the mode off their context never matches and upstream's keys answer.
pub(crate) fn bindings() -> Vec<KeyBinding> {
    let f = Some("FolderView && commander");
    let side = Some(SIDEBAR_CTX);
    vec![
        KeyBinding::new("tab", FocusNextPane, side),
        KeyBinding::new("shift-tab", FocusPrevPane, side),
        KeyBinding::new("f3", ViewFile, f),
        KeyBinding::new("f5", CopyToOtherPane, f),
        KeyBinding::new("f6", MoveOrRename, f),
        KeyBinding::new("f7", NewStampedFolder, f),
        KeyBinding::new("f8", DeleteItems, f),
        KeyBinding::new("ctrl-f6", SwitchPane, f),
        KeyBinding::new("ctrl-f6", SwitchPane, side),
        KeyBinding::new("ctrl-tab", FocusFolderTree, f),
    ]
}

/// The mode's keys for the whole window, wherever the keyboard is. They have no context to switch them off, so they are bound only
/// while the mode is on: `settings::update` binds everything anew when its switch is turned.
pub(crate) fn window_bindings() -> Vec<KeyBinding> {
    window_bindings_for(enabled())
}

fn window_bindings_for(on: bool) -> Vec<KeyBinding> {
    // (a tab as Ctrl+T opens it; "New window" stays in the menus)
    if on { vec![KeyBinding::new("ctrl-n", crate::actions::NewTab, None)] } else { Vec::new() }
}

/// The mode's keys as Settings lists them under the switch (shown on or off, so the list says what the switch would give). Each one
/// is checked against the bindings: `bindings()` here, the defaults in `actions::bind`, and the question's own keys
/// (`commander_transfer.rs`).
pub(crate) fn key_list() -> [(&'static str, &'static str); 17] {
    [
        ("↑ / ↓", t!("İmleci taşı (işaretler kalır)")),
        ("Space", t!("İşaretle / işareti kaldır")),
        ("Esc", t!("İşaretleri temizle")),
        ("Enter [..]", t!("Üst klasöre git")),
        ("F3", t!("Görüntüle (Birlikte aç uygulaması ya da Hızlı Bakış)")),
        ("F4", t!("Metin düzenleyicide düzenle")),
        ("F5", t!("Diğer panele kopyala")),
        ("F6", t!("Diğer panele taşı (tek panelde yeniden adlandır)")),
        ("F7", t!("Yeni klasör")),
        ("F8", t!("Sil")),
        ("Alt+F4", t!("Kapat")),
        ("Tab / Shift+Tab", t!("Kenar çubuğu → sol panel → sağ panel arasında gez")),
        ("Ctrl+Tab", t!("Klasör ağacına geç")),
        ("Ctrl+F6", t!("Panelleri değiştir")),
        ("Ctrl+N", t!("Yeni sekme")),
        ("Ctrl+R", t!("Yenile")),
        ("← / → + Enter", t!("Ad çakışması sorusunu yanıtla")),
    ]
}

/// [`key_list`] drawn in two columns of "key  what it does" under the setting's words, in the description's small grey text.
pub(crate) fn render_key_list(p: &crate::theme::Palette) -> gpui::AnyElement {
    use rf_ui::{h_flex, v_flex};
    use gpui::*;
    let keys = key_list();
    let (left, right) = keys.split_at(keys.len().div_ceil(2));
    let column = |rows: &[(&'static str, &'static str)]| {
        v_flex().flex_1().min_w(px(220.)).gap_0p5().children(rows.iter().map(|(key, what)| {
            h_flex()
                .items_start()
                .gap_2()
                .child(div().w(px(104.)).flex_shrink_0().text_color(p.text).child(*key))
                .child(div().flex_1().min_w_0().child(*what))
        }))
    };
    // (indented to line up with the title, past the row's icon: 16 px padding + 18 px icon + 16 px gap)
    h_flex()
        .items_start()
        .flex_wrap()
        .gap_x_6()
        .gap_y_0p5()
        .pl(px(50.))
        .pr_4()
        .pb_3()
        .text_xs()
        .text_color(p.text_secondary)
        .child(column(left))
        .child(column(right))
        .into_any_element()
}

/// One of the fork's own releases on its GitHub page ("1.3.3-commander.2", `installer::REPO`). Upstream's update channels take a
/// pre-release only when it is a beta (Canary) or with Nightly, so the fork's releases were never offered and About said "up to date"
/// (2026-12-23): every copy of the fork takes them, whatever the channel. Pure.
pub(crate) fn fork_release(version: &str) -> bool {
    let v = version.trim().trim_start_matches('v').split('+').next().unwrap_or("");
    v.split_once('-').is_some_and(|(_, pre)| pre.starts_with("commander"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_conflict_dialog_lights_replace_in_the_mode() {
        assert_eq!(conflict_first_when(true, false), Some(0));
        // (cloud folders have no Replace, and with the mode off upstream chooses)
        assert_eq!(conflict_first_when(true, true), None);
        assert_eq!(conflict_first_when(false, false), None);
    }

    #[test]
    fn the_forks_releases_are_updates_on_every_channel() {
        assert!(fork_release("1.3.3-commander.2") && fork_release("v1.3.0-commander.1") && fork_release("1.4.0-commander.1+abc"));
        assert!(!fork_release("1.3.3") && !fork_release("1.3.3-beta.1") && !fork_release("1.4.0-nightly.20261218.abc1234"));
    }

    /// The 1.3.6-commander.2 release was downloaded and never installed: the look at a waiting update refused it (2027-01-01).
    #[test]
    fn a_downloaded_release_of_the_fork_is_installed_on_every_channel() {
        use crate::settings::UpdateChannel as C;
        for channel in [C::Stable, C::Canary, C::Nightly] {
            assert!(crate::installer::channel_takes(channel, "1.3.6-commander.2", "1.3.6-beta.1", 0), "{channel:?}");
        }
        assert!(!crate::installer::channel_takes(C::Stable, "1.3.7-beta.1", "1.3.6", 0), "upstream's betas stay out of Stable");
    }

    #[test]
    fn win_e_opens_home_in_the_mode() {
        assert_eq!(win_e_home(true), Some(rf_core::history::HOME_SHELL_PARSING));
        assert_eq!(rf_core::Location::from_shell_name(win_e_home(true).unwrap()), Some(rf_core::Location::Home));
        assert_eq!(win_e_home(false), None);
    }

    #[test]
    fn the_mode_never_stays_in_the_background() {
        assert!(!background_for(true, true));
        assert!(!background_for(false, true));
        assert!(background_for(true, false));
        assert!(!background_for(false, false));
    }

    #[test]
    fn directlook_always_leaves_with_the_app_in_the_mode() {
        assert!(look_leaves_for(true, true));
        assert!(look_leaves_for(false, true));
        assert!(!look_leaves_for(true, false));
        assert!(look_leaves_for(false, false));
    }

    #[test]
    fn directlook_shows_no_icon_in_the_mode() {
        assert!(!look_icon(true, true) && !look_icon(false, true));
        assert!(look_icon(true, false) && !look_icon(false, false));
    }

    #[test]
    fn the_app_icon_is_explorers_in_the_mode_unless_one_is_chosen() {
        assert!(app_icon(None, true).unwrap().to_lowercase().ends_with(r"\explorer.exe"));
        assert!(std::path::Path::new(&app_icon(None, true).unwrap()).is_file());
        assert_eq!(app_icon(Some(r"C:\mine.ico"), true).as_deref(), Some(r"C:\mine.ico"));
        assert_eq!(app_icon(Some(r"C:\mine.ico"), false).as_deref(), Some(r"C:\mine.ico"));
        assert_eq!(app_icon(None, false), None);
    }

    #[test]
    fn the_mode_is_off_by_default_and_survives_a_round_trip() {
        let d = crate::settings::Settings::default();
        assert!(!d.commander_mode, "a new setting is off by default");
        // saved in settings.toml: a restart comes back with the mode as it was left (on or off)
        for mode in [true, false] {
            let s = crate::settings::Settings { commander_mode: mode, ..Default::default() };
            let back: crate::settings::Settings = toml::from_str(&toml::to_string(&s).unwrap()).unwrap();
            assert_eq!(back.commander_mode, mode);
        }
        // an older file without the key loads with the mode off
        let mut old = toml::Table::try_from(&d).unwrap();
        old.remove("commander_mode");
        let back: crate::settings::Settings = toml::from_str(&toml::to_string(&old).unwrap()).unwrap();
        assert!(!back.commander_mode);
    }

    #[test]
    fn the_list_context_carries_the_mode_only_while_it_is_on() {
        // (the flag itself is left alone: other tests run in parallel and expect upstream's behaviour)
        assert_eq!(context_for(false), FOLDER_CTX);
        let on = gpui::KeyContext::parse(context_for(true)).unwrap();
        assert!(on.contains(FOLDER_CTX) && on.contains("commander"));
        assert!(!enabled(), "off unless the settings turn it on");
    }

    #[test]
    fn every_key_of_the_mode_is_bound_only_in_its_own_contexts() {
        for b in bindings() {
            let ctx = b.predicate().map(|p| p.to_string()).unwrap_or_default();
            assert!(ctx.contains("commander") || ctx.contains(SIDEBAR_CTX),"{} would act with the mode off", b.action().name());
        }
    }

    #[test]
    fn ctrl_n_opens_a_tab_only_while_the_mode_is_on() {
        assert!(window_bindings_for(false).is_empty());
        let on = window_bindings_for(true);
        assert_eq!(on.len(), 1);
        assert_eq!(on[0].action().name(), gpui::Action::name(&crate::actions::NewTab));
        assert_eq!(on[0].keystrokes()[0].key(), "n");
    }

    #[test]
    fn every_key_in_the_settings_list_has_its_english() {
        for (key, what) in key_list() {
            assert!(crate::i18n::english_of(what).is_some(), "{key}: no English for {what:?}");
        }
    }
}
