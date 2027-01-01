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
/// The button at the end of the sound's line.
const DEVICES_W: f32 = 36.;
pub(super) const PAGE_HEAD: f32 = 48.;
const PAGE_FOOT: f32 = 48.;

/// Whether the panel is drawn like this: with the W11 style, from the edition that brought it.
pub(super) fn on(cx: &App) -> bool {
    cx.try_global::<crate::settings::Settings>().is_some_and(crate::fork_run::windows_parts)
}

const PER_PAGE: usize = cc_model::GRID_COLS * cc_model::GRID_ROWS;

fn pages(cells: usize) -> usize {
    cells.div_ceil(PER_PAGE).max(1)
}

/// What a button of the grid does. A press on a split one's right half opens its list.
#[derive(Clone, Copy)]
enum Press {
    Radio(RadioKind),
    List(Detail),
    Quick(Quick),
    /// The panel's own, which Windows' foot has no room for: a picture of the screen, what the panel shows, and Windows' panel.
    Snip,
    Edit,
    Windows,
}

impl Press {
    /// Its name in the user's order.
    fn key(self) -> &'static str {
        match self {
            Press::Radio(RadioKind::WiFi) => "wifi",
            Press::Radio(_) => "bluetooth",
            Press::List(_) => cc_order::NETWORK,
            Press::Quick(q) => q.key(),
            Press::Snip => cc_order::SNIP,
            Press::Edit => cc_order::EDIT,
            Press::Windows => cc_order::WINDOWS,
        }
    }
}

struct Cell {
    id: (&'static str, usize),
    icon: L,
    name: String,
    /// What its state is, under the pointer.
    tip: String,
    lit: bool,
    press: Press,
    way: Option<Way>,
    list: Option<Detail>,
}

/// A page of Windows' Settings a right click leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Wifi,
    Bluetooth,
    Ethernet,
    Network,
    Colors,
    Power,
    NightLight,
    Focus,
    Airplane,
    Display,
    Sound,
}

impl Way {
    fn of(press: Press) -> Option<Way> {
        Some(match press {
            Press::Radio(RadioKind::WiFi) => Way::Wifi,
            Press::Radio(RadioKind::Bluetooth) => Way::Bluetooth,
            Press::List(_) => Way::Network,
            Press::Quick(Quick::Dark) => Way::Colors,
            Press::Quick(Quick::Awake | Quick::Power) => Way::Power,
            Press::Quick(Quick::NightLight) => Way::NightLight,
            Press::Quick(Quick::Focus) => Way::Focus,
            Press::Quick(Quick::Airplane) => Way::Airplane,
            Press::Quick(Quick::Project | Quick::Cast) => Way::Display,
            Press::Snip | Press::Edit | Press::Windows => return None,
        })
    }

    fn uri(self) -> &'static str {
        match self {
            Way::Wifi => "ms-settings:network-wifi",
            Way::Bluetooth => "ms-settings:bluetooth",
            Way::Ethernet => "ms-settings:network-ethernet",
            Way::Network => "ms-settings:network",
            Way::Colors => "ms-settings:colors",
            Way::Power => "ms-settings:powersleep",
            Way::NightLight => "ms-settings:nightlight",
            Way::Focus => Quick::Focus.page().unwrap_or("ms-settings:notifications"),
            Way::Airplane => "ms-settings:network-airplanemode",
            Way::Display => "ms-settings:display",
            Way::Sound => "ms-settings:sound",
        }
    }

    fn name(self) -> &'static str {
        let [ca, es, en] = match self {
            Way::Wifi => ["Configuració de Wi-Fi", "Configuración de Wi-Fi", "Wi-Fi settings"],
            Way::Bluetooth => ["Configuració de Bluetooth", "Configuración de Bluetooth", "Bluetooth settings"],
            Way::Ethernet => ["Configuració d'Ethernet", "Configuración de Ethernet", "Ethernet settings"],
            Way::Network => ["Configuració de xarxa", "Configuración de red", "Network settings"],
            Way::Colors => ["Configuració de colors", "Configuración de colores", "Color settings"],
            Way::Power => ["Configuració d'energia", "Configuración de energía", "Power settings"],
            Way::NightLight => ["Configuració de llum nocturna", "Configuración de luz nocturna", "Night light settings"],
            Way::Focus => ["Configuració de notificacions", "Configuración de notificaciones", "Notification settings"],
            Way::Airplane => ["Configuració de mode avió", "Configuración de modo avión", "Airplane mode settings"],
            Way::Display => ["Configuració de pantalla", "Configuración de pantalla", "Display settings"],
            Way::Sound => ["Configuració de so", "Configuración de sonido", "Sound settings"],
        };
        match crate::i18n::active().code() {
            "ca" => ca,
            "es-ES" | "es-419" => es,
            _ => en,
        }
    }
}

