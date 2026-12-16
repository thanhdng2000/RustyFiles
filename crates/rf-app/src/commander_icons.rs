//! Commander mode's look: every picture is the one Windows File Explorer shows (fork custom, see `commander.rs`).
//!
//! - Files, folders, drives, places: the shell's own pictures. The lists ask for them already; the sidebar, the tree, the tabs and
//!   Home do through the hooks that ask [`windows_icons`] and [`place_icon`].
//! - Buttons, menus, bars: [`Assets`] is the app's source of SVG icons. With the mode on it answers a name with the glyph of Windows'
//!   icon font (Segoe Fluent Icons, Segoe MDL2 Assets on Windows 10) as an SVG, so no drawing code changes. A name without a glyph
//!   that means the same keeps the app's own picture.
//! - Text: Explorer's font ([`font`]) and, in the lists and the sidebar, its size ([`text_px`]). Windows' "Text size" (Accessibility) counts
//!   there and, through [`interface_scale`], in the rest of the interface.
//!
//! GPUI keeps the icons it has drawn by name: after the switch is turned, buttons already drawn change at the next start.

use std::borrow::Cow;
use std::sync::{Arc, OnceLock};

use gpui_kit::{AssetSource, Context, Pixels, RenderImage, SharedString, Window, px};
use rf_core::Location;

use crate::commander::enabled;
use crate::image_cache::ImageCache;

/// Whether Windows' pictures are drawn at a place that has a switch of its own for them.
pub fn windows_icons(own_switch: bool) -> bool {
    own_switch || enabled()
}

/// The app's icons: the toolkit's set, or Windows' glyphs while Commander mode is on.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        if enabled()
            && let Some(svg) = windows_svg(path)
        {
            return Ok(Some(Cow::Owned(svg)));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        gpui_kit::assets::AllAssets.list(path)
    }
}

fn windows_svg(path: &str) -> Option<Vec<u8>> {
    let name = path.strip_prefix("icons/")?.strip_suffix(".svg")?;
    let glyph = glyph(name).or_else(|| crate::icons::windows_theme_glyph_named(name))?;
    // (the window buttons' glyphs fill their square; every other one keeps room around itself)
    let pad = if name.starts_with("window-") { 0.25 } else { 0. };
    rf_win::icon_font::glyph_svg(crate::icons::windows_theme_font_family(), glyph, pad)
}

