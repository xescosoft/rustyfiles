//! The buttons of our control centre in the user's order (this fork): the setting `dock_cc_order`, and the list in Settings where they
//! are moved, hidden and shown. With the W11 style every button of the grid takes part; the original panel keeps its tiles above and
//! its round buttons below, each in this order.
//!
//! An empty list is the usual order. A name the list does not have follows the others, so a button that a later version brings is not
//! lost, and one this version does not know is skipped.

use gpui::*;
use rf_ui::{FluentBuilder as _, Icon, IconName as L, h_flex, tokens::icon, v_flex};

use super::cc_model::{self, Quick, QuickState, Tile, Words};
use super::status_card::arrow;
use crate::settings::{self, Settings};
use crate::settings_view::switch;
use crate::t;
use crate::theme::Palette;

pub(super) const SNIP: &str = "snip";
pub(super) const EDIT: &str = "edit";
pub(super) const WINDOWS: &str = "windows";
pub(super) const NETWORK: &str = "network";

/// Every button, in the usual order: the cable last, as it is not a switch.
fn all() -> Vec<&'static str> {
    ["wifi", "bluetooth"].into_iter().chain(Quick::ALL.iter().map(|q| q.key())).chain([SNIP, EDIT, WINDOWS, NETWORK]).collect()
}

fn order(saved: &[String]) -> Vec<&'static str> {
    let all = all();
    let mut out: Vec<&'static str> = Vec::with_capacity(all.len());
    for key in saved.iter().filter_map(|k| all.iter().copied().find(|a| a == k)).chain(all.iter().copied()) {
        if !out.contains(&key) {
            out.push(key);
        }
    }
    out
}

/// Puts `items` in the saved order; with none saved they stay as they come.
pub(super) fn sort<T>(saved: &[String], items: &mut [T], key: impl Fn(&T) -> &'static str) {
    if saved.is_empty() {
        return;
    }
    let order = order(saved);
    items.sort_by_key(|i| order.iter().position(|k| *k == key(i)).unwrap_or(usize::MAX));
}

pub(super) fn tile_key(t: &Tile) -> &'static str {
    match t {
        Tile::Wifi => "wifi",
        Tile::Bluetooth => "bluetooth",
        Tile::Network => NETWORK,
        Tile::Battery => "battery",
    }
}

/// The order to save after the button at `from` took the place of the one at `to`.
fn placed(saved: &[String], from: usize, to: usize) -> Vec<String> {
    let mut all = order(saved);
    if from < all.len() && to < all.len() {
        let key = all.remove(from);
        all.insert(to, key);
    }
    all.into_iter().map(str::to_string).collect()
}

fn is_quick(key: &str) -> bool {
    key.starts_with("quick.")
}

fn is_shown(s: &Settings, key: &str) -> bool {
    let hidden = |k: &str| s.dock_cc_hidden.iter().any(|h| h == k);
    if key == WINDOWS { s.dock_cc_windows_button } else { !hidden(key) && !(is_quick(key) && hidden("quick")) }
}

fn show(s: &mut Settings, key: &'static str, on: bool) {
    if key == WINDOWS {
        s.dock_cc_windows_button = on;
        return;
    }
    // (one of them comes back from a row that was hidden whole: the others stay hidden)
    if on && is_quick(key) && s.dock_cc_hidden.iter().any(|h| h == "quick") {
        for q in Quick::ALL {
            s.dock_cc_hidden = cc_model::with_hidden(&s.dock_cc_hidden, q.key(), true);
        }
        s.dock_cc_hidden = cc_model::with_hidden(&s.dock_cc_hidden, "quick", false);
    }
    s.dock_cc_hidden = cc_model::with_hidden(&s.dock_cc_hidden, key, !on);
}

fn face(key: &'static str, words: Words) -> (L, &'static str) {
    if let Some(q) = Quick::ALL.into_iter().find(|q| q.key() == key) {
        return (q.icon(&QuickState::default()), q.name(words));
    }
    match key {
        "wifi" => (L::Wifi, cc_model::part_name(key, words)),
        "bluetooth" => (L::Bluetooth, cc_model::part_name(key, words)),
        SNIP => (L::Scissors, t!("Ekran alıntısı")),
        EDIT => (L::SlidersHorizontal, t!("Paneli düzenle")),
        WINDOWS => (L::PanelRight, t!("Windows hızlı ayarları")),
        _ => (L::EthernetPort, cc_model::part_name(NETWORK, words)),
    }
}

struct Texts {
    title: &'static str,
    usual: &'static str,
}

fn texts() -> Texts {
    match crate::i18n::active().code() {
        "ca" => Texts { title: "Botons: arrossegueu una fila o feu servir les fletxes per canviar-ne l'ordre", usual: "Torna a l'ordre habitual" },
        "es-ES" | "es-419" => Texts { title: "Botones: arrastra una fila o usa las flechas para cambiar el orden", usual: "Volver al orden habitual" },
        _ => Texts { title: "Buttons: drag a row or use the arrows to change their order", usual: "Back to the usual order" },
    }
}

/// A row while it is dragged.
#[derive(Clone)]
struct RowDrag {
    from: usize,
    title: SharedString,
}

