//! The window where another program opens or saves a file, in our styles. The W11 one draws it as Windows 11 does: the window's title in
//! place of the tabs, "Organize" and "New folder" over the list, and at the foot the name, the type and the buttons, each on its row with
//! its word before it. The Xescosoft one keeps the original's window and takes that foot. What the window does is the original's own.

use super::*;
use crate::fluent_menu::{self, Item, Menu, MenuIcon};

pub(crate) fn windows_dialog() -> bool {
    crate::settings::w11_look()
}

/// Whether the foot has its words before its boxes.
pub(crate) fn worded(cx: &App) -> bool {
    windows_dialog() || cx.global::<crate::settings::Settings>().xescosoft_look
}

fn organize() -> &'static str {
    match crate::i18n::active().code() {
        "ca" => "Organitza",
        "es-ES" | "es-419" => "Organizar",
        _ => "Organize",
    }
}

fn type_word() -> &'static str {
    match crate::i18n::active().code() {
        "ca" => "Tipus:",
        "es-ES" | "es-419" => "Tipo:",
        _ => "Type:",
    }
}

/// The room of the words, less of it in a narrow window.
fn word_width(strip_w: f32) -> f32 {
    if strip_w < 560. { 84. } else { 128. }
}

/// The foot's parts, made by `picker::footer`.
pub(crate) struct Foot {
    pub name_word: SharedString,
    pub name: AnyElement,
    pub kind: Option<AnyElement>,
    /// The type has a row of its own (saving); else it stands beside the name (opening), as in Windows.
    pub saving: bool,
    pub tools: Vec<AnyElement>,
    pub buttons: [AnyElement; 2],
}

pub(crate) fn foot(parts: Foot, p: &Palette, strip_w: f32) -> AnyElement {
    let row = || h_flex().w_full().gap_2().items_center();
    let word = |text: SharedString| div().w(px(word_width(strip_w))).flex_shrink_0().text_sm().text_right().truncate().child(text);
    let (own, beside) = if parts.saving { (parts.kind, None) } else { (None, parts.kind) };
    v_flex()
        .w_full()
        .flex_shrink_0()
        .px_4()
        .py_3()
        .gap_2()
        .border_t_1()
        .border_color(p.divider)
        .bg(p.bar_bg)
        .child(row().child(word(parts.name_word)).child(div().flex_1().min_w_0().child(parts.name)).children(beside))
        .children(own.map(|kind| row().child(word(type_word().into())).child(div().flex_1().min_w_0().child(kind))))
        .child(row().pt_1().children(parts.tools).child(div().flex_1()).children(parts.buttons))
        .into_any_element()
}

