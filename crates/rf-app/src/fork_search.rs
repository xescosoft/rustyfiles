//! Two parts of the window our W11 style draws as Windows 11's File Explorer does: the search field beside the address, instead of a
//! button that turns the address into one, and "This PC" over the drives in the sidebar. The search itself is the original's own.

use super::*;

/// Narrower than this the row keeps the original's button: the address needs the room.
const ROW_MIN: f32 = 760.;

pub(super) fn fits(available_width: f32, compact: bool) -> bool {
    crate::settings::w11_look() && !compact && available_width >= ROW_MIN
}

/// A fifth of the row, as File Explorer's.
fn width(available_width: f32) -> f32 {
    (available_width * 0.2).clamp(200., 340.)
}

fn search_in(place: &str) -> String {
    match crate::i18n::active().code() {
        "ca" => format!("Cerca a {place}"),
        "es-ES" | "es-419" => format!("Buscar en {place}"),
        _ => format!("Search {place}"),
    }
}

impl Workspace {
    /// `query`: the search in force while the field is not typed in.
    pub(super) fn render_search_box(&self, available_width: f32, loc: &Location, query: Option<SharedString>, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let typing = self.search_mode;
        let active = query.is_some();
        let hint = match loc {
            Location::Search { .. } | Location::Settings | Location::WhatsNew => accessible_name(t!("Ara  (Ctrl+F)")),
            _ => search_in(&crate::i18n::td(&loc.title())).into(),
        };
        let field = if typing {
            crate::text_menu::input(&self.search).appearance(false).into_any_element()
        } else {
            let text = query.unwrap_or_else(|| hint.clone());
            div().text_sm().text_ellipsis().whitespace_nowrap().when(!active, |d| d.text_color(p.text_secondary)).child(text).into_any_element()
        };
        let button = |id: &'static str, icon: L, on: bool| {
            div()
                .id(id)
                .role(Role::Button)
                .size(px(24.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_SM)
                .when(on, |d| d.bg(p.selection))
                .hover(|s| s.bg(p.hover))
                .child(Icon::new(icon).size(icon::SM).text_color(if on { p.accent } else { p.text_secondary }))
                // (the field keeps the keyboard)
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
        };
        h_flex()
            .id("search-box")
            .role(Role::Group)
            .aria_label(hint)
            .relative()
            .flex_shrink_0()
            .w(px(width(available_width)))
            .h(px(40.))
            .pl_2()
            .pr_1()
            .gap_1()
            .items_center()
            .rounded(theme::RADIUS)
            .bg(p.address_bar_fill())
            .border_1()
            .border_color(if typing { p.accent } else { p.border })
            .cursor_text()
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                if !this.search_mode {
                    return;
                }
                if ev.keystroke.key == "escape" {
                    this.exit_search(window, cx);
                    cx.stop_propagation();
                } else {
                    this.search_history_key(ev, cx);
                }
            }))
            .child(div().flex_1().min_w_0().overflow_hidden().child(field))
            .when(typing || active, |d| {
                d.child(
                    button("search-box-clear", L::X, false)
                        .aria_label(t!("Temizle"))
                        .tooltip(|_, cx| rf_ui::tooltip::label(t!("Temizle"), cx))
                        .on_click(cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.exit_search(window, cx);
                        })),
                )
            })
            // (every indexed drive instead of this folder)
            .when(typing, |d| {
                d.child(
                    button("search-box-scope", L::Network, self.search_everywhere)
                        .aria_label(t!("Her yerde ara"))
                        .tooltip(|_, cx| rf_ui::tooltip::label(t!("Her yerde ara"), cx))
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.search_everywhere = !this.search_everywhere;
                            if this.picker().is_some() {
                                let on = this.search_everywhere;
                                crate::settings::update(cx, |s| s.picker_search_everywhere = on);
                            }
                            cx.notify();
                        })),
                )
            })
            .when(!typing, |d| d.child(div().px_1().child(Icon::new(L::Search).size(icon::SM).text_color(p.text_secondary))))
            .children(if typing { self.render_search_history(p, cx) } else { None })
            .on_click(cx.listener(|this, _, window, cx| {
                if !this.search_mode {
                    this.enter_search(window, cx);
                }
            }))
            .into_any_element()
    }

    /// The row the drives hang from.
    pub(super) fn this_pc_row(&mut self, cur: &Location, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let loc = Location::this_pc();
        let name = crate::i18n::td(&loc.title()).to_string();
        let active = *cur == loc;
        self.sidebar_item("sb-this-pc".into(), L::Monitor, p.accent, name, loc, active, false, None, p, cx, &["computer"]).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_search_field_leaves_the_address_most_of_the_row() {
        for w in [super::ROW_MIN, 1100., 1900., 3800.] {
            assert!((200. ..=340.).contains(&super::width(w)) && super::width(w) < w * 0.3, "{w}");
        }
    }
}