impl Render for RowDrag {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        div().px_3().py_1p5().rounded(crate::theme::RADIUS).bg(p.card_bg).border_1().border_color(p.accent).text_sm().text_color(p.text).shadow_md().child(self.title.clone())
    }
}

/// The list, for the card of what the control centre shows.
pub(super) fn list(p: &Palette, s: &Settings, live: bool) -> Div {
    let (words, t) = (Words::current(), texts());
    let order = order(&s.dock_cc_order);
    let last = order.len() - 1;
    let rows = order.into_iter().enumerate().map(|(i, key)| {
        let shown = is_shown(s, key);
        let (icon_name, name) = face(key, words);
        let step = |to: Option<usize>| to.filter(|to| live && *to <= last).map(|to| Box::new(move |cx: &mut App| settings::update(cx, |s| s.dock_cc_order = placed(&s.dock_cc_order, i, to))) as Box<dyn Fn(&mut App)>);
        let (accent, color) = (p.accent, if shown { p.text } else { p.text_secondary });
        h_flex()
            .id(SharedString::from(format!("dock-cc-row-{key}")))
            .when(live, |d| {
                d.on_drag(RowDrag { from: i, title: name.into() }, |d: &RowDrag, _, _, cx| cx.new(|_| d.clone()))
                    .drag_over::<RowDrag>(move |s, d: &RowDrag, _, _| if d.from < i { s.border_b_2().border_color(accent) } else if d.from > i { s.border_t_2().border_color(accent) } else { s })
                    .on_drop(move |d: &RowDrag, _, cx| {
                        let from = d.from;
                        settings::update(cx, move |s| s.dock_cc_order = placed(&s.dock_cc_order, from, i));
                    })
            })
            .h(px(40.))
            .pl(px(50.))
            .pr_4()
            .gap_3()
            .items_center()
            .border_t_1()
            .border_color(p.border)
            .child(Icon::new(icon_name).size(icon::MD).text_color(color))
            .child(div().flex_1().min_w_0().text_sm().text_color(color).child(name))
            .child(arrow(SharedString::from(format!("dock-cc-up-{key}")), p, L::ArrowUp, t!("Yukarı taşı"), step(i.checked_sub(1))))
            .child(arrow(SharedString::from(format!("dock-cc-down-{key}")), p, L::ArrowDown, t!("Aşağı taşı"), step(Some(i + 1))))
            .child(switch(SharedString::from(format!("dock-cc-shown-{key}")), p, shown, move |_, cx| {
                if live {
                    settings::update(cx, |s| show(s, key, !shown));
                }
            }))
    });
    v_flex()
        .child(div().pl(px(50.)).pr_4().pb_2().text_xs().text_color(p.text_secondary).child(t.title))
        .children(rows)
        .when(live && !s.dock_cc_order.is_empty(), |d| {
            d.child(
                h_flex().pl(px(50.)).py_2().border_t_1().border_color(p.border).child(
                    div().id("dock-cc-usual").text_sm().text_color(p.accent).cursor_pointer().hover(|s| s.underline()).child(t.usual).on_click(|_, _, cx| settings::update(cx, |s| s.dock_cc_order.clear())),
                ),
            )
        })
}

#[cfg(test)]
mod tests {
    // (not `*`: gpui has a `test` of its own)
    use super::{WINDOWS, all, is_shown, order, placed, show, sort};
    use crate::settings::Settings;

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_button_is_lost_or_doubled() {
        let saved = keys(&["snip", "what-is-this", "wifi", "snip"]);
        let got = order(&saved);
        assert_eq!(&got[..3], ["snip", "wifi", "bluetooth"]);
        assert_eq!(got.len(), all().len());
        assert_eq!(order(&[]), all());
    }

    #[test]
    fn a_row_takes_the_place_it_is_dropped_on() {
        let first = placed(&[], 3, 0);
        assert_eq!(order(&first)[0], all()[3]);
        assert_eq!(placed(&first, 0, 3), keys(&all()));
        assert_eq!(placed(&[], 0, 99), keys(&all()));
    }

    #[test]
    fn the_panel_follows_the_list_only_when_there_is_one() {
        let mut cells = ["network", "wifi", "quick.dark"];
        sort(&[], &mut cells, |k| k);
        assert_eq!(cells, ["network", "wifi", "quick.dark"]);
        sort(&keys(&["quick.dark"]), &mut cells, |k| k);
        assert_eq!(cells, ["quick.dark", "wifi", "network"]);
    }

    #[test]
    fn a_button_comes_back_alone_from_a_row_that_was_hidden_whole() {
        let mut s = Settings { dock_cc_hidden: keys(&["quick"]), ..Default::default() };
        assert!(!is_shown(&s, "quick.dark"));
        show(&mut s, "quick.dark", true);
        assert!(is_shown(&s, "quick.dark") && !is_shown(&s, "quick.cast") && is_shown(&s, "wifi"));
        show(&mut s, "wifi", false);
        assert!(!is_shown(&s, "wifi"));
        assert!(!is_shown(&s, WINDOWS));
        show(&mut s, WINDOWS, true);
        assert!(s.dock_cc_windows_button);
    }
}
