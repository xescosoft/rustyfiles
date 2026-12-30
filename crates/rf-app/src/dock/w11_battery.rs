//! The battery as Windows 11 draws it in its taskbar, for `dock_battery_w11` (this fork): a lying battery filled as far as its level,
//! green while it charges, yellow with energy saver or when it runs low, red when it is nearly empty. Drawn here, not copied: no
//! picture or font of Microsoft's is in it.

use gpui::*;
use rf_ui::{Icon, IconName as L};
use rf_win::sysstatus::power::BatterySnapshot;

use super::cc_model::{BatteryTone, battery_tone};
use super::look::Tint;

/// The body in dock units, its tip apart. The whole symbol fits the other symbols' button.
const W: f32 = 22.;
const H: f32 = 12.;
/// Between the body's edge and the fill.
const INSET: f32 = 2.5;

/// How wide the fill is: from its first percent on there is something to see.
fn fill_width(percent: Option<u8>) -> f32 {
    let full = W - 2. * INSET;
    match percent {
        None | Some(0) => 0.,
        Some(p) => (full * f32::from(p.min(100)) / 100.).max(1.5),
    }
}

/// The fill's colour on the dark and on the light dock; `None`: the text's.
fn colours(s: &BatterySnapshot) -> Option<(u32, u32)> {
    match battery_tone(s) {
        BatteryTone::Charging => Some((0x2fa84f, 0x55c26a)),
        BatteryTone::Critical => Some((0xf0504a, 0xc42b1c)),
        BatteryTone::Low => Some((0xffc83d, 0xe0a100)),
        BatteryTone::Plain if s.saver => Some((0xffc83d, 0xe0a100)),
        BatteryTone::Plain => None,
    }
}

/// `mix`: from the dark dock (0) to the light one (1), as the palette's.
pub(super) fn symbol(s: &BatterySnapshot, text: Hsla, mix: f32, k: f32, bolt: impl FnOnce(Hsla, f32) -> AnyElement) -> AnyElement {
    let fill = colours(s).map_or(text, |(dark, light)| Tint::mix(Tint::new(dark, 1.), Tint::new(light, 1.), mix).hsla());
    // (over a fill in the text's own colour the plug takes the opposite one: `mix` can say dark over a bar of a light colour)
    let ink = Tint::new(if text.l > 0.5 { 0x101010 } else { 0xffffff }, 1.).hsla();
    let mark = if s.charging {
        Some(bolt(text, 10. * k))
    } else if s.on_ac {
        let over_fill = s.percent.is_some_and(|p| p >= 65);
        Some(Icon::new(L::Plug).size(px(8. * k)).text_color(if over_fill { ink } else { text }).into_any_element())
    } else {
        None
    };
    div()
        .flex()
        .items_center()
        .gap(px(0.75 * k))
        .child(
            div()
                .relative()
                .w(px(W * k))
                .h(px(H * k))
                .rounded(px(3.5 * k))
                .border(px((1.2 * k).max(1.)))
                .border_color(text)
                // (measured from inside the border)
                .child(div().absolute().left(px((INSET - 1.2) * k)).top(px((INSET - 1.2) * k)).w(px(fill_width(s.percent) * k)).h(px((H - 2. * INSET) * k)).rounded(px(1.5 * k)).bg(fill))
                .children(mark.map(|m| div().absolute().inset_0().flex().items_center().justify_center().child(m))),
        )
        .child(div().w(px(1.75 * k)).h(px(5. * k)).rounded(px(1. * k)).bg(text))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    // (not `*`: gpui has a `test` of its own)
    use super::{BatterySnapshot, INSET, W, colours, fill_width};

    fn at(percent: u8) -> BatterySnapshot {
        BatterySnapshot { present: true, percent: Some(percent), ..Default::default() }
    }

    #[test]
    fn the_fill_follows_the_level_and_stays_in_the_body() {
        assert_eq!((fill_width(None), fill_width(Some(0))), (0., 0.));
        assert!(fill_width(Some(1)) >= 1.5, "something to see from the first percent");
        assert!((1..=100).all(|p| fill_width(Some(p)) >= fill_width(Some(p - 1))));
        assert_eq!(fill_width(Some(100)), W - 2. * INSET);
        assert_eq!(fill_width(Some(255)), fill_width(Some(100)));
    }

    #[test]
    fn the_colour_says_the_state() {
        assert_eq!(colours(&at(80)), None);
        let charging = colours(&BatterySnapshot { charging: true, on_ac: true, ..at(10) });
        let saver = colours(&BatterySnapshot { saver: true, ..at(60) });
        assert_eq!(saver, colours(&at(20)));
        assert!(charging != saver && charging != colours(&at(5)) && saver != colours(&at(5)));
        assert_eq!(colours(&BatterySnapshot { on_ac: true, ..at(5) }), None, "plugged in it is not running out");
    }
}