/// The menu of a right click: one row, where the pointer was.
pub(super) struct PageMenu {
    way: Way,
    at: Point<Pixels>,
}

const MENU_W: f32 = 240.;
const MENU_H: f32 = 42.;

/// A right click that opens the way to `way`.
pub(super) fn asks(way: Way, cx: &mut Context<CcView>) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
        this.page_menu = Some(PageMenu { way, at: ev.position });
        cx.stop_propagation();
        cx.notify();
    })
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
        let (mut cells, mut last) = (Vec::new(), None);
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
                    let name = (text.active && !b.connected.is_empty()).then(|| match b.connected.len() {
                        1 => text.subtitle.clone(),
                        // (Windows counts them)
                        n => format!("{} ({n})", t!("Bağlı")),
                    });
                    ("w11-bluetooth", cc_model::bluetooth_icon(&b), text, name, Press::Radio(RadioKind::Bluetooth))
                }
                Tile::Network => match self.wired_card() {
                    // (Windows has no switch for the wired card here: a press shows the network, and it stands after all the others)
                    Some(card) => {
                        let text = cc_model::wired_text(card.enabled, net.as_ref(), words);
                        last = Some(Cell { id: ("w11-network", 0), icon: L::EthernetPort, tip: format!("{} · {}", text.title, text.subtitle), name: text.title, lit: text.active, press: Press::List(Detail::Network), way: Some(Way::Ethernet), list: None });
                        continue;
                    }
                    None => {
                        let n = net.clone().unwrap_or_default();
                        ("w11-network", cc_model::network_icon(network::glyph(&n)), cc_model::network_text(&n, words), None, Press::List(Detail::Network))
                    }
                },
                // (in the foot)
                Tile::Battery => continue,
            };
            let split = !matches!(press, Press::List(_));
            cells.push(Cell { id: (id, 0), icon, tip: format!("{} · {}", text.title, text.subtitle), name: name.unwrap_or(text.title), lit: text.active, press, way: Way::of(press), list: list.filter(|_| split) });
        }
        let state = self.quick_state();
        for q in self.quick_now(cx) {
            cells.push(Cell { id: ("w11-quick", q as usize), icon: q.icon(&state), name: q.name(words).into(), tip: q.tip(&state, words).into(), lit: q.lit(&state), press: Press::Quick(q), way: Way::of(Press::Quick(q)), list: None });
        }
        if !hidden(cc_order::SNIP, cx) {
            cells.push(Cell { id: ("w11-snip", 0), icon: L::Scissors, name: t!("Ekran alıntısı").into(), tip: t!("Ekran alıntısı").into(), lit: false, press: Press::Snip, way: None, list: None });
        }
        if !hidden(cc_order::EDIT, cx) {
            cells.push(Cell { id: ("w11-edit", 0), icon: L::SlidersHorizontal, name: t!("Paneli düzenle").into(), tip: t!("Paneli düzenle").into(), lit: false, press: Press::Edit, way: None, list: None });
        }
        if self.w11_windows(cx) {
            cells.push(Cell { id: ("w11-windows", 0), icon: L::PanelRight, name: t!("Windows hızlı ayarları").into(), tip: t!("Windows hızlı ayarları").into(), lit: false, press: Press::Windows, way: None, list: None });
        }
        cells.extend(last);
        cc_order::sort(&button_order(cx), &mut cells, |c| c.press.key());
        cells
    }

    /// The row of a right click, over everything: a press beside it only closes it.
    pub(super) fn w11_page_menu(&self, look: &super::Look, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let menu = self.page_menu.as_ref()?;
        let (way, room, hover) = (menu.way, window.viewport_size(), look.pal.hover_fill().hsla());
        let left = f32::from(menu.at.x).min(f32::from(room.width) - MENU_W - 8.).max(8.);
        let top = f32::from(menu.at.y).min(f32::from(room.height) - MENU_H - 8.).max(8.);
        let away = |this: &mut Self, _: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>| {
            this.page_menu = None;
            cx.stop_propagation();
            cx.notify();
        };
        let row = h_flex()
            .id("w11-page-menu-row")
            .h_full()
            .px(px(10.))
            .gap(px(10.))
            .items_center()
            .rounded(px(4.))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.page_menu = None;
                this.open_settings(way.uri(), cx);
            }))
            .child(w11_side::panel_symbol(L::Settings, 16., look.pal.text().hsla()))
            .child(div().flex_1().min_w_0().truncate().child(way.name()));
        let card = div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(MENU_W))
            .h(px(MENU_H))
            .p(px(4.))
            .rounded(px(8.))
            .border_1()
            .border_color(look.theme.border)
            .bg(look.theme.card_bg.opacity(1.))
            .shadow_lg()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(row);
        let all = div().absolute().inset_0().occlude().on_mouse_down(MouseButton::Left, cx.listener(away)).on_mouse_down(MouseButton::Right, cx.listener(away)).child(card);
        Some(all.into_any_element())
    }

    fn w11_windows(&self, cx: &App) -> bool {
        self.windows_shell && cx.try_global::<crate::settings::Settings>().is_some_and(|s| s.dock_cc_windows_button)
    }

    /// How many buttons the grid has now: the layout's rows follow.
    pub(super) fn w11_count(&self, cx: &App) -> usize {
        self.tiles_now(cx).iter().filter(|t| **t != Tile::Battery).count() + self.quick_now(cx).len() + [cc_order::SNIP, cc_order::EDIT].iter().filter(|k| !hidden(k, cx)).count() + usize::from(self.w11_windows(cx))
    }

    fn w11_press(&mut self, press: Press, cx: &mut Context<Self>) {
        match press {
            Press::Radio(kind) => self.press_radio(kind, cx),
            Press::List(d) => self.toggle_detail(d, cx),
            Press::Quick(q) => self.press_quick(q, cx),
            Press::Snip => self.start_snip(cx),
            Press::Edit => self.open_edit(cx),
            Press::Windows => self.open_windows_panel(cx),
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
            .when_some(cell.way, |d, way| d.on_mouse_down(MouseButton::Right, asks(way, cx)))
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
            .child(div().mt(px(8.)).w_full().max_h(px(32.)).overflow_hidden().text_center().text_xs().line_height(px(16.)).line_clamp(2).text_ellipsis().child(cell.name))
    }

    pub(super) fn w11_grid(&self, look: &super::Look, words: Words, cx: &mut Context<Self>) -> AnyElement {
        let cells = self.w11_cells(words, cx);
        let pages = pages(cells.len());
        let page = self.grid_page.min(pages - 1);
        let mut cells = cells.into_iter().skip(page * PER_PAGE).take(PER_PAGE).peekable();
        // (every page as high as the first)
        let rows = if pages > 1 { cc_model::GRID_ROWS } else { cells.len().div_ceil(cc_model::GRID_COLS) };
        let mut grid = v_flex().relative().flex_shrink_0().h(px(cc_model::section_height(&Section::Grid(rows)))).px(px(INSET)).pt(px(cc_model::GRID_TOP));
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
        grid = grid.child(div().absolute().left(px(-cc_model::PAD)).right(px(-cc_model::PAD)).bottom(px(7.)).h(px(1.)).bg(look.theme.divider));
        if pages > 1 {
            grid = grid.child(self.w11_dots(page, pages, look, cx)).on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                let y = f32::from(ev.delta.pixel_delta(px(20.)).y);
                if y.abs() >= 1. {
                    this.w11_turn(if y < 0. { 1 } else { -1 }, cx);
                }
                cx.stop_propagation();
            }));
        }
        grid.into_any_element()
    }

    fn w11_turn(&mut self, by: isize, cx: &mut Context<Self>) {
        let last = pages(self.w11_count(cx)) - 1;
        let to = self.grid_page.min(last).saturating_add_signed(by).min(last);
        if to != self.grid_page {
            self.grid_page = to;
            cx.notify();
        }
    }

    /// The pages at the grid's right edge: a dot each, the one that is seen bigger, and an arrow to where there is more.
    fn w11_dots(&self, page: usize, pages: usize, look: &super::Look, cx: &mut Context<Self>) -> AnyElement {
        let (color, ring) = (look.pal.text_secondary().hsla(), look.accent);
        let arrow = |id: &'static str, icon: L, by: isize, there: bool, cx: &mut Context<Self>| {
            let slot = div().id(id).w(px(14.)).h(px(12.)).flex().items_center().justify_center();
            if !there {
                return slot;
            }
            let stop = self.stop(id, 0, cx);
            slot.rounded(px(3.))
                .border_1()
                .border_color(transparent_black())
                .cursor_pointer()
                .track_focus(&stop)
                .focus_visible(move |s| s.border_color(ring))
                .on_click(cx.listener(move |this, _, _, cx| this.w11_turn(by, cx)))
                .child(w11_side::panel_symbol(icon, 8., color))
        };
        v_flex()
            .absolute()
            .right(px(-9.))
            .top_0()
            .bottom_0()
            .items_center()
            .justify_center()
            .child(arrow("w11-page-up", L::ChevronUp, -1, page > 0, cx))
            .children((0..pages).map(|p| {
                div()
                    .id(("w11-page", p))
                    .size(px(14.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.grid_page = p;
                        cx.notify();
                    }))
                    .child(div().size(px(if p == page { 6. } else { 4. })).rounded_full().bg(color))
            }))
            .child(arrow("w11-page-down", L::ChevronDown, 1, page + 1 < pages, cx))
            .into_any_element()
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
        let width = cc_model::WIDTH - 2. * (5. + 8.) - cc_model::HEAD - cc_model::ROW_GAP;
        Some(h_flex().h(px(40.)).flex_shrink_0().px(px(8.)).gap(px(cc_model::ROW_GAP)).items_center().child(mute).child(self.slider_of(SL_MIC, level, width, look, cx)).into_any_element())
    }

    /// The way to the sound's devices: the mixer's picture and an arrow, as one button.
    pub(super) fn w11_devices(&self, detail: Detail, tip: &'static str, look: &super::Look, cx: &mut Context<Self>) -> AnyElement {
        let (text, hover, ring, stop) = (look.pal.text().hsla(), look.pal.hover_fill().hsla(), look.accent, self.stop("cc-devices", 0, cx));
        h_flex()
            .id("cc-devices")
            .w(px(DEVICES_W))
            .h(px(32.))
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .rounded(px(4.))
            .border_1()
            .border_color(transparent_black())
            .cursor_pointer()
            .track_focus(&stop)
            .focus_visible(move |s| s.border_color(ring))
            .hover(move |s| s.bg(hover))
            .tooltip(move |_, cx| rf_ui::tooltip::text(tip, cx))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_detail(detail, cx)))
            .child(div().text_color(text).child(crate::icons::windows_theme_glyph(mixer_glyph(), px(16.))))
            .child(w11_side::panel_symbol(L::ChevronRight, 10., text))
            .into_any_element()
    }

    /// The foot, to the panel's edges: the battery at the left, the way to Settings at the right.
    pub(super) fn w11_foot(&self, look: &super::Look, words: Words, cx: &mut Context<Self>) -> AnyElement {
        let battery = self.battery.filter(|_| self.tiles_now(cx).contains(&Tile::Battery)).map(|b| {
            let text = cc_model::battery_text(&b, words).subtitle;
            let level = b.percent.map_or_else(|| text.clone(), words.pct);
            let (stop, ring, hover) = (self.stop("w11-battery", 0, cx), look.accent, look.pal.hover_fill().hsla());
            let tip = SharedString::from(text);
            h_flex()
                .id("w11-battery")
                .h(px(32.))
                .px(px(8.))
                .gap(px(5.))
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
                .on_mouse_down(MouseButton::Right, asks(Way::Power, cx))
                .child(crate::dock::w11_battery::symbol(&b, look.pal.text().hsla(), 1.))
                .child(div().text_xs().child(level))
        });
        let stop = self.stop("cc-gear", 0, cx);
        let gear = self
            .round_button("cc-gear", L::Settings, 32., false, look, (Some(&stop), Some(t!("Ayarlar"))))
            .on_click(cx.listener(|this, _, _, cx| this.open_settings("ms-settings:", cx)));
        self.foot(look)
            .h(px(cc_model::BOTTOM_H + cc_model::PAD))
            .mx(px(-cc_model::PAD))
            .mb(px(-cc_model::PAD))
            .children(battery)
            .child(div().flex_1())
            .child(gear)
            .into_any_element()
    }

    fn foot(&self, look: &super::Look) -> Div {
        h_flex()
            .px(px(cc_model::PAD + 4.))
            .flex_shrink_0()
            .items_center()
            .border_t_1()
            .border_color(look.theme.divider)
            .bg(hsla(0., 0., 0., if look.theme.dark { 0.16 } else { 0.04 }))
    }

    /// A list as a page of its own over the whole panel: its head, its rows, and a foot with the way to Windows' own page.
    pub(super) fn w11_page(&self, kind: Detail, height: f32, panel_width: f32, look: &super::Look, words: Words, cx: &mut Context<Self>) -> AnyElement {
        let (head, rows) = match kind {
            Detail::Outputs => self.detail_outputs(look, cx),
            Detail::Inputs => self.detail_inputs(look, cx),
            Detail::Mixer => self.detail_mixer(panel_width, look, cx),
            Detail::Wifi => self.detail_wifi(look, cx),
            Detail::Bluetooth => self.detail_bluetooth(look, words, cx),
            Detail::Network => self.detail_network(look, words, cx),
        };
        let t = texts();
        let (more, uri) = match kind {
            Detail::Wifi => (t.wifi, "ms-settings:network-wifi"),
            Detail::Bluetooth => (t.bluetooth, "ms-settings:bluetooth"),
            Detail::Network => (t.network, "ms-settings:network"),
            Detail::Outputs | Detail::Inputs => (t.sound, "ms-settings:sound"),
            Detail::Mixer => (t.sound, "ms-settings:apps-volume"),
        };
        let (stop, ring, hover) = (self.stop("w11-more", 0, cx), look.accent, look.pal.hover_fill().hsla());
        let link = div()
            .id("w11-more")
            .px(px(4.))
            .py(px(6.))
            .rounded(px(4.))
            .border_1()
            .border_color(transparent_black())
            .cursor_pointer()
            .text_xs()
            .track_focus(&stop)
            .focus_visible(move |s| s.border_color(ring))
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, _, _, cx| this.open_settings(uri, cx)))
            .child(more);
        let scan = (kind == Detail::Wifi).then(|| {
            let stop = self.stop("cc-wifi-rescan", 0, cx);
            self.round_button("cc-wifi-rescan", L::RotateCw, 32., false, look, (Some(&stop), Some(t!("Ağları yeniden ara")))).on_click(cx.listener(|this, _, _, cx| {
                if let Some(live) = &this.live {
                    live.wifi.scan();
                }
                cx.notify();
            }))
        });
        v_flex()
            .h(px(height))
            .overflow_hidden()
            .child(head)
            .child(v_flex().id(("cc-detail", kind as usize)).flex_1().min_h_0().px(px(5.)).overflow_y_scroll().children(rows))
            .child(self.foot(look).h(px(PAGE_FOOT)).child(link).child(div().flex_1()).children(scan))
            .into_any_element()
    }

    /// Windows 11's switch: a dark knob on the accent colour, and only its outline while it is off.
    pub(super) fn w11_switch(&self, kind: RadioKind, power: RadioPower, look: &super::Look, cx: &mut Context<Self>) -> AnyElement {
        let (on, disabled) = (power == RadioPower::On, power == RadioPower::Disabled);
        let (secondary, ring) = (look.pal.text_secondary().hsla(), look.pal.text().hsla());
        let stop = self.stop("w11-switch", kind as usize, cx);
        let track = h_flex()
            .id(("w11-switch", kind as usize))
            .w(px(40.))
            .h(px(20.))
            .flex_shrink_0()
            .items_center()
            .px(px(3.))
            .rounded_full()
            .border_1()
            .map(|d| if on { d.justify_end().bg(look.accent).border_color(look.accent) } else { d.border_color(secondary) })
            .child(div().size(px(12.)).rounded_full().bg(if on { look.on_accent } else { secondary }));
        if disabled {
            return track.opacity(0.5).into_any_element();
        }
        track
            .cursor_pointer()
            .track_focus(&stop)
            .focus_visible(move |s| s.border_color(ring))
            .on_click(cx.listener(move |this, _, _, cx| this.press_radio(kind, cx)))
            .into_any_element()
    }

    /// A row of a page: a big picture, a name with its state under it, and what stands at the right.
    #[allow(clippy::too_many_arguments)]
    fn w11_row(&self, id: (&'static str, usize), height: f32, picture: AnyElement, name: String, state: Option<String>, right: Option<AnyElement>, look: &super::Look, click: Option<RowClick>, cx: &mut Context<Self>) -> AnyElement {
        let (hover, pressed, ring, secondary) = (look.pal.hover_fill().hsla(), look.pal.pressed_fill().hsla(), look.accent, look.pal.text_secondary().hsla());
        let row = h_flex()
            .id(id)
            .h(px(height))
            .flex_shrink_0()
            .px(px(12.))
            .gap(px(12.))
            .items_center()
            .rounded(px(4.))
            .border_1()
            .border_color(transparent_black())
            .child(div().w(px(26.)).flex_shrink_0().flex().justify_center().child(picture))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_sm().line_height(px(19.)).truncate().child(name))
                    .children(state.map(|s| div().text_xs().line_height(px(16.)).text_color(secondary).truncate().child(s))),
            )
            .children(right);
        let Some(click) = click else { return row.into_any_element() };
        let stop = self.stop(id.0, id.1, cx);
        row.cursor_pointer()
            .track_focus(&stop)
            .focus_visible(move |s| s.border_color(ring))
            .hover(move |s| s.bg(hover))
            .active(move |s| s.bg(pressed))
            .on_click(cx.listener(move |this, _, window, cx| click(this, window, cx)))
            .into_any_element()
    }

    /// A network: its strength over the full signal, faint, with a lock on it when it wants a password.
    pub(super) fn w11_network(&self, i: usize, n: &rf_win::sysstatus::wifi::Network, note: Option<&'static str>, look: &super::Look, click: RowClick, cx: &mut Context<Self>) -> AnyElement {
        let text = look.pal.text().hsla();
        let picture = div()
            .relative()
            .size(px(26.))
            .child(div().absolute().inset_0().opacity(0.3).child(w11_side::panel_symbol(L::Wifi, 24., text)))
            .child(div().absolute().inset_0().child(w11_side::panel_symbol(cc_model::signal_icon(n.bars), 24., text)))
            .when(n.secured, |d| {
                d.child(
                    div()
                        .absolute()
                        .right(px(-1.))
                        .bottom(px(-1.))
                        .size(px(13.))
                        .rounded(px(3.))
                        .bg(look.theme.card_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(text)
                        .child(crate::icons::windows_theme_glyph("\u{E72E}", px(11.))),
                )
            });
        self.w11_row(("cc-wifi-net", i), 57., picture.into_any_element(), n.ssid.clone(), note.map(str::to_string), None, look, Some(click), cx)
    }

    pub(super) fn w11_devices_title(&self) -> AnyElement {
        div().h(px(36.)).flex_shrink_0().px(px(12.)).flex().items_center().text_sm().font_weight(FontWeight::SEMIBOLD).child(texts().devices).into_any_element()
    }

    /// A paired device: what it is, whether it is connected, and the battery of one that tells it.
    pub(super) fn w11_device(&self, i: usize, d: &rf_win::sysstatus::bluetooth::Device, state: Option<&'static str>, look: &super::Look, click: Option<RowClick>, cx: &mut Context<Self>) -> AnyElement {
        use rf_win::sysstatus::power::BatterySnapshot;
        let text = look.pal.text().hsla();
        let picture = div().text_color(text).child(crate::icons::windows_theme_glyph(device_glyph(d.kind, d.audio), px(18.))).into_any_element();
        let battery = d.battery.filter(|_| d.connected).map(|level| {
            let b = BatterySnapshot { present: true, percent: Some(level), ..Default::default() };
            h_flex()
                .gap(px(4.))
                .items_center()
                .flex_shrink_0()
                .child(div().text_xs().child((Words::current().pct)(level)))
                .child(crate::dock::w11_battery::symbol(&b, text, 0.85))
                .into_any_element()
        });
        self.w11_row(("cc-bt-device", i), 60., picture, d.name.clone(), Some(state.unwrap_or(texts().away).to_string()), battery, look, click, cx)
    }
}