/// The glyph of Windows' icon font that says what the app's icon `name` says. Upstream's shorter list
/// (`icons::windows_theme_glyph_named`) is asked for what is not here.
fn glyph(name: &str) -> Option<char> {
    let code = match name {
        "a-large-small" | "case-sensitive" => 0xE8E9,
        "activity" => 0xE9D9,
        "app-window" => 0xE737,
        "archive" | "file-archive" => 0xF012,
        "arrow-down" => 0xE74B,
        "arrow-down-to-line" | "download" => 0xE896,
        "arrow-down-wide-narrow" | "chevrons-up-down" => 0xE8CB,
        "arrow-left-right" => 0xE8AB,
        "arrow-up" => 0xE74A,
        "arrow-up-to-line" | "upload" => 0xE898,
        "at-sign" => 0xE910,
        "badge-check" => 0xEB95,
        "ban" | "circle-slash" => 0xE733,
        "battery" => 0xE850,
        "battery-charging" => 0xEA93,
        "battery-full" => 0xE83F,
        "battery-low" => 0xE851,
        "battery-medium" => 0xE855,
        "battery-warning" => 0xEC02,
        "bell" => 0xEA8F,
        "bell-off" => 0xE7ED,
        "bluetooth" | "bluetooth-connected" => 0xE702,
        "calendar" | "calendar-days" => 0xE787,
        "camera" => 0xE722,
        "cast" => 0xEC15,
        "chart-pie" => 0xEB05,
        "check" => 0xE73E,
        "chevron-left" => 0xE76B,
        "chevron-right" => 0xE76C,
        "chevron-up" => 0xE70E,
        "circle-alert" => 0xE783,
        "circle-check" => 0xE930,
        "circle-x" => 0xEA39,
        "clock" => 0xE823,
        "close" | "x" => 0xE711,
        "cloud" => 0xE753,
        "cloud-download" => 0xEBD3,
        "code" | "file-code" => 0xE943,
        "coffee" => 0xEC32,
        "cog" | "settings" => 0xE713,
        "columns-2" => 0xE89A,
        "cpu" => 0xEEA1,
        "crop" => 0xE7A8,
        "crosshair" => 0xF272,
        "disc-3" => 0xE958,
        "eject" => 0xF847,
        "ellipsis-vertical" => 0xE712,
        "eraser" => 0xE75C,
        "ethernet-port" => 0xE839,
        "external-link" | "square-arrow-out-up-right" => 0xE8A7,
        "file" => 0xE7C3,
        "file-image" | "image" | "images" => 0xE8B9,
        "file-music" | "music" => 0xE8D6,
        "file-pen" | "pencil" | "pencil-line" => 0xE70F,
        "file-text" => 0xE8A5,
        "file-video-camera" | "video" => 0xE714,
        "folder" => 0xE8B7,
        "folder-input" | "folder-output" => 0xE8DE,
        "folder-open" => 0xE838,
        "gauge" => 0xEC4A,
        "globe" => 0xE774,
        "globe-off" => 0xF384,
        "hard-drive" => 0xEDA2,
        "headphones" => 0xE7F6,
        "info" => 0xE946,
        "keyboard" => 0xE765,
        "languages" => 0xF2B7,
        "layers" => 0xE81E,
        "layout-list" | "list-tree" => 0xE8FD,
        "leaf" => 0xE8BE,
        "library" => 0xE8F1,
        "link" => 0xE71B,
        "list" => 0xEA37,
        "list-checks" => 0xE9D5,
        "lock" => 0xE72E,
        "log-out" => 0xF3B1,
        "map-pin" => 0xE707,
        "maximize" | "maximize-2" => 0xE740,
        "menu" => 0xE700,
        "message-square" => 0xE8BD,
        "mic" => 0xE720,
        "mic-off" => 0xF781,
        "minimize-2" => 0xE73F,
        "minus" => 0xE738,
        "monitor" => 0xE7F4,
        "moon" => 0xE708,
        "mouse" => 0xE962,
        "mouse-pointer" => 0xE8B0,
        "mouse-pointer-click" => 0xE7C9,
        "move" => 0xE7C2,
        "network" => 0xE968,
        "package" => 0xE7B8,
        "paintbrush" | "wand" => 0xE771,
        "palette" => 0xE790,
        "panel-bottom" => 0xE90E,
        "panel-left" => 0xE90C,
        "panel-left-close" => 0xE89F,
        "panel-left-open" => 0xE8A0,
        "panel-right" => 0xE90D,
        "pause" => 0xE769,
        "pin" => 0xE718,
        "pin-off" => 0xE77A,
        "plane" => 0xE709,
        "play" => 0xE768,
        "power" => 0xE7E8,
        "printer" => 0xE749,
        "projector" => 0xEBC6,
        "puzzle" => 0xEA86,
        "refresh-cw" => 0xE895,
        "repeat" => 0xE8EE,
        "rotate-ccw" => 0xE7A7,
        "rotate-cw-square" => 0xE7AD,
        "ruler" => 0xED5E,
        "save" => 0xE74E,
        "search" => 0xE721,
        "send" => 0xE724,
        "server" => 0xE977,
        "settings-2" | "sliders-horizontal" => 0xE9E9,
        "share" => 0xE72D,
        "shield-alert" | "triangle-alert" => 0xE7BA,
        "shield-check" => 0xEA18,
        "skip-back" => 0xE892,
        "skip-forward" => 0xE893,
        "sparkles" => 0xE794,
        "square" => 0xE739,
        "square-check" => 0xE73A,
        "square-plus" => 0xECC8,
        "square-terminal" | "terminal" => 0xE756,
        "star" => 0xE734,
        "sun" => 0xE706,
        "sun-moon" => 0xE793,
        "tag" => 0xE8EC,
        "text-align-justify" => 0xE8E4,
        "timer" => 0xE916,
        "type" => 0xE8D2,
        "usb" => 0xE88E,
        "user" => 0xE77B,
        "users" => 0xE716,
        "volume" => 0xE992,
        "volume-1" => 0xE993,
        "volume-2" => 0xE995,
        "volume-off" | "volume-x" => 0xE74F,
        "wifi" => 0xE701,
        "wifi-high" => 0xE874,
        "wifi-low" => 0xE873,
        "wifi-off" => 0xEB5E,
        "wrench" => 0xE90F,
        "zap" => 0xE945,
        "zoom-in" => 0xE8A3,
        "zoom-out" => 0xE71F,
        "window-close" => 0xE8BB,
        "window-maximize" => 0xE922,
        "window-minimize" => 0xE921,
        "window-restore" => 0xE923,
        _ => return None,
    };
    char::from_u32(code)
}

/// Explorer's font and its size at 100 %, read once.
fn explorer_font() -> &'static (String, f32) {
    static FONT: OnceLock<(String, f32)> = OnceLock::new();
    FONT.get_or_init(|| {
        let (name, px) = rf_win::icon_font::explorer_font().unwrap_or_else(|| ("Segoe UI".into(), 12.));
        (name, list_size(px, rf_win::icon_font::windows_text_scale()))
    })
}

