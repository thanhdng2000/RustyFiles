//! fork, Commander mode: the settings' readers that Commander mode changes live in this crate, which cannot call rf-app's
//! `commander.rs`. rf-app sets the switch and hands over its measures here (`commander::sync`), and the readers ask through one line each.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui_kit::*;

static ON: AtomicBool = AtomicBool::new(false);
static TEXT_PX: OnceLock<fn(&Window) -> Option<Pixels>> = OnceLock::new();
static SCALE: OnceLock<fn() -> f32> = OnceLock::new();

/// Commander mode on or off, as rf-app's `commander::sync` last set it.
pub fn set_enabled(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ON.load(Ordering::Relaxed)
}

/// rf-app's Explorer text size (`commander_icons::text_px`) and Windows' "Text size" factor (`commander_icons::interface_scale`).
pub fn register(text_px: fn(&Window) -> Option<Pixels>, interface_scale: fn() -> f32) {
    let _ = TEXT_PX.set(text_px);
    let _ = SCALE.set(interface_scale);
}

/// The list's text size while Commander mode is on: Explorer's.
pub fn text_px(window: &Window) -> Option<Pixels> {
    TEXT_PX.get().and_then(|f| f(window))
}

/// Windows' own "Text size" while Commander mode is on, else 1.
pub fn interface_scale() -> f32 {
    SCALE.get().map_or(1., |f| f())
}