/// The picture of a kind of device in the icon font of the user's own Windows.
fn device_glyph(kind: rf_win::sysstatus::bluetooth::Kind, audio: bool) -> &'static str {
    use rf_win::sysstatus::bluetooth::Kind;
    match kind {
        Kind::Mouse => "\u{E962}",
        Kind::Keyboard => "\u{E92E}",
        Kind::Phone => "\u{E8EA}",
        Kind::Computer => "\u{E7F8}",
        Kind::Speaker => "\u{E7F5}",
        Kind::Gamepad => "\u{E7FC}",
        Kind::Watch => "\u{E702}",
        Kind::Headset => "\u{E95B}",
        Kind::Other if audio => "\u{E95B}",
        Kind::Other => "\u{E702}",
    }
}

/// Windows 11's mixer with its speaker; Windows 10's font has only the bars.
fn mixer_glyph() -> &'static str {
    if rf_win::osver::build() >= 22000 { "\u{F4C3}" } else { "\u{E9E9}" }
}

/// The room of an item of the sound's line and of its slider, `inner` being the line's: up to the way to the devices.
pub(super) fn line_widths(inner: f32) -> (f32, f32) {
    let open = (inner - DEVICES_W - cc_model::ROW_GAP).max(0.);
    (open, (open - cc_model::HEAD - cc_model::ROW_GAP).max(0.))
}

