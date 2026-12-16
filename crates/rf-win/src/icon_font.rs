//! Windows' icon font as vector pictures, and the font File Explorer writes its lists in (fork: Commander mode).
//!
//! WHY outlines and not text: every icon of the interface is an SVG asking for a path and a colour. A glyph of Segoe Fluent Icons
//! given as an SVG takes the same place everywhere (buttons, menus, the toolkit's own controls) without touching the code that draws
//! it. The font is Windows' own and is read from the PC it runs on; nothing of it is shipped.

use windows::Win32::Graphics::Gdi::*;
use windows::core::PCWSTR;

/// The icon font's em in font units: asked at this height, the outline comes unscaled.
const EM: i32 = 2048;
const GGI_MARK_MISSING: u32 = 1;

/// `ch` of the icon font `family` as an SVG document (a square of the font's em), `None` when this PC has no such font or the font
/// no such glyph. `pad` is the empty room kept on each side, as a share of the em.
pub fn glyph_svg(family: &str, ch: char, pad: f32) -> Option<Vec<u8>> {
    let code = u16::try_from(u32::from(ch)).ok()?;
    let wide: Vec<u16> = family.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: the DC and the font are made and freed here; every buffer outlives the call it is given to.
    let (outline, ascent) = unsafe {
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            return None;
        }
        let font = CreateFontW(-EM, 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, OUT_TT_ONLY_PRECIS, CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY, 0, PCWSTR(wide.as_ptr()));
        let before = SelectObject(dc, font.into());
        let read = read_outline(dc, family, code);
        SelectObject(dc, before);
        let _ = DeleteObject(font.into());
        let _ = DeleteDC(dc);
        read?
    };
    let path = svg_path(&outline, ascent)?;
    let pad = pad * EM as f32;
    let side = EM as f32 + 2. * pad;
    Some(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="{} {} {side} {side}"><path d="{path}"/></svg>"#, -pad, -pad).into_bytes())
}

unsafe fn read_outline(dc: HDC, family: &str, code: u16) -> Option<(Vec<u8>, f32)> {
    unsafe {
        // (GDI gives another font for one that is not installed)
        let mut face = [0u16; 64];
        let n = GetTextFaceW(dc, Some(&mut face));
        let face = String::from_utf16_lossy(&face[..usize::try_from(n).ok()?.saturating_sub(1)]);
        if !face.eq_ignore_ascii_case(family) {
            return None;
        }
        let mut glyph = 0u16;
        let text = [code, 0];
        GetGlyphIndicesW(dc, PCWSTR(text.as_ptr()), 1, &mut glyph, GGI_MARK_MISSING);
        if glyph == 0xFFFF {
            return None;
        }
        let mut tm = TEXTMETRICW::default();
        if !GetTextMetricsW(dc, &mut tm).as_bool() {
            return None;
        }
        let one = FIXED { fract: 0, value: 1 };
        let same = MAT2 { eM11: one, eM22: one, ..Default::default() };
        let mut gm = GLYPHMETRICS::default();
        let format = GET_GLYPH_OUTLINE_FORMAT(GGO_NATIVE.0 | GGO_UNHINTED.0);
        let size = GetGlyphOutlineW(dc, u32::from(code), format, &mut gm, 0, None, &same);
        if size == 0 || size == GDI_ERROR as u32 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        let got = GetGlyphOutlineW(dc, u32::from(code), format, &mut gm, size, Some(buf.as_mut_ptr().cast()), &same);
        (got == size).then_some((buf, tm.tmAscent as f32))
    }
}