impl Workspace {
    /// The foot under the sidebar and the list. It stands outside the list's part of the window, whose keys work in the name box too: here
    /// are those that count while the box has the keyboard.
    pub(super) fn wide_foot(foot: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        use rustyfiles_dialog::proto::Mode;
        div()
            .w_full()
            .flex_shrink_0()
            .child(foot)
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                let Some(s) = this.picker() else { return };
                let (k, m) = (&ev.keystroke, &ev.keystroke.modifiers);
                let in_name = s.name.read(cx).focus_handle(cx).is_focused(window);
                if in_name && crate::picker::suggest_key(&s, ev, window, cx) {
                    cx.stop_propagation();
                } else if in_name && k.key == "escape" && !m.modified() {
                    cx.stop_propagation();
                    crate::picker::cancel(this, window);
                } else if m.alt && !m.control && !m.shift && matches!((k.key.as_str(), s.req.mode), ("s", Mode::Save | Mode::Folder) | ("o", Mode::Open | Mode::Folder)) {
                    cx.stop_propagation();
                    crate::picker::accept(this, window, cx);
                }
            }))
            .into_any_element()
    }

    /// The window's title in place of its one tab. With more tabs (Ctrl+T works here too) they are shown as ever.
    pub(super) fn picker_title(&self) -> Option<Div> {
        let session = self.picker.as_ref().filter(|_| windows_dialog() && self.tabs.len() == 1)?;
        Some(h_flex().h_full().flex_1().min_w_0().px_2().items_center().text_sm().child(div().truncate().child(crate::picker::dialog_title(&session.req))))
    }

    /// The bar over the list, as Windows' own dialog has it: the rest of the commands wait under "Organize".
    pub(super) fn render_picker_bar(&mut self, p: &Palette, windows_theme: bool, cx: &mut Context<Self>) -> AnyElement {
        let p = *p;
        let in_folder = self.active_tab().read(cx).location().path().is_some();
        let picture = |icon: L| match crate::icons::windows_theme_icon_glyph(icon) {
            Some(glyph) => crate::icons::windows_theme_glyph(glyph, px(16.)),
            None => Icon::new(icon).size(px(16.)).into_any_element(),
        };
        let button = |id: &'static str, name: &'static str, enabled: bool| {
            h_flex()
                .id(id)
                .relative()
                .role(Role::Button)
                .aria_label(name)
                .h(px(theme::command_button_px()))
                .px_3()
                .gap_1p5()
                .flex_shrink_0()
                .items_center()
                .rounded(theme::RADIUS_SM)
                .text_sm()
                .text_color(if enabled { p.text } else { p.text_tertiary })
                .when(enabled, |d| d.hover(|s| s.bg(p.hover)).active(|s| s.bg(p.pressed)))
        };
        // (a menu opens under its button's left edge: a click carries no bounds)
        let spots = [(); 2].map(|_| std::rc::Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default())));
        let place = |spot: &std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>| {
            let spot = spot.clone();
            canvas(move |b, _, _| spot.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full()
        };
        let (organize_at, view_at) = (spots[0].clone(), spots[1].clone());
        let view_name = crate::i18n::tx("Görünüm", "View");
        let preview_name = button_name(t!("Önizleme bölmesi  (Alt+P)"));
        h_flex()
            .h(px(theme::command_bar_h(windows_theme)))
            .bg(p.toolbar_bg)
            .px_1()
            .gap_0p5()
            .items_center()
            .border_t_1()
            .border_b_1()
            .border_color(self.bar_border(&p, windows_theme))
            .child(
                button("pick-organize", organize(), true)
                    .child(organize())
                    .child(div().text_color(p.text_secondary).child(picture(L::ChevronDown)))
                    .child(place(&spots[0]))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let items = this.organize_items(cx);
                        fluent_menu::show(Menu { quick: Vec::new(), items }, bar_menu_pos(organize_at.get(), windows_theme), window, cx);
                    })),
            )
            .child(
                button("pick-new-folder", t!("Yeni klasör"), in_folder)
                    .child(t!("Yeni klasör"))
                    .when(in_folder, |d| d.on_click(cx.listener(|_, _, window, cx| window.dispatch_action(Box::new(NewFolder), cx)))),
            )
            .child(div().flex_1())
            .child(
                button("pick-view", view_name, true)
                    .tooltip(move |_, cx| rf_ui::tooltip::label(view_name, cx))
                    .child(picture(L::LayoutGrid))
                    .child(div().text_color(p.text_secondary).child(picture(L::ChevronDown)))
                    .child(place(&spots[1]))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let which = crate::ctx_menu::BarMenu::View { dual: false, shelf: this.shelf_open };
                        let pos = bar_menu_pos(view_at.get(), windows_theme);
                        this.active_tab().clone().update(cx, |v, cx| v.show_bar_menu(which, pos, window, cx));
                    })),
            )
            .child(
                button("pick-preview", preview_name, true)
                    .when(self.preview_open, |d| d.bg(p.hover))
                    .tooltip(move |_, cx| rf_ui::tooltip::label(preview_name, cx))
                    .child(picture(L::PanelRight))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_preview(cx))),
            )
            .into_any_element()
    }

    fn organize_items(&self, cx: &App) -> Vec<Item> {
        let tab = self.active_tab().read(cx);
        let (in_folder, chosen) = (tab.location().path().is_some(), !tab.selected.is_empty());
        let (undo, redo) = crate::undo::next_labels();
        let row = |text: &'static str, keys: &'static str, on: bool, action: fn() -> Box<dyn gpui::Action>| {
            Item::action(text, MenuIcon::None, move |window, cx| window.dispatch_action(action(), cx)).hint(crate::keymap_editor::menu_keys(keys, cx)).enabled(on)
        };
        use crate::actions as a;
        vec![
            row(t!("Kes"), "Ctrl+X", chosen, || Box::new(a::CutItems)),
            row(t!("Kopyala"), "Ctrl+C", chosen, || Box::new(a::CopyItems)),
            row(t!("Yapıştır"), "Ctrl+V", in_folder && rf_win::clipboard::can_paste(), || Box::new(a::PasteItems)),
            Item::Separator,
            row(t!("Geri al"), "Ctrl+Z", undo.is_some(), || Box::new(a::Undo)),
            row(t!("Yinele"), "Ctrl+Y", redo.is_some(), || Box::new(a::Redo)),
            Item::Separator,
            row(t!("Tümünü seç"), "Ctrl+A", in_folder, || Box::new(a::SelectAll)),
            Item::Separator,
            row(t!("Sil"), "Del", chosen, || Box::new(a::DeleteItems)),
            row(t!("Yeniden adlandır"), "F2", chosen, || Box::new(a::RenameItem)),
            row(t!("Özellikler"), "Alt+Enter", in_folder, || Box::new(a::Properties)),
        ]
    }
}
