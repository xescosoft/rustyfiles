//! "Replace or skip files" for the W11 style: the question and the comparison of `conflict_dialog` arranged as Windows 11 has them. The
//! answers and the keys are that dialog's own; only the drawing and the two ticks a file has in the comparison are here.
//!
//! And the same question inside the progress window (`fork_progress`), under the operation that asks, for every style: each with the
//! answers as it draws them in the dialog.

use super::*;

/// The answers shown, by their place in [`BIG`]: Windows keeps "both" for the comparison.
const SHOWN_BIG: [usize; 3] = [0, 1, 3];

struct Texts {
    window: &'static str,
    /// After the verb: how many items, from where, to where.
    route: fn(usize, &str, &str) -> String,
    one: fn(&str) -> String,
    many: fn(usize) -> String,
    replace: [&'static str; 2],
    skip: [&'static str; 2],
    compare: [&'static str; 2],
    which: &'static str,
    which_why: &'static str,
    from: fn(&str) -> String,
    there: fn(&str) -> String,
    same: fn(usize) -> String,
    more: fn(usize) -> String,
}

const CA: Texts = Texts {
    window: "Substitueix o omet fitxers",
    route: |n, a, b| format!("{n} {} de {a} a {b}", if n == 1 { "element" } else { "elements" }),
    one: |name| format!("La destinació ja té un fitxer que es diu «{name}»"),
    many: |n| format!("La destinació té {n} fitxers amb els mateixos noms"),
    replace: ["Substitueix el fitxer a la destinació", "Substitueix els fitxers a la destinació"],
    skip: ["Omet aquest fitxer", "Omet aquests fitxers"],
    compare: ["Compara la informació dels dos fitxers", "Deixa'm decidir per a cada fitxer"],
    which: "Quins fitxers vols conservar?",
    which_why: "Si tries les dues versions, el nom del fitxer que arriba portarà un número. Si no en tries cap, s'omet.",
    from: |a| format!("Fitxers de {a}"),
    there: |b| format!("Fitxers que ja són a {b}"),
    same: |n| format!("Omet {n} {} amb la mateixa data i mida", if n == 1 { "fitxer" } else { "fitxers" }),
    more: |n| format!("I {n} més: segueixen les caselles de dalt"),
};

const ES: Texts = Texts {
    window: "Reemplazar u omitir archivos",
    route: |n, a, b| format!("{n} {} de {a} a {b}", if n == 1 { "elemento" } else { "elementos" }),
    one: |name| format!("El destino ya tiene un archivo llamado «{name}»"),
    many: |n| format!("El destino tiene {n} archivos con los mismos nombres"),
    replace: ["Reemplazar el archivo en el destino", "Reemplazar los archivos en el destino"],
    skip: ["Omitir este archivo", "Omitir estos archivos"],
    compare: ["Comparar información de ambos archivos", "Decidir para cada archivo"],
    which: "¿Qué archivos quieres conservar?",
    which_why: "Si eliges las dos versiones, el nombre del archivo que llega llevará un número. Si no eliges ninguna, se omite.",
    from: |a| format!("Archivos de {a}"),
    there: |b| format!("Archivos que ya están en {b}"),
    same: |n| format!("Omitir {n} {} con la misma fecha y tamaño", if n == 1 { "archivo" } else { "archivos" }),
    more: |n| format!("Y {n} más: siguen las casillas de arriba"),
};

const EN: Texts = Texts {
    window: "Replace or skip files",
    route: |n, a, b| format!("{n} {} from {a} to {b}", if n == 1 { "item" } else { "items" }),
    one: |name| format!("The destination already has a file named \"{name}\""),
    many: |n| format!("The destination has {n} files with the same names"),
    replace: ["Replace the file in the destination", "Replace the files in the destination"],
    skip: ["Skip this file", "Skip these files"],
    compare: ["Compare info for both files", "Let me decide for each file"],
    which: "Which files do you want to keep?",
    which_why: "If you select both versions, the incoming file will have a number added to its name. If you select neither, it is skipped.",
    from: |a| format!("Files from {a}"),
    there: |b| format!("Files already in {b}"),
    same: |n| format!("Skip {n} {} with the same date and size", if n == 1 { "file" } else { "files" }),
    more: |n| format!("And {n} more: they follow the boxes above"),
};

fn texts() -> &'static Texts {
    match crate::i18n::active().code() {
        "ca" => &CA,
        "es-ES" | "es-419" => &ES,
        _ => &EN,
    }
}

/// The question's own title, for the window that holds it.
pub(crate) fn window_title() -> &'static str {
    texts().window
}

/// The question for the progress window. It is answered "cancel" when it is dropped without an answer, as in the dialog.
pub(crate) fn hosted(list: Vec<Conflict>, reply: Rc<RefCell<Option<Reply>>>, cx: &mut App) -> Entity<ConflictView> {
    let n = list.len();
    let verb = crate::status_center::verb_of(&reply, cx);
    let windows = crate::settings::w11_edition() >= crate::fork_run::W11_FILES;
    let hl = first_highlight(Some(crate::transfer_view::primary_answer(cx)), list.iter().any(cloud_folder));
    let hl = if windows { first(hl) } else { hl };
    cx.new(|cx| ConflictView {
        list,
        choice: vec![Resolve::KeepBoth; n],
        each: false,
        hl,
        reply,
        focus: cx.focus_handle(),
        windowed: false,
        hosted: true,
        verb,
        compare: windows.then(|| Compare::new(n, cx)),
    })
}

/// The operation goes on: the window that holds the question draws it without.
pub(super) fn answered(cx: &mut App) {
    if let Some(ops) = cx.try_global::<crate::status_center::OpsGlobal>().map(|g| g.0.clone()) {
        ops.update(cx, |_, cx| cx.notify());
    }
}

/// The labels for the question of a paste (`super::answers`): no line under them, as Windows has none.
#[cfg(windows)]
pub(super) fn labels(one: bool) -> [&'static str; 2] {
    let (t, i) = (texts(), usize::from(!one));
    [t.replace[i], t.skip[i]]
}

/// How tall the comparison gets in the progress window before it scrolls by itself.
const HOSTED_LIST_H: f32 = 340.;

/// What the comparison keeps of each file, and the pictures it shows.
pub(super) struct Compare {
    /// Ticked: the incoming one, the one already there.
    picks: Vec<(bool, bool)>,
    /// Files alike in date and size are skipped and not listed.
    skip_same: bool,
    images: Entity<crate::image_cache::ImageCache>,
    _sub: Subscription,
}

impl Compare {
    pub(super) fn new(n: usize, cx: &mut Context<ConflictView>) -> Self {
        let images = cx.new(crate::image_cache::ImageCache::new);
        Self { picks: vec![(false, false); n], skip_same: false, _sub: cx.observe(&images, |_, _, cx| cx.notify()), images }
    }
}

/// A tick turned over. One that cannot take the other's place (a file against a folder) is never kept alone.
fn ticked(now: (bool, bool), incoming: bool, on: bool, can_replace: bool) -> (bool, bool) {
    let (src, dst) = if incoming { (on, now.1) } else { (now.0, on) };
    match (incoming, can_replace) {
        (true, false) => (src, dst || src),
        (false, false) => (src && dst, dst),
        _ => (src, dst),
    }
}

fn resolve(pick: (bool, bool)) -> Resolve {
    match pick {
        (true, true) => Resolve::KeepBoth,
        (true, false) => Resolve::Replace,
        _ => Resolve::Skip,
    }
}

fn can_replace(c: &Conflict) -> bool {
    !c.mismatched() && !cloud_folder(c)
}

fn alike(c: &Conflict) -> bool {
    !c.src_dir && !c.dst_dir && c.src_size == c.dst_size && c.src_time.is_some() && ms(c.src_time) == ms(c.dst_time)
}

/// The next answer from `now` among those shown, round.
fn step(now: usize, down: bool, no_replace: bool) -> usize {
    let shown = &SHOWN_BIG[usize::from(no_replace)..];
    let at = shown.iter().position(|i| *i == now).unwrap_or(0);
    shown[(at + if down { 1 } else { shown.len() - 1 }) % shown.len()]
}

/// Where the keyboard starts: "keep both", chosen in Settings, is given in the comparison here.
pub(super) fn first(hl: usize) -> usize {
    if SHOWN_BIG.contains(&hl) { hl } else { 3 }
}

fn tick(id: impl Into<ElementId>, on: bool, p: &Palette) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(18.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_1()
        .cursor_pointer()
        .border_color(if on { p.accent } else { p.text_tertiary })
        .when(on, |d| d.bg(p.accent).child(Icon::new(L::Check).size(px(12.)).text_color(p.accent_text)))
}

impl ConflictView {
    /// Whether it compares the files one by one now: that wants a wider window.
    pub(crate) fn is_wide(&self) -> bool {
        self.each
    }