/// GDI's native outline (contours of lines and curves, y upwards from the baseline) as an SVG path. `None` when the bytes do not
/// hold what their own lengths say. Pure.
fn svg_path(buf: &[u8], ascent: f32) -> Option<String> {
    use std::fmt::Write;
    let u32_at = |at: usize| Some(u32::from_le_bytes(buf.get(at..at + 4)?.try_into().ok()?));
    let u16_at = |at: usize| Some(u16::from_le_bytes(buf.get(at..at + 2)?.try_into().ok()?));
    // a FIXED is a 16.16 number, the fraction first; a point is two of them
    let point = |at: usize| Some((u32_at(at)? as i32 as f32 / 65536., ascent - u32_at(at + 4)? as i32 as f32 / 65536.));
    let mut d = String::new();
    let mut at = 0;
    while at < buf.len() {
        // TTPOLYGONHEADER: the contour's bytes, its kind, its first point
        let end = at + (u32_at(at)? as usize).max(16);
        let (x, y) = point(at + 8)?;
        write!(d, "M{x} {y}").ok()?;
        at += 16;
        while at < end {
            // TTPOLYCURVE: the kind, how many points, the points
            let (kind, n) = (u16_at(at)?, usize::from(u16_at(at + 2)?));
            let p = (0..n).map(|i| point(at + 4 + i * 8)).collect::<Option<Vec<_>>>()?;
            match kind {
                1 => p.iter().try_for_each(|(x, y)| write!(d, "L{x} {y}")).ok()?,
                // a run of control points: the curve passes halfway between two of them, and ends on the last point
                2 => {
                    for i in 0..n.saturating_sub(1) {
                        let (cx, cy) = p[i];
                        let (x, y) = if i + 2 < n { ((cx + p[i + 1].0) / 2., (cy + p[i + 1].1) / 2.) } else { p[i + 1] };
                        write!(d, "Q{cx} {cy} {x} {y}").ok()?;
                    }
                }
                3 => p.chunks_exact(3).try_for_each(|c| write!(d, "C{} {} {} {} {} {}", c[0].0, c[0].1, c[1].0, c[1].1, c[2].0, c[2].1)).ok()?,
                _ => return None,
            }
            at += 4 + n * 8;
        }
        d.push('Z');
    }
    (!d.is_empty()).then_some(d)
}

/// The font File Explorer writes the names in its lists and its folder tree with (Windows' "icon title" font): its family, and its
/// size in pixels at 100 %.
pub fn explorer_font() -> Option<(String, f32)> {
    use windows::Win32::UI::HiDpi::SystemParametersInfoForDpi;
    use windows::Win32::UI::WindowsAndMessaging::SPI_GETICONTITLELOGFONT;
    let mut lf = LOGFONTW::default();
    let size = std::mem::size_of::<LOGFONTW>() as u32;
    // SAFETY: `lf` is the structure this question fills, with its own size.
    unsafe { SystemParametersInfoForDpi(SPI_GETICONTITLELOGFONT.0, size, Some((&raw mut lf).cast()), 0, 96) }.ok()?;
    let name = String::from_utf16_lossy(&lf.lfFaceName).trim_end_matches('\0').to_string();
    let px = lf.lfHeight.unsigned_abs() as f32;
    (!name.is_empty() && px > 0.).then_some((name, px))
}

/// Windows' "Text size" (Settings > Accessibility) as a factor: 1 to 2.25.
pub fn windows_text_scale() -> f32 {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;
    let mut percent = 0u32;
    let mut len = size_of::<u32>() as u32;
    // SAFETY: a number of `len` bytes is read into `percent`. (The value is missing until the slider was moved once.)
    let read = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Accessibility"), w!("TextScaleFactor"), RRF_RT_REG_DWORD, None, Some((&raw mut percent).cast()), Some(&mut len))
    };
    if read.is_ok() { percent.clamp(100, 225) as f32 / 100. } else { 1. }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(v: i32) -> [u8; 4] {
        (v << 16).to_le_bytes()
    }

    #[test]
    fn an_outline_becomes_a_path_with_y_turned_down() {
        // one contour from (0, 0): a line to (10, 0), then a curve by (10, 10) and (0, 10) back to (0, 0)
        let mut body = Vec::new();
        body.extend(1u16.to_le_bytes());
        body.extend(1u16.to_le_bytes());
        for v in [10, 0] {
            body.extend(fixed(v));
        }
        body.extend(2u16.to_le_bytes());
        body.extend(3u16.to_le_bytes());
        for v in [10, 10, 0, 10, 0, 0] {
            body.extend(fixed(v));
        }
        let mut buf = Vec::new();
        buf.extend((16 + body.len() as u32).to_le_bytes());
        buf.extend(24u32.to_le_bytes());
        buf.extend(fixed(0));
        buf.extend(fixed(0));
        buf.extend(body);
        assert_eq!(svg_path(&buf, 20.).as_deref(), Some("M0 20L10 20Q10 10 5 10Q0 10 0 20Z"));
        // a cut buffer is refused, not read past its end
        assert_eq!(svg_path(&buf[..buf.len() - 4], 20.), None);
    }

    #[test]
    fn a_font_that_is_not_there_gives_no_picture() {
        assert!(glyph_svg("No Such Icon Font", '\u{E721}', 0.).is_none());
    }

    #[test]
    fn windows_says_which_font_explorer_uses() {
        let (name, px) = explorer_font().expect("Windows has an icon title font");
        assert!(!name.is_empty() && px >= 6., "{name} {px}");
        assert!((1. ..=2.25).contains(&windows_text_scale()));
    }
}
