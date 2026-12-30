//! This fork: the arrow of the hidden icons turns over itself when their panel opens and turns back when it closes, as Windows 11's.

use std::cell::Cell;
use std::time::Duration;

use gpui::{Animation, AnimationExt as _, AnyElement, IntoElement as _, ease_in_out, radians};
use rf_ui::Icon;

/// Half a turn takes this long.
const TURN: Duration = Duration::from_millis(200);

thread_local! {
    /// Whether the panel was open when the arrow was last drawn, and how many times that has changed (0: nothing to play yet).
    static LAST: Cell<(bool, usize)> = const { Cell::new((false, 0)) };
}

fn next(last: (bool, usize), open: bool) -> (bool, usize) {
    if last.0 == open { last } else { (open, last.1 + 1) }
}

/// The arrow's angle, `t` of the way: up to over when opening, over to up when closing.
fn angle(open: bool, t: f32) -> f32 {
    std::f32::consts::PI * if open { t } else { 1.0 - t }
}

pub(super) fn turning(open: bool, icon: Icon) -> AnyElement {
    let now = next(LAST.get(), open);
    LAST.set(now);
    if now.1 == 0 || !crate::settings::animations() {
        return icon.rotate(radians(angle(open, 1.0))).into_any_element();
    }
    icon.with_animation(("tray-chevron-turn", now.1), Animation::new(TURN).with_easing(ease_in_out), move |icon, t| icon.rotate(radians(angle(open, t)))).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrow_turns_once_each_time_the_panel_opens_or_closes() {
        let still = next((false, 0), false);
        assert_eq!(still, (false, 0), "nothing plays before the first opening");
        let open = next(still, true);
        assert_eq!((open, next(open, true)), ((true, 1), (true, 1)));
        assert_eq!(next(open, false), (false, 2));
        assert_eq!((angle(true, 0.0), angle(false, 1.0)), (0.0, 0.0));
        assert_eq!(angle(true, 1.0), angle(false, 0.0));
    }
}
