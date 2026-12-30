//! The right side of the Dock as Windows 11's taskbar has it, for `dock_w11` (this fork): the symbols of the icon font that is part of
//! the user's own Windows (named here, never shipped), closer together and without lines between them (`plan::button_w`).

use gpui::*;
use rf_ui::{Icon, IconName as L};

use super::look::Palette;

/// A symbol's size, dock units: Windows' own.
const GLYPH: f32 = 16.;

/// The symbol's place in Segoe Fluent Icons and Segoe MDL2 Assets, which have it at the same one.
fn glyph(icon: L) -> Option<&'static str> {
    Some(match icon {
        L::Wifi => "\u{E701}",
        L::WifiZero | L::WifiLow => "\u{E872}",
        L::WifiHigh => "\u{E873}",
        L::EthernetPort | L::Network => "\u{E839}",
        L::GlobeOff | L::WifiOff => "\u{F384}",
        L::Volume => "\u{E992}",
        L::Volume1 => "\u{E993}",
        L::Volume2 => "\u{E995}",
        L::VolumeX | L::VolumeOff => "\u{E74F}",
        L::Bell => "\u{EA8F}",
        L::ShieldCheck => "\u{EA18}",
        L::Keyboard => "\u{E765}",
        _ => return None,
    })
}

/// The symbol as the setting has it: Windows' own, or the program's at its `size`.
pub(super) fn symbol(icon: L, size: f32, pal: Palette, k: f32) -> AnyElement {
    match glyph(icon).filter(|_| rf_win::dock::tray_strip::windows_side()) {
        Some(g) => div().text_color(pal.text().hsla()).child(crate::icons::windows_theme_glyph(g, px(GLYPH * k))).into_any_element(),
        None => Icon::new(icon).size(px(size * k)).text_color(pal.text().hsla()).into_any_element(),
    }
}

/// A symbol in the control centre of the W11 style: Windows' own where the font has it, else the program's.
pub(super) fn panel_symbol(icon: L, size: f32, color: Hsla) -> AnyElement {
    let own = glyph(icon).or_else(|| {
        Some(match icon {
            L::Activity => "\u{E9D9}",
            L::Bluetooth | L::BluetoothConnected => "\u{E702}",
            L::Moon => "\u{E708}",
            L::Plane => "\u{E709}",
            L::Sun => "\u{E706}",
            L::Mic => "\u{E720}",
            L::MicOff => "\u{F781}",
            L::Settings => "\u{E713}",
            L::SlidersHorizontal => "\u{E70F}",
            L::Projector => "\u{EBC6}",
            L::ArrowLeft => "\u{E72B}",
            L::RotateCw => "\u{E72C}",
            L::ChevronRight => "\u{E76C}",
            L::ChevronUp => "\u{E70E}",
            L::ChevronDown => "\u{E70D}",
            _ => return None,
        })
    });
    match own {
        Some(g) => div().text_color(color).child(crate::icons::windows_theme_glyph(g, px(size))).into_any_element(),
        None => Icon::new(icon).size(px(size)).text_color(color).into_any_element(),
    }
}

/// How wide a button of the bar is, dock units: Windows 11's gives the language's name and the battery more room than the other symbols.
pub(super) fn width(which: rf_win::dock::status_order::Status) -> f32 {
    use rf_win::dock::status_order::Status;
    match which {
        Status::Language => 45.,
        Status::Battery => 32.,
        _ => super::plan::button_w(),
    }
}

/// The font of the clock and the language: Windows 11 writes its taskbar with the cut of its own font made for small text, a little wider
/// and lower than the one for text. `None` where the user has another font, and on a Windows without it (10).
pub(super) fn font(cx: &App) -> Option<SharedString> {
    const SMALL: &str = "Segoe UI Variable Small";
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let own = super::host::dock_font(cx).is_some_and(|f| !f.starts_with("Segoe UI"));
    if own || !rf_win::dock::tray_strip::windows_side() {
        return None;
    }
    let system = cx.text_system();
    THERE.get_or_init(|| system.get_font_for_id(system.resolve_font(&gpui::font(SMALL))).is_some_and(|f| f.family.as_str() == SMALL)).then(|| SMALL.into())
}

/// The bar's own colour, dark or light: nearly black, or a light grey, where the theme's cards (its menus' colour) are lighter.
pub(super) fn bar(dark: bool) -> u32 {
    if dark { 0x1C1C1C } else { 0xEEEEEE }
}

#[cfg(test)]
mod tests {
    use super::super::cc_model;
    use super::glyph;

    #[test]
    fn every_state_of_the_network_and_the_sound_has_a_symbol() {
        use rf_win::sysstatus::{audio::VolumeGlyph as V, network::NetworkGlyph as N};
        for n in [N::Off, N::Ethernet, N::WiFi(0), N::WiFi(1), N::WiFi(2), N::WiFi(3), N::Other, N::NoInternet] {
            assert!(glyph(cc_model::network_icon(n)).is_some());
        }
        for v in [V::Unavailable, V::Muted, V::Silent, V::Low, V::High] {
            assert!(glyph(cc_model::volume_icon(v)).is_some());
        }
    }
}
