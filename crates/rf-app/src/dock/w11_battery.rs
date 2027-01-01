//! The battery as Windows 11 draws it in its taskbar, for `dock_battery_w11` (this fork): a lying battery filled as far as its level,
//! green while there is enough, yellow with energy saver or when it goes down, orange when it runs low and red when it is nearly
//! empty; the bolt says that it is plugged in. Drawn here, not copied: no
//! picture or font of Microsoft's is in it.

use gpui::*;
use rf_win::sysstatus::power::BatterySnapshot;

use super::cc_model::{BatteryTone, battery_tone};
use super::look::Tint;

/// The body in dock units, its tip apart, and the room above it for the bolt, which stands out at the top.
const W: f32 = 19.;
const H: f32 = 10.;
const ABOVE: f32 = 3.;
/// Between the body's edge and the fill.
const INSET: f32 = 2.;

/// How wide the fill is: from its first percent on there is something to see.
fn fill_width(percent: Option<u8>) -> f32 {
    let full = W - 2. * INSET;
    match percent {
        None | Some(0) => 0.,
        Some(p) => (full * f32::from(p.min(100)) / 100.).max(1.5),
    }
}

/// From here down it is yellow: a word before the orange of a low battery.
const GOING_DOWN: u8 = 40;

/// The fill's colour on the dark and on the light dock; `None` (no reading): the text's. Green as long as it is plugged in.
fn colours(s: &BatterySnapshot) -> Option<(u32, u32)> {
    match battery_tone(s) {
        _ if s.charging || s.on_ac => Some((0x9fd89f, 0x107c10)),
        BatteryTone::Critical => Some((0xf0504a, 0xc42b1c)),
        BatteryTone::Low => Some((0xff9a3d, 0xd86a00)),
        _ if s.saver || s.percent.is_some_and(|p| p <= GOING_DOWN) => Some((0xffc83d, 0xe0a100)),
        _ => s.percent.map(|_| (0x9fd89f, 0x107c10)),
    }
}

pub(super) fn symbol(s: &BatterySnapshot, text: Hsla, k: f32) -> AnyElement {
    // (told from the text: the palette can say dark over a bar of a light colour)
    let on_dark = text.l > 0.5;
    let fill = colours(s).map_or(text, |(dark, light)| Tint::new(if on_dark { dark } else { light }, 1.).hsla());
    // (the bar's own colour, for the gap around the bolt)
    let bar = Tint::new(super::w11_side::bar(on_dark), 1.).hsla();
    div()
        .relative()
        .w(px((W + 1.) * k))
        .h(px((H + 2. * ABOVE) * k))
        .child(
            div()
                .absolute()
                .left_0()
                .top(px(ABOVE * k))
                .w(px(W * k))
                .h(px(H * k))
                .rounded(px(3. * k))
                .border(px(k.max(1.)))
                .border_color(text)
                // (measured from inside the border)
                .child(div().absolute().left(px((INSET - 1.) * k)).top(px((INSET - 1.) * k)).w(px(fill_width(s.percent) * k)).h(px((H - 2. * INSET) * k)).rounded(px(1. * k)).bg(fill)),
        )
        .child(div().absolute().left(px(W * k)).top(px((ABOVE + 3.) * k)).w(px(1. * k)).h(px(4. * k)).rounded_r(px(1. * k)).bg(text))
        .children((s.charging || s.on_ac).then(|| bolt(text, bar, k)))
        .into_any_element()
}

/// The bolt over the body's upper half, with a thin gap around it in the bar's colour.
fn bolt(color: Hsla, gap: Hsla, k: f32) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            const BOLT: [(f32, f32); 7] = [(3.1, 0.), (3.1, 3.), (5., 3.), (5., 3.9), (2.9, 8.), (2., 8.), (2., 5.)];
            const LEFT: (f32, f32) = (0., 4.6);
            let pts: Vec<Point<Pixels>> =
                BOLT.iter().chain(std::iter::once(&LEFT)).map(|&(x, y)| bounds.origin + point(px((x + 7.) * k), px(y * k))).collect();
            let edge = PathBuilder::stroke(px(2.4 * k));
            for (mut path, color) in [(edge, gap), (PathBuilder::fill(), color)] {
                path.add_polygon(&pts, true);
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .absolute()
    .inset_0()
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
        assert_eq!(colours(&BatterySnapshot { percent: None, ..at(0) }), None, "no reading");
        let charging = colours(&BatterySnapshot { charging: true, on_ac: true, ..at(10) });
        let saver = colours(&BatterySnapshot { saver: true, ..at(60) });
        assert_eq!(colours(&at(80)), charging, "enough is green without the charger too");
        assert_eq!(saver, colours(&at(35)));
        let steps = [100, 35, 20, 5].map(|p| colours(&at(p)));
        assert!((1..4).all(|i| !steps[..i].contains(&steps[i])), "green, yellow, orange, red: {steps:?}");
        assert!(charging != saver && charging != colours(&at(5)) && saver != colours(&at(5)));
        assert_eq!(colours(&BatterySnapshot { on_ac: true, ..at(100) }), charging, "full and plugged in is green too, as in Windows");
    }
}
