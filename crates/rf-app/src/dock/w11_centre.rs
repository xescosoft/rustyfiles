//! The control centre as Windows 11's quick settings have it, for the W11 style (this fork): a grid of buttons three to a row with their
//! names under them, a slider for the sound and one for the brightness without cards round them, and a foot with the battery and the way
//! to Settings. A list (networks, devices, the mixer) takes the whole panel over the foot, with an arrow back. What the buttons do, what
//! can be hidden and the keyboard are `control_centre`'s own.

use super::*;
use crate::dock::w11_side;

/// A button of the grid, and its symbol.
const BUTTON_H: f32 = 48.;
const GLYPH: f32 = 18.;
const COLUMN_GAP: f32 = 12.;
/// How far the grid and the sliders stand in from the panel's own padding.
pub(super) const INSET: f32 = 12.;
const THUMB: f32 = 20.;

/// Whether the panel is drawn like this: with the W11 style, from the edition that brought it.
pub(super) fn on(cx: &App) -> bool {
    cx.try_global::<crate::settings::Settings>().is_some_and(crate::fork_run::windows_parts)
}

/// What a button of the grid does. A press on a split one's right half opens its list.
#[derive(Clone, Copy)]
enum Press {
    Radio(RadioKind),
    Wired,
    List(Detail),
    Quick(Quick),
}

struct Cell {
    id: (&'static str, usize),
    icon: L,
    name: String,
    /// What its state is, under the pointer.
    tip: String,
    lit: bool,
    press: Press,
    list: Option<Detail>,
}

/// The track, with what is behind the thumb in the accent colour, and Windows' round thumb: `inner_w` as `liquid::slider_parts`' own.
pub(super) fn slider_parts(p: &ThemePalette, inner_w: f32, frac: f32, dragging: bool) -> (AnyElement, AnyElement) {
    let inner_h = crate::liquid::SL_BOX_H - 2. * crate::liquid::SL_BORDER;
    let rest = crate::liquid::SL_REST_W;
    // (the thumb's centre is where a press puts it: `cc_model::slider_fraction_at`)
    let at = rest / 2. + frac.clamp(0., 1.) * (inner_w - rest).max(0.);
    let dot = if dragging { 10. } else { 12. };
    let track = div()
        .absolute()
        .left_0()
        .top(px((inner_h - 4.) / 2.))
        .w(px(inner_w))
        .h(px(4.))
        .rounded_full()
        .bg(p.text_tertiary.opacity(0.7))
        .child(crate::rtl::from_the_left(div()).h_full().w(px(at)).rounded_full().bg(p.accent));
    let thumb = div()
        .absolute()
        .left(px(at - THUMB / 2.))
        .top(px((inner_h - THUMB) / 2.))
        .size(px(THUMB))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(if p.dark { 0x454545 } else { 0xFFFFFF }))
        .border_1()
        .border_color(p.border)
        .child(div().size(px(dot)).rounded_full().bg(p.accent));
    (track.into_any_element(), thumb.into_any_element())
}

impl CcView {
    fn w11_cells(&self, words: Words, cx: &App) -> Vec<Cell> {
        let net = sysstate::network(cx);
        let mut cells = Vec::new();
        for t in self.tiles_now(cx) {
            let list = cc_model::detail_of(t);
            let (id, icon, text, name, press) = match t {
                Tile::Wifi => {
                    let w = self.wifi_now().unwrap_or_default();
                    let text = cc_model::wifi_text(&w, net.as_ref(), words);
                    // (named after the network it is on, as Windows does)
                    let name = w.connected().filter(|_| text.active).map(|n| n.ssid.clone());
                    ("w11-wifi", cc_model::wifi_icon(&w), text, name, Press::Radio(RadioKind::WiFi))
                }
                Tile::Bluetooth => {
                    let b = self.bt_now().unwrap_or_default();
                    let text = cc_model::bluetooth_text(&b, words);
                    let name = (text.active && !b.connected.is_empty()).then(|| text.subtitle.clone());
                    ("w11-bluetooth", cc_model::bluetooth_icon(&b), text, name, Press::Radio(RadioKind::Bluetooth))
                }
                Tile::Network => match self.wired_card() {
                    Some(card) => ("w11-network", L::EthernetPort, cc_model::wired_text(self.wired_ask.unwrap_or(card.enabled), net.as_ref(), words), None, Press::Wired),
                    None => {
                        let n = net.clone().unwrap_or_default();
                        ("w11-network", cc_model::network_icon(network::glyph(&n)), cc_model::network_text(&n, words), None, Press::List(Detail::Network))
                    }
                },
                // (in the foot)
                Tile::Battery => continue,
            };
            let split = !matches!(press, Press::List(_));
            cells.push(Cell { id: (id, 0), icon, tip: format!("{} · {}", text.title, text.subtitle), name: name.unwrap_or(text.title), lit: text.active, press, list: list.filter(|_| split) });
        }
        let state = self.quick_state();
        for q in self.quick_now(cx) {
            cells.push(Cell { id: ("w11-quick", q as usize), icon: q.icon(&state), name: q.name(words).into(), tip: q.tip(&state, words).into(), lit: q.lit(&state), press: Press::Quick(q), list: None });
        }
        cells
    }