/// The lists' text size from the font's size and Windows' "Text size". The larger of the two readings, not their product: the font's
/// size may have the factor in it already. At most the app's own largest list text (14 px at 125 %), which the rows are made for.
fn list_size(font_px: f32, windows_scale: f32) -> f32 {
    font_px.max((12. * windows_scale).round()).min(17.5)
}

/// Windows' "Text size" for the texts that are not the lists' (menus, bars, pages), 1 with the mode off. At most 1.25, the most the
/// app's own "Text size" gives: the bars and rows have no room for more. Read once, as the font is.
pub fn interface_scale() -> f32 {
    static SCALE: OnceLock<f32> = OnceLock::new();
    if enabled() { *SCALE.get_or_init(|| rf_win::icon_font::windows_text_scale().min(1.25)) } else { 1. }
}

/// The interface's font while the mode is on (a font chosen in Settings still wins: see `settings::apply_component_theme`).
pub fn font() -> Option<&'static str> {
    enabled().then(|| explorer_font().0.as_str())
}

/// The size of the lists' and the sidebar's text while the mode is on: Explorer's, with the "Text size" of Settings on top.
pub fn text_px(window: &Window) -> Option<Pixels> {
    enabled().then(|| px((explorer_font().1 * f32::from(window.rem_size()) / 16. / interface_scale()).round()))
}

/// Explorer's text size at 100 %, for the sidebar, which has a "Text size" of its own.
pub fn base_text_px() -> f32 {
    explorer_font().1
}

/// The shell's picture of a place (a tab's, a sidebar row's, a tree row's), `None` with the mode off, for a page of the app's own,
/// and until the picture has come.
pub fn place_icon(images: &mut ImageCache, place: &Location, recycle_state: u8, size: u32, cx: &mut Context<ImageCache>) -> Option<Arc<RenderImage>> {
    if !enabled() {
        return None;
    }
    match place {
        Location::Path(path) => images.shell_icon_ui(&path.to_string_lossy(), size, cx),
        // (Explorer's own Home, in its navigation pane since Windows 11)
        Location::Home if rf_win::osver::is_win11() => images.shell_icon_ui("::{f874310e-b6b7-47dc-bc84-b9e6b38f5903}", size, cx),
        Location::RecycleBin => images.shell_icon_state_ui("::{645ff040-5081-101b-9f08-00aa002f954e}", size, recycle_state, cx),
        Location::Library { file, .. } => images.shell_icon_ui(&file.to_string_lossy(), size, cx),
        Location::Shell { parsing, .. } => images.shell_icon_ui(parsing, size, cx),
        _ => None,
    }
}

/// The shell's picture of a folder that stands for no path (a folder of bookmarks).
pub fn folder_icon(images: &mut ImageCache, size: u32, cx: &mut Context<ImageCache>) -> Option<Arc<RenderImage>> {
    enabled().then(|| images.windows_folder_ui(size, cx)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_with_a_glyph_is_an_icon_of_the_app() {
        // a misspelt name would silently keep the app's own picture
        let source = include_str!("commander_icons.rs");
        let table = source.split("let code = match name {").nth(1).unwrap().split("_ => return None").next().unwrap();
        let names: Vec<&str> = table.split('"').skip(1).step_by(2).collect();
        assert!(names.len() > 150);
        for name in names {
            assert!(glyph(name).is_some());
            assert!(gpui_kit::assets::AllAssets.load(&format!("icons/{name}.svg")).is_ok_and(|s| s.is_some()), "no icon named {name}");
        }
    }

    #[test]
    fn the_lists_text_follows_windows_text_size() {
        assert_eq!(list_size(12., 1.), 12.);
        assert_eq!(list_size(12., 1.25), 15.);
        assert_eq!(list_size(15., 1.25), 15., "the factor is not counted twice");
        assert_eq!(list_size(27., 2.25), 17.5);
    }

    #[test]
    fn a_glyph_is_drawn_from_windows_own_font() {
        let svg = String::from_utf8(windows_svg("icons/search.svg").expect("Windows has its icon font")).unwrap();
        assert!(svg.starts_with("<svg") && svg.contains("<path d=\"M"), "{svg}");
        // no glyph says this: the app's own picture stays
        assert!(windows_svg("icons/git-branch.svg").is_none());
    }

    #[test]
    fn with_the_mode_off_the_apps_own_icons_come() {
        let ours = Assets.load("icons/search.svg").unwrap().unwrap();
        assert_eq!(ours, gpui_kit::assets::AllAssets.load("icons/search.svg").unwrap().unwrap());
        assert!(font().is_none());
        assert!(windows_icons(true) && !windows_icons(false));
    }
}