struct Texts {
    wifi: &'static str,
    bluetooth: &'static str,
    network: &'static str,
    sound: &'static str,
    devices: &'static str,
    away: &'static str,
}

/// (the languages of our users, as `fork_run`'s: the original's table is its author's)
fn texts() -> &'static Texts {
    const CA: Texts = Texts {
        wifi: "Més opcions de configuració de Wi-Fi",
        bluetooth: "Més opcions de configuració de Bluetooth",
        network: "Més opcions de configuració de xarxa",
        sound: "Més opcions de configuració de so",
        devices: "Els vostres dispositius",
        away: "No connectat",
    };
    const ES: Texts = Texts {
        wifi: "Más opciones de configuración de Wi-Fi",
        bluetooth: "Más opciones de configuración de Bluetooth",
        network: "Más opciones de configuración de red",
        sound: "Más opciones de configuración de sonido",
        devices: "Sus dispositivos",
        away: "No conectado",
    };
    const EN: Texts = Texts {
        wifi: "More Wi-Fi settings",
        bluetooth: "More Bluetooth settings",
        network: "More network settings",
        sound: "More sound settings",
        devices: "Your devices",
        away: "Not connected",
    };
    match crate::i18n::active().code() {
        "ca" => &CA,
        "es-ES" | "es-419" => &ES,
        _ => &EN,
    }
}

#[cfg(test)]
mod tests {
    use super::{Press, Quick, RadioKind, Way, pages};

    #[test]
    fn a_right_click_leads_to_the_page_of_what_was_clicked() {
        assert_eq!(Way::of(Press::Radio(RadioKind::WiFi)).map(Way::uri), Some("ms-settings:network-wifi"));
        assert_eq!(Way::of(Press::Radio(RadioKind::Bluetooth)).map(Way::uri), Some("ms-settings:bluetooth"));
        assert!(Quick::ALL.iter().all(|q| Way::of(Press::Quick(*q)).is_some()));
        assert_eq!(Way::of(Press::Snip), None);
    }

    #[test]
    fn six_buttons_to_a_page_and_one_page_at_least() {
        assert_eq!([0, 6, 7, 12, 13].map(pages), [1, 1, 2, 2, 3]);
    }
}