    pub(crate) fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    pub(crate) fn cancel(&mut self) {
        self.send(None);
    }

    /// "Copying 3 items from A to B".
    pub(crate) fn route(&self) -> String {
        let (from, to) = (place(self.list.first(), false), place(self.list.first(), true));
        match self.verb.as_deref() {
            Some(verb) => format!("{verb} {}", (texts().route)(self.list.len(), &from, &to)),
            None => format!("{from} → {to}"),
        }
    }

    /// The question as a part of the progress window: what is asked, and the answers below.
    pub(super) fn hosted_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::for_window(window);
        let (t, n, windows) = (texts(), self.list.len(), self.compare.is_some());
        let folders = self.list.iter().any(cloud_folder);
        let heading = if self.each {
            t.which.to_string()
        } else if n == 1 {
            (t.one)(&rf_core::history::display_name(&self.list[0].src))
        } else {
            (t.many)(n)
        };
        let heading = div().px_4().child(heading).map(|d| if windows { d.text_lg().text_color(p.accent) } else { d.text_base().font_weight(FontWeight::SEMIBOLD) });
        let body = match (self.each, windows) {
            (true, true) => {
                let (from, to) = (place(self.list.first(), false), place(self.list.first(), true));
                self.w11_compare(&from, &to, &p, cx).max_h(px(HOSTED_LIST_H))
            }
            (true, false) => v_flex().max_h(px(HOSTED_LIST_H)).child(self.render_each(&p, cx)),
            (false, true) => self.w11_answers(&p, cx).px_2().pb_0(),
            (false, false) => v_flex().children(self.render_single(&p).map(|d| d.mx_4())).child(self.render_big(&p, cx).px_2()),
        };
        let foot = if self.each {
            Some(
                h_flex()
                    .gap_2()
                    .child(button(&p, "cf-back", t!("Geri"), false).on_click(cx.listener(|v, _, _, cx| {
                        v.each = false;
                        cx.notify();
                    })))
                    .child(div().flex_1())
                    .child(button(&p, "cf-go", t!("Devam"), true).on_click(cx.listener(|v, _, window, cx| {
                        let c = v.choice.clone();
                        v.answer(Some(c), window, cx);
                    }))),
            )
        } else {
            (n > 1 && !folders).then(|| self.newer_link(&p, cx))
        };
        v_flex()
            .id("conflict-hosted")
            .w_full()
            .gap_2()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|v, ev: &KeyDownEvent, window, cx| v.on_key(ev, window, cx)))
            .child(heading)
            .when(self.each && windows, |d| d.child(div().px_4().text_xs().text_color(p.text_secondary).child(t.which_why)))
            .when(folders, |d| d.child(div().px_4().text_xs().text_color(p.text_secondary).child(folder_note())))
            .child(body)
            .children(foot.map(|f| f.px_4().pt_1()))
            .into_any_element()
    }

    /// (Windows has no such answer; it is worth keeping for several files)
    fn newer_link(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        h_flex().child(
            div()
                .id("cf-newer")
                .text_sm()
                .text_color(p.accent)
                .cursor_pointer()
                .hover(|s| s.underline())
                .child(t!("Yalnızca daha yenileri değiştir"))
                .on_click(cx.listener(|v, _, window, cx| v.newer(window, cx))),
        )
    }

    /// The arrows go through the answers shown. True: the key was for that.
    pub(super) fn w11_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        if self.compare.is_none() || self.each || !matches!(key, "up" | "down") {
            return false;
        }
        self.hl = step(self.hl, key == "down", self.list.iter().any(cloud_folder));
        cx.notify();
        true
    }

    /// The answers follow the ticks, so Enter gives what is on the screen.
    fn keep(&mut self, change: impl Fn(usize, &Conflict, &mut (bool, bool)), cx: &mut Context<Self>) {
        let Some(cmp) = self.compare.as_mut() else { return };
        for (i, c) in self.list.iter().enumerate() {
            change(i, c, &mut cmp.picks[i]);
            self.choice[i] = if cmp.skip_same && alike(c) { Resolve::Skip } else { resolve(cmp.picks[i]) };
        }
        cx.notify();
    }

    /// Opened from the third answer: nothing is ticked yet.
    pub(super) fn open_compare(&mut self, cx: &mut Context<Self>) {
        self.keep(|_, _, _| {}, cx);
    }

    fn w11_answers(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let (t, many) = (texts(), usize::from(self.list.len() > 1));
        let folders = self.list.iter().any(cloud_folder);
        let mut col = v_flex().px_4().pb_4().gap_1();
        for (ix, icon, label) in [(0, L::Check, t.replace[many]), (1, L::Undo2, t.skip[many]), (3, L::Files, t.compare[many])] {
            if ix == 0 && folders {
                continue;
            }
            let on = ix == self.hl;
            col = col.child(
                h_flex()
                    .id(("w11-answer", ix))
                    .px_3()
                    .h(px(44.))
                    .gap_3()
                    .items_center()
                    .rounded(px(4.))
                    .when(on, |d| d.bg(p.hover))
                    .hover(|s| s.bg(p.hover))
                    .active(|s| s.bg(p.pressed))
                    .cursor_pointer()
                    .child(Icon::new(icon).size(px(20.)).text_color(p.accent))
                    .child(div().flex_1().min_w_0().text_sm().child(label))
                    .on_hover(cx.listener(move |v, on: &bool, _, cx| {
                        if *on && v.hl != ix {
                            v.hl = ix;
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |v, _, window, cx| v.pick_big(ix, window, cx))),
            );
        }
        col
    }

    /// One of the two files of a row: its tick, its picture, its date and size; what is newer or larger stands out.
    fn w11_side(&self, i: usize, incoming: bool, p: &Palette, cx: &mut Context<Self>) -> Div {
        let c = &self.list[i];
        let (path, dir, bytes, time) = if incoming { (&c.src, c.src_dir, c.src_size, c.src_time) } else { (&c.dst, c.dst_dir, c.dst_size, c.dst_time) };
        let (src_newer, dst_newer) = newer_flags(c);
        let newer = if incoming { src_newer } else { dst_newer };
        let larger = !dir && if incoming { c.src_size > c.dst_size } else { c.dst_size > c.src_size };
        let cmp = self.compare.as_ref();
        let on = cmp.is_some_and(|w| if incoming { w.picks[i].0 } else { w.picks[i].1 });
        // (a file of a server or a cloud is not fetched for its picture)
        let near = !rf_core::hyperdrive::is_cloud(path) && !rf_win::ftp::is_remote(path) && !crate::archive_view::is_browsable_path_by_name(path);
        let picture = cmp.filter(|_| near).and_then(|w| w.images.update(cx, |im, cx| im.shell_icon_ui(&path.to_string_lossy(), 40, cx)));
        let picture = match picture {
            Some(im) => img(im).size(px(40.)).object_fit(ObjectFit::Contain).flex_shrink_0().into_any_element(),
            None => Icon::new(if dir { L::Folder } else { L::File }).size(px(32.)).text_color(p.text_secondary).into_any_element(),
        };
        let strong = |text: String, on: bool| div().whitespace_nowrap().overflow_hidden().text_ellipsis().when(on, |d| d.font_weight(FontWeight::SEMIBOLD)).child(text);
        let flip = cx.listener(move |v: &mut ConflictView, _: &ClickEvent, _, cx| v.keep(|at, c, pick| if at == i { *pick = ticked(*pick, incoming, !on, can_replace(c)) }, cx));
        h_flex()
            .flex_1()
            .min_w_0()
            .gap_3()
            .items_center()
            .child(tick((if incoming { "w11-src" } else { "w11-dst" }, i), on, p).on_click(flip))
            .child(div().size(px(40.)).flex_shrink_0().flex().items_center().justify_center().child(picture))
            .child(
                v_flex()
                    .min_w_0()
                    .text_xs()
                    .children(ms(time).map(|at| strong(rf_core::format::datetime_full(at), newer)))
                    .child(strong(if dir { t!("Klasör").to_string() } else { rf_core::format::size(bytes) }, larger)),
            )
    }

    fn w11_compare(&self, from: &str, to: &str, p: &Palette, cx: &mut Context<Self>) -> Div {
        let t = texts();
        let Some(cmp) = self.compare.as_ref() else { return v_flex() };
        let listed: Vec<usize> = (0..self.list.len()).filter(|i| !(cmp.skip_same && alike(&self.list[*i]))).collect();
        let all = |incoming: bool| !listed.is_empty() && listed.iter().all(|i| if incoming { cmp.picks[*i].0 } else { cmp.picks[*i].1 });
        let head = |incoming: bool, label: String, cx: &mut Context<Self>| {
            let on = all(incoming);
            h_flex()
                .flex_1()
                .min_w_0()
                .gap_3()
                .items_center()
                .child(tick(if incoming { "w11-all-src" } else { "w11-all-dst" }, on, p).on_click(cx.listener(move |v, _, _, cx| {
                    v.keep(|_, c, pick| *pick = ticked(*pick, incoming, !on, can_replace(c)), cx)
                })))
                .child(div().min_w_0().text_sm().overflow_hidden().text_ellipsis().whitespace_nowrap().child(label))
        };
        let pad = px(if self.hosted { 16. } else { 24. });
        let heads = h_flex().px(pad).pb_2().gap_4().child(head(true, (t.from)(from), cx)).child(head(false, (t.there)(to), cx));
        let mut rows = v_flex().id("w11-list").min_h_0().flex_1().overflow_y_scroll().px(pad).border_t_1().border_color(p.divider);
        for &i in listed.iter().take(SHOWN) {
            rows = rows.child(
                v_flex()
                    .py_3()
                    .gap_2()
                    .child(div().text_sm().overflow_hidden().text_ellipsis().whitespace_nowrap().child(rf_core::history::display_name(&self.list[i].src)))
                    .child(h_flex().gap_4().child(self.w11_side(i, true, p, cx)).child(self.w11_side(i, false, p, cx))),
            );
        }
        if listed.len() > SHOWN {
            rows = rows.child(div().py_2().text_xs().text_color(p.text_secondary).child((t.more)(listed.len() - SHOWN)));
        }
        let same = self.list.iter().filter(|c| alike(c)).count();
        let skip = cmp.skip_same;
        v_flex().min_h_0().flex_1().child(heads).child(rows).when(same > 0, |d| {
            d.child(
                h_flex()
                    .px(pad)
                    .py_3()
                    .gap_3()
                    .border_t_1()
                    .border_color(p.divider)
                    .child(tick("w11-same", skip, p).on_click(cx.listener(move |v, _, _, cx| {
                        if let Some(cmp) = v.compare.as_mut() {
                            cmp.skip_same = !skip;
                        }
                        v.keep(|_, _, _| {}, cx);
                    })))
                    .child(div().text_sm().child((t.same)(same))),
            )
        })
    }

    /// The whole dialog, in the same layer and card as the original's.
    pub(super) fn w11_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::for_window(window);
        let (t, n, windowed) = (texts(), self.list.len(), self.windowed);
        let folders = self.list.iter().any(cloud_folder);
        let (from, to) = (place(self.list.first(), false), place(self.list.first(), true));
        let route = match self.verb.as_deref() {
            Some(verb) => format!("{verb} {}", (t.route)(n, &from, &to)),
            None => format!("{from} → {to}"),
        };
        let heading = if self.each {
            t.which.to_string()
        } else if n == 1 {
            (t.one)(&rf_core::history::display_name(&self.list[0].src))
        } else {
            (t.many)(n)
        };
        let room = if windowed { window.display(cx).map(|d| d.visible_bounds().size.height) } else { None };
        let width = if windowed { self.own_width() } else if self.each { LIST_W } else { BIG_W };
        let bar = h_flex()
            .pl_6()
            .pr_1()
            .h(px(36.))
            .flex_shrink_0()
            .items_center()
            .child(div().flex_1().text_xs().child(t.window))
            .child(
                div()
                    .id("w11-close")
                    .size(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(|s| s.bg(p.hover))
                    .child(Icon::new(L::X).size(icon::SM))
                    .on_click(cx.listener(|v, _, window, cx| v.answer(None, window, cx))),
            );
        let words = v_flex()
            .px_6()
            .pt_1()
            .pb_4()
            .gap_2()
            .flex_shrink_0()
            .child(div().text_sm().overflow_hidden().text_ellipsis().whitespace_nowrap().child(route))
            .child(div().text_lg().text_color(p.accent).child(heading))
            .when(self.each, |d| d.child(div().text_sm().text_color(p.text_secondary).child(t.which_why)))
            .when(folders, |d| d.child(div().text_xs().text_color(p.text_secondary).child(folder_note())));
        let body = if self.each { self.w11_compare(&from, &to, &p, cx) } else { self.w11_answers(&p, cx) };
        let foot = if self.each {
            Some(
                h_flex()
                    .gap_2()
                    .child(button(&p, "cf-back", t!("Geri"), false).on_click(cx.listener(|v, _, _, cx| {
                        v.each = false;
                        cx.notify();
                    })))
                    .child(div().flex_1())
                    .child(button(&p, "cf-go", t!("Devam"), true).on_click(cx.listener(|v, _, window, cx| {
                        let c = v.choice.clone();
                        v.answer(Some(c), window, cx);
                    })))
                    .child(button(&p, "cf-cancel", t!("İptal"), false).on_click(cx.listener(|v, _, window, cx| v.answer(None, window, cx)))),
            )
        } else {
            (n > 1 && !folders).then(|| self.newer_link(&p, cx))
        };
        div()
            .id("conflict-layer")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .when(!windowed, |d| d.bg(hsla(0., 0., 0., 0.35)))
            .when(windowed, |d| d.items_start())
            .occlude()
            .track_focus(&self.focus)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(cx.listener(|v, ev: &KeyDownEvent, window, cx| v.on_key(ev, window, cx)))
            .child(
                v_flex()
                    .w(px(width))
                    .bg(p.card_bg)
                    .text_color(p.text)
                    .overflow_hidden()
                    .when(!windowed, |d| d.max_h(relative(MOST_H)).rounded(theme::RADIUS).border_1().border_color(p.border).shadow_lg())
                    // a window of its own is as tall as this card
                    .when(windowed, |d| {
                        let fit = |b: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                            crate::prompt::fit_window(b, false, window, cx);
                        };
                        d.relative().when_some(room, |d, h| d.max_h(h * MOST_H)).child(canvas(fit, |_, _, _, _| {}).absolute().size_full())
                    })
                    .child(bar)
                    .child(words)
                    .child(body)
                    .children(foot.map(|f| div().flex_shrink_0().px_6().py_4().bg(p.hover).border_t_1().border_color(p.divider).child(f))),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Resolve, first, resolve, step, ticked};

    #[test]
    fn the_ticks_say_what_windows_says_with_them() {
        assert_eq!([(true, false), (false, true), (true, true), (false, false)].map(resolve), [Resolve::Replace, Resolve::Skip, Resolve::KeepBoth, Resolve::Skip]);
        assert_eq!(ticked((false, false), true, true, true), (true, false));
        // a file against a folder: never one in the other's place
        assert_eq!(ticked((false, false), true, true, false), (true, true));
        assert_eq!(ticked((true, true), false, false, false), (false, false));
        assert_eq!(ticked((true, true), true, false, false), (false, true));
    }

    #[test]
    fn the_arrows_go_round_the_answers_shown() {
        assert_eq!([step(0, true, false), step(1, true, false), step(3, true, false), step(0, false, false)], [1, 3, 0, 3]);
        assert_eq!([step(3, true, true), step(1, false, true)], [1, 3], "cloud folders offer no Replace");
        assert_eq!([first(0), first(1), first(2)], [0, 1, 3]);
    }
}
