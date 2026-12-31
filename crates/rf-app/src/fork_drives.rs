//! How full a drive is, on its card in This PC (this fork). The original writes there what it writes of any folder, "File folder", and no
//! space. With the W11 style the card is File Explorer's tile: a flat bar, blue and red once less than a tenth is free, over "free of".
//! Every other style has one of ours: ten blocks in the accent colour, amber and then red as the drive fills up, with the per cent.

use crate::theme::Palette;
use gpui::prelude::FluentBuilder as _;
use gpui::*;
use rf_core::format;
use rf_win::Drive;

/// The colours of File Explorer's bar, the same in light and dark.
const WINDOWS_FILL: u32 = 0x26A0DA;
const WINDOWS_FULL: u32 = 0xDA2626;
const AMBER: u32 = 0xE8A317;
const BLOCKS: usize = 10;

/// Whether the space of this drive can be told: not of an empty card reader, a share that does not answer, or a cloud's mount.
fn known(d: &Drive) -> bool {
    d.total > 0 && !d.no_media && !crate::places::is_google_drive_mount(d)
}

/// Whether a layout is asked for This PC, by the name it is remembered under.
pub(super) fn is_this_pc(key: &std::path::Path) -> bool {
    let parsing = key.to_string_lossy().into_owned();
    rf_core::Location::Shell { parsing, name: String::new() }.is_this_pc()
}

/// How much of each block is filled.
fn blocks(frac: f32) -> [f32; BLOCKS] {
    std::array::from_fn(|i| (frac.clamp(0., 1.) * BLOCKS as f32 - i as f32).clamp(0., 1.))
}

/// `[Catalan, Spanish, English]`, as `fork_run`'s texts.
fn free_of(free: &str, total: &str) -> String {
    match crate::i18n::active().code() {
        "ca" | "es-ES" | "es-419" => format!("{free} disponibles de {total}"),
        _ => format!("{free} free of {total}"),
    }
}

fn windows_bar(frac: f32, p: &Palette) -> AnyElement {
    let fill = if frac > 0.9 { WINDOWS_FULL } else { WINDOWS_FILL };
    div()
        .w_full()
        .h(px(14.))
        .p(px(1.))
        .border_1()
        .border_color(p.border)
        .bg(rgb(if p.dark { 0x3A3A3A } else { 0xE6E6E6 }))
        .child(div().h_full().w(relative(frac.clamp(0., 1.))).bg(rgb(fill)))
        .into_any_element()
}

fn own_bar(frac: f32, p: &Palette) -> AnyElement {
    let fill = if frac > 0.9 {
        p.danger
    } else if frac > 0.75 {
        rgb(AMBER).into()
    } else {
        p.accent
    };
    let block = |part: f32| div().flex_1().h_full().rounded(px(2.)).overflow_hidden().bg(p.pressed).child(div().h_full().w(relative(part)).rounded(px(2.)).bg(fill));
    div().w_full().h(px(8.)).flex().gap(px(3.)).children(blocks(frac).map(block)).into_any_element()
}

/// The lines under a drive's name on its card, or nothing (then the card says what it says of a folder).
pub(super) fn lines(d: &Drive, p: &Palette, line_h: Pixels) -> Option<AnyElement> {
    if !known(d) {
        return None;
    }
    let (frac, windows) = (d.used_fraction(), crate::settings::w11_look());
    let text = free_of(&format::size(d.free), &format::size(d.total));
    let words = div().flex_1().min_w_0().overflow_hidden().text_ellipsis().child(text);
    Some(
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(if windows { 2. } else { 5. }))
            .when(!windows, |d| d.pt(px(3.)))
            .child(if windows { windows_bar(frac, p) } else { own_bar(frac, p) })
            .child(
                div()
                    .flex()
                    .gap_2()
                    .text_xs()
                    .line_height(line_h)
                    .whitespace_nowrap()
                    .text_color(p.text_secondary)
                    .child(words)
                    .when(!windows, |d| d.child(div().flex_shrink_0().text_color(p.text).child(format!("{} %", (frac * 100.).round() as u32)))),
            )
            .into_any_element(),
    )
}

/// The bar of Home's drive cards in our two styles; the original's stays in its own.
pub(super) fn home_bar(d: &Drive, p: &Palette, xescosoft: bool) -> Option<AnyElement> {
    match (crate::settings::w11_look(), xescosoft) {
        (true, _) => Some(windows_bar(d.used_fraction(), p)),
        (_, true) => Some(own_bar(d.used_fraction(), p)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{blocks, is_this_pc};

    #[test]
    fn only_this_pc_itself_opens_as_tiles() {
        let is = |k: &str| is_this_pc(std::path::Path::new(k));
        assert!(is("::{20D04FE0-3AEA-1069-A2D8-08002B30309D}"));
        assert!(!is(r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\\?\usb#phone"));
        assert!(!is(r"C:\"));
    }

    #[test]
    fn the_blocks_fill_one_after_another() {
        assert_eq!(blocks(0.), [0.; 10]);
        assert_eq!(blocks(1.), [1.; 10]);
        let b = blocks(0.25);
        assert_eq!((b[1], b[3]), (1., 0.));
        assert!((b[2] - 0.5).abs() < 0.001);
        assert_eq!(blocks(1.7), [1.; 10]);
    }
}