    /// How many buttons the grid has now: the layout's rows follow.
    pub(super) fn w11_count(&self, cx: &App) -> usize {
        self.tiles_now(cx).iter().filter(|t| **t != Tile::Battery).count() + self.quick_now(cx).len()
    }

    fn w11_press(&mut self, press: Press, cx: &mut Context<Self>) {
        match press {
            Press::Radio(kind) => self.press_radio(kind, cx),
            Press::Wired => self.press_wired(cx),
            Press::List(d) => self.toggle_detail(d, cx),
            Press::Quick(q) => self.press_quick(q, cx),
        }
    }

    fn w11_cell(&self, cell: Cell, look: &super::Look, cx: &mut Context<Self>) -> Div {
        let (hover, pressed) = (look.pal.hover_fill().hsla(), look.pal.pressed_fill().hsla());
        let color = if cell.lit { look.on_accent } else { look.pal.text().hsla() };
        let ring = if cell.lit { look.on_accent } else { look.accent };
        let half = |id: (&'static str, usize), child: AnyElement, focus: FocusHandle| {
            div()
                .id(id)
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(transparent_black())
                .cursor_pointer()
                .track_focus(&focus)
                .focus_visible(move |s| s.border_color(ring))
                .hover(move |s| s.bg(hover))
                .active(move |s| s.bg(pressed))
                .child(child)
        };
        let (press, tip) = (cell.press, SharedString::from(cell.tip));
        let main = half(cell.id, w11_side::panel_symbol(cell.icon, GLYPH, color), self.stop(cell.id.0, cell.id.1, cx))
            .tooltip(move |_, cx| rf_ui::tooltip::text(tip.clone(), cx))
            .on_click(cx.listener(move |this, _, _, cx| this.w11_press(press, cx)));
        let list = cell.list.map(|d| {
            half((cell.id.0, 1), w11_side::panel_symbol(L::ChevronRight, 12., color), self.stop(cell.id.0, 1, cx))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_detail(d, cx)))
        });
        v_flex()
            .flex_1()
            .min_w_0()
            .h(px(cc_model::GRID_H))
            .child(
                h_flex()
                    .w_full()
                    .h(px(BUTTON_H))
                    .flex_shrink_0()
                    .rounded(px(4.))
                    .overflow_hidden()
                    .border_1()
                    .border_color(if cell.lit { look.accent } else { look.theme.border })
                    .bg(if cell.lit { look.accent } else { look.pal.field_fill().hsla() })
                    .child(main)
                    .children(list.map(|list| h_flex().flex_1().h_full().child(div().w(px(1.)).h_full().bg(color.opacity(0.15))).child(list))),
            )
            .child(div().mt(px(5.)).w_full().max_h(px(30.)).overflow_hidden().text_center().text_xs().line_height(px(15.)).line_clamp(2).text_ellipsis().child(cell.name))
    }

    pub(super) fn w11_grid(&self, look: &super::Look, words: Words, cx: &mut Context<Self>) -> AnyElement {
        let mut cells = self.w11_cells(words, cx).into_iter().peekable();
        let mut grid = v_flex().flex_shrink_0().px(px(INSET)).pt(px(cc_model::GRID_TOP));
        while cells.peek().is_some() {
            let mut row = h_flex().gap(px(COLUMN_GAP));
            for _ in 0..cc_model::GRID_COLS {
                row = row.child(match cells.next() {
                    Some(cell) => self.w11_cell(cell, look, cx),
                    None => div().flex_1().min_w_0(),
                });
            }
            grid = grid.child(row);
        }
        grid.into_any_element()
    }

    /// The arrow back to the panel, before a list's name.
    pub(super) fn w11_back(&self, look: &super::Look, cx: &mut Context<Self>) -> AnyElement {
        let stop = self.stop("w11-back", 0, cx);
        self.round_button("w11-back", L::ArrowLeft, cc_model::HEAD, false, look, (Some(&stop), Some(t!("Geri"))))
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(d) = this.detail_now().filter(|_| this.unfold.opening()) {
                    this.toggle_detail(d, cx);
                }
            }))
            .into_any_element()
    }

    /// The ways from the output devices to the mixer and the microphone, which have no button of their own in this panel.
    pub(super) fn w11_sound_rows(&self, look: &super::Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut rows = vec![self.w11_way("w11-to-mixer", L::AppWindow, t!("Uygulama sesleri"), Detail::Mixer, look, cx)];
        if self.sound_sides(cx).contains(&1) {
            rows.push(self.w11_way("w11-to-mic", L::Mic, t!("Giriş aygıtları"), Detail::Inputs, look, cx));
        }
        rows
    }

    fn w11_way(&self, id: &'static str, icon: L, text: &'static str, to: Detail, look: &super::Look, cx: &mut Context<Self>) -> AnyElement {
        let go: RowClick = Rc::new(move |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| this.toggle_detail(to, cx));
        self.detail_row((id, 0), Some(icon), text.to_string(), None, Some(L::ChevronRight), look, Some(go), cx)
    }

    /// The microphone's level, over its devices.
    pub(super) fn w11_mic_row(&self, look: &super::Look, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mic = self.mic.clone().filter(|m| m.available)?;
        let stop = self.stop("w11-mic-mute", 0, cx);
        let tip = if mic.muted { t!("Mikrofonu aç") } else { t!("Mikrofonu kapat") };
        let mute = self
            .round_button("w11-mic-mute", if mic.muted { L::MicOff } else { L::Mic }, cc_model::HEAD, false, look, (Some(&stop), Some(tip)))
            .on_click(cx.listener(|this, _, _, _| {
                let muted = this.mic.as_ref().is_some_and(|a| a.muted);
                let want = cc_model::mute_target(muted, this.mic_mute_ask.map(|(v, at)| (v, at.elapsed().as_millis() as u64)));
                this.mic_mute_ask = Some((want, Instant::now()));
                audio::set_input_muted(want);
            }));
        let level = audio::volume_to_slider(self.mic_drag.unwrap_or(mic.volume));
        let width = cc_model::WIDTH - 2. * (cc_model::PAD + cc_model::DETAIL_PAD + INSET) - cc_model::HEAD - cc_model::ROW_GAP;
        Some(h_flex().h(px(40.)).flex_shrink_0().px(px(8.)).gap(px(cc_model::ROW_GAP)).items_center().child(mute).child(self.slider_of(SL_MIC, level, width, look, cx)).into_any_element())
    }

    /// The foot, to the panel's edges: the battery at the left, the panel's own buttons at the right.
    pub(super) fn w11_foot(&self, buttons: Div, look: &super::Look, words: Words, cx: &mut Context<Self>) -> AnyElement {
        let battery = self.battery.filter(|_| self.tiles_now(cx).contains(&Tile::Battery)).map(|b| {
            let text = cc_model::battery_text(&b, words).subtitle;
            let level = b.percent.map_or_else(|| text.clone(), words.pct);
            let (stop, ring, hover) = (self.stop("w11-battery", 0, cx), look.accent, look.pal.hover_fill().hsla());
            let tip = SharedString::from(text);
            h_flex()
                .id("w11-battery")
                .h(px(32.))
                .px(px(8.))
                .gap(px(8.))
                .items_center()
                .rounded(px(4.))
                .border_1()
                .border_color(transparent_black())
                .cursor_pointer()
                .track_focus(&stop)
                .focus_visible(move |s| s.border_color(ring))
                .hover(move |s| s.bg(hover))
                .tooltip(move |_, cx| rf_ui::tooltip::text(tip.clone(), cx))
                .on_click(cx.listener(|this, _, _, cx| this.open_settings("ms-settings:powersleep", cx)))
                .child(Icon::new(cc_model::battery_icon(&b)).size(px(18.)).text_color(look.pal.text().hsla()))
                .child(div().text_xs().child(level))
        });
        h_flex()
            .h(px(cc_model::BOTTOM_H + cc_model::PAD))
            .mx(px(-cc_model::PAD))
            .mb(px(-cc_model::PAD))
            .px(px(cc_model::PAD))
            .flex_shrink_0()
            .items_center()
            .border_t_1()
            .border_color(look.theme.divider)
            .bg(hsla(0., 0., 0., if look.theme.dark { 0.16 } else { 0.04 }))
            .children(battery)
            .child(div().flex_1())
            .child(buttons)
            .into_any_element()
    }
}
