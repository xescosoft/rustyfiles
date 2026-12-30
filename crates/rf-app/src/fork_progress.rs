//! The progress of copies, moves and deletes in a small window of its own, as Windows shows it: a fourth choice of Settings › Files ›
//! "Where to show progress", beside the original's three. One window for everything that runs. What it says comes from the Status
//! Center's own list (`status_center::OpView`), and the pause and cancel buttons are the same calls. A name that already exists is
//! asked in the dialog, as with "Only the Status Center".

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use gpui::*;
use rf_core::transfer::{self as xfer, Outcome, Stage};
use rf_ui::{FluentBuilder as _, Icon, IconName as L, h_flex, tokens::icon, v_flex};

use crate::settings::TransferProgress;
use crate::status_center::{OpPhase, OpView, Ops};
use crate::t;
use crate::theme::{self, Palette};
use crate::transfer_view as tv;

const WIDTH: f32 = 450.;
const GRAPH_H: f32 = 88.;

struct Texts {
    option: &'static str,
    complete: &'static str,
    working: &'static str,
    several: &'static str,
    more: &'static str,
    less: &'static str,
    name: &'static str,
    done: &'static str,
    left: &'static str,
    speed: &'static str,
}

const CA: Texts = Texts {
    option: "Finestra a part, com Windows 11",
    complete: "{n} completat",
    working: "En curs",
    several: "{n} accions en curs",
    more: "Més detalls",
    less: "Menys detalls",
    name: "Nom:",
    done: "Fet:",
    left: "Temps restant:",
    speed: "Velocitat:",
};

const ES: Texts = Texts {
    option: "Ventana aparte, como Windows 11",
    complete: "{n} completado",
    working: "En curso",
    several: "{n} acciones en curso",
    more: "Más detalles",
    less: "Menos detalles",
    name: "Nombre:",
    done: "Hecho:",
    left: "Tiempo restante:",
    speed: "Velocidad:",
};

const EN: Texts = Texts {
    option: "Separate window, like Windows 11",
    complete: "{n} complete",
    working: "In progress",
    several: "{n} running actions",
    more: "More details",
    less: "Fewer details",
    name: "Name:",
    done: "Done:",
    left: "Time remaining:",
    speed: "Speed:",
};

fn texts() -> &'static Texts {
    match crate::i18n::active().code() {
        "ca" => &CA,
        "es-ES" | "es-419" => &ES,
        _ => &EN,
    }
}

/// The choice's name in the settings.
pub(crate) fn option() -> &'static str {
    texts().option
}

/// The window, and what outlives it.
#[derive(Default)]
struct Host {
    window: Option<AnyWindowHandle>,
    /// The operations whose window the user closed: they go on, and only a new one opens it again.
    closed: HashSet<u64>,
    /// The speed of each operation along its way, for its graph.
    graphs: HashMap<u64, Graph>,
    /// "More details" stays as it was left until the program ends.
    details: bool,
}
impl Global for Host {}

/// The speed at each point of the way, as Windows' graph has it: left to right is how much is done, not the time.
#[derive(Default)]
struct Graph {
    /// When it was last measured, and the bytes done then.
    last: Option<(f64, u64)>,
    /// (part done, bytes a second), left to right.
    points: Vec<(f32, f32)>,
}

impl Graph {
    /// Shorter than this between two measures the speed jumps with every block written.
    const STEP: f64 = 0.4;
    /// Points at most: a long copy writes over its last one until it has moved on by this much.
    const APART: f32 = 1. / 200.;

    fn note(&mut self, now: f64, (done, total): (u64, u64), paused: bool) {
        if paused || total == 0 {
            // (the pause is not a slow stretch)
            self.last = None;
            return;
        }
        let Some((at, before)) = self.last else {
            self.last = Some((now, done));
            return;
        };
        if now - at < Self::STEP {
            return;
        }
        self.last = Some((now, done));
        let speed = (done.saturating_sub(before) as f64 / (now - at)) as f32;
        let part = (done as f64 / total as f64).clamp(0., 1.) as f32;
        match self.points.last_mut() {
            Some((p, s)) if part - *p < Self::APART => *s = (*s + speed) / 2.,
            Some(&mut (_, s)) => self.points.push((part, (s + speed) / 2.)),
            None => self.points.push((part, speed)),
        }
    }

    /// The curve in a box of 1 by 1, y upwards, from the left edge to `part`, and how high the speed now is. The highest speed so far
    /// leaves room over it for the words.
    fn curve(&self, part: f32) -> Option<(Vec<(f32, f32)>, f32)> {
        let top = self.points.iter().fold(1f32, |m, p| m.max(p.1)) * 1.4;
        let (first, last) = (self.points.first()?.1 / top, self.points.last()?.1 / top);
        let mut line = vec![(0., first)];
        line.extend(self.points.iter().map(|&(x, s)| (x, s / top)));
        line.push((part.max(self.points.last()?.0), last));
        Some((line, last))
    }
}

/// Seconds on a clock of our own.
fn now() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Windows' graph: what is done in a light tone, the speed under its curve in a stronger one, and a line at the speed now with its number (none
/// while it is paused).
fn graph(g: &Graph, part: f32, moving: bool, color: Hsla, p: &Palette) -> Option<AnyElement> {
    let (line, level) = g.curve(part)?;
    let (grid, ink) = (p.border, p.text);
    let speed = format!("{} {}", texts().speed, tv::speed_text(f64::from(g.points.last()?.1)));
    let picture = canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            let (x, y, w, h) = (f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height));
            let quad = |x: f32, y: f32, w: f32, h: f32, c: Hsla| fill(Bounds::new(point(px(x), px(y)), size(px(w), px(h))), c);
            window.paint_quad(quad(x, y, w * part, h, color.opacity(0.22)));
            for i in 1..10 {
                window.paint_quad(quad((x + w * i as f32 / 10.).round(), y, 1., h, grid));
            }
            for i in 1..4 {
                window.paint_quad(quad(x, (y + h * i as f32 / 4.).round(), w, 1., grid));
            }
            let mut pts: Vec<Point<Pixels>> = line.iter().map(|&(a, s)| point(px(x + a * w), px(y + h * (1. - s)))).collect();
            let mut edge = PathBuilder::stroke(px(1.5));
            edge.add_polygon(&pts, false);
            pts.push(point(px(x + part * w), px(y + h)));
            pts.push(point(px(x), px(y + h)));
            let mut under = PathBuilder::fill();
            under.add_polygon(&pts, true);
            if let Ok(path) = under.build() {
                window.paint_path(path, color.opacity(0.6));
            }
            if let Ok(path) = edge.build() {
                window.paint_path(path, color);
            }
            if moving {
                window.paint_quad(quad(x, (y + h * (1. - level)).round(), w, 1., ink));
            }
        },
    )
    .absolute()
    .inset_0();
    Some(
        div()
            .relative()
            .h(px(GRAPH_H))
            .w_full()
            .overflow_hidden()
            .border_1()
            .border_color(p.border)
            .child(picture)
            .when(moving, |d| d.child(div().absolute().right(px(6.)).bottom(px(level * GRAPH_H)).text_xs().child(speed)))
            .into_any_element(),
    )
}

/// Whether an operation has a row. One that ended well keeps it for a moment, full, so that a window that has just come does not
/// vanish at once; a failure stays until it is sent away.
fn has_row(stage: Stage, ended_ago_ms: Option<u64>) -> bool {
    match stage {
        Stage::Running | Stage::Asking | Stage::Result(Outcome::Failed) => true,
        Stage::Result(Outcome::Done) => ended_ago_ms.is_some_and(|ms| ms < xfer::RING_FADE_MS),
        Stage::Result(Outcome::Cancelled) | Stage::Hidden => false,
    }
}

fn rows(ops: &Entity<Ops>, closed: &HashSet<u64>, cx: &App) -> Vec<OpView> {
    ops.read(cx).views(|_| true).into_iter().filter(|v| !closed.contains(&v.id) && has_row(v.stage, v.ended_ago_ms)).collect()
}

/// Opens and closes the window as operations come and go (called when the operations change).
pub(crate) fn sync(ops: &Entity<Ops>, cx: &mut App) {
    let wanted = cx.try_global::<crate::settings::Settings>().is_some_and(|s| s.transfer_progress == TransferProgress::Window);
    if !cx.has_global::<Host>() {
        if !wanted {
            return;
        }
        cx.set_global(Host::default());
    }
    // (from its start, so that "More details" opened half way has the whole curve)
    let running: Vec<(u64, (u64, u64), bool)> =
        if wanted { ops.read(cx).views(|_| true).iter().filter(|v| v.phase == OpPhase::Running).map(|v| (v.id, v.bytes.unwrap_or_default(), v.paused)).collect() } else { Vec::new() };
    let graphs = &mut cx.global_mut::<Host>().graphs;
    graphs.retain(|id, _| running.iter().any(|r| r.0 == *id));
    for (id, bytes, paused) in running {
        graphs.entry(id).or_default().note(now(), bytes, paused);
    }
    let windows = cx.windows();
    let host = cx.global::<Host>();
    // (it can be gone without a word of ours: the last main window takes every other with it, `last_window::settle`)
    let open = host.window.filter(|w| windows.iter().any(|o| o.window_id() == w.window_id()));
    let due = wanted && !rows(ops, &host.closed, cx).is_empty();
    match open {
        None if due => {
            let window = open_window(ops, cx);
            cx.global_mut::<Host>().window = window;
        }
        Some(w) if !due => {
            cx.global_mut::<Host>().window = None;
            // (not now: this can be a click inside that window)
            cx.defer(move |cx| {
                let _ = w.update(cx, |_, w, _| w.remove_window());
            });
        }
        _ => {}
    }
}

/// In the middle of the window in use, without taking the keyboard from it.
fn open_window(ops: &Entity<Ops>, cx: &mut App) -> Option<AnyWindowHandle> {
    let over = cx.active_window().or_else(|| crate::workspace::browser_windows(cx).first().copied());
    let place = over.and_then(|w| w.update(cx, |_, w, cx| (w.bounds(), w.display(cx).map(|d| d.id()))).ok());
    let first = size(px(WIDTH), px(170.));
    let (bounds, display_id) = match place {
        Some((b, display)) => (WindowBounds::Windowed(Bounds::new(b.center() - point(first.width / 2., first.height / 2.), first)), display),
        None => (WindowBounds::centered(None, first, cx), None),
    };
    let options = WindowOptions {
        window_bounds: Some(bounds),
        display_id,
        focus: false,
        show: true,
        is_resizable: false,
        window_background: WindowBackgroundAppearance::Opaque,
        ..rf_ui::title_bar::window_options()
    };
    let ops = ops.clone();
    let opened = cx.open_window_sync(options, move |window, cx| {
        crate::glass::keep_out_of_capture(crate::look::window::hwnd_of(window));
        let of = ops.clone();
        window.on_window_should_close(cx, move |_, cx| {
            let gone: Vec<u64> = rows(&of, &HashSet::new(), cx).iter().map(|v| v.id).collect();
            let host = cx.global_mut::<Host>();
            host.window = None;
            host.closed = gone.into_iter().collect();
            true
        });
        cx.new(|cx| ProgressWindow { _sub: cx.observe(&ops, |_, _, cx| cx.notify()), ops, title: String::new() })
    });
    match opened {
        Ok(h) => Some(h.into()),
        Err(e) => {
            log::warn!("progress window: {e:#}");
            None
        }
    }
}

struct ProgressWindow {
    ops: Entity<Ops>,
    /// The title Windows was last told.
    title: String,
    _sub: Subscription,
}

fn percent(v: &OpView) -> Option<String> {
    let f = if v.phase == OpPhase::Done { Some(1.) } else { v.frac };
    f.map(|f| crate::i18n::pct(f * 100.0))
}

fn heading(v: &OpView) -> String {
    match (&v.phase, v.stage) {
        (OpPhase::Failed(_), _) => tv::failure_text(v),
        (_, Stage::Asking) => tv::waiting_text().to_string(),
        _ if v.paused => t!("Duraklatıldı").to_string(),
        _ => percent(v).map_or_else(|| texts().working.to_string(), |n| texts().complete.replace("{n}", &n)),
    }
}

fn title_of(rows: &[OpView]) -> String {
    match rows {
        [one] if !matches!(one.phase, OpPhase::Failed(_)) => heading(one),
        [one] => one.title.clone(),
        _ => texts().several.replace("{n}", &rows.len().to_string()),
    }
}

impl ProgressWindow {
    fn row(&self, v: &OpView, details: bool, g: Option<&Graph>, p: &Palette) -> AnyElement {
        let (id, vid) = (v.id as usize, v.id);
        let failed = matches!(v.phase, OpPhase::Failed(_));
        let green: Hsla = gpui::rgb(0x0F9D3A).into();
        let color = match v.stage {
            _ if failed => p.danger,
            Stage::Asking => tv::asking_color(),
            _ if v.paused => gpui::rgb(0xE0A100).into(),
            _ => green,
        };
        let running = v.phase == OpPhase::Running;
        let pause = {
            let ops = self.ops.clone();
            tv::icon_button(("pw-pause", id), p, if v.paused { L::Play } else { L::Pause }, if v.paused { t!("Devam et") } else { t!("Duraklat") }, move |_, cx| {
                ops.update(cx, |o, cx| o.toggle_pause(vid, cx))
            })
        };
        let cancel = {
            let ops = self.ops.clone();
            tv::icon_button(("pw-x", id), p, L::X, if running { t!("İptal") } else { t!("Kapat") }, move |_, cx| {
                ops.update(cx, |o, cx| if running { o.cancel_op(vid, cx) } else { o.dismiss(vid, cx) })
            })
        };
        let line = |label: &'static str, value: String| {
            h_flex().gap_1p5().text_xs().child(div().flex_shrink_0().text_color(p.text_secondary).child(label)).child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(value))
        };
        // (an engine that counts no bytes has no speed to draw: the bar)
        let graph = g.filter(|_| details && running).and_then(|g| graph(g, v.frac?, !v.paused, color, p));
        v_flex()
            .gap_2()
            .child(div().text_xs().text_color(p.text_secondary).line_clamp(2).child(if failed { v.title.clone() } else { v.words.clone() }))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().flex_1().min_w_0().when(failed, |d| d.text_sm()).when(!failed, |d| d.text_lg()).child(heading(v)))
                    .when(running && !v.cloud_transfer && v.stage != Stage::Asking, |d| d.child(pause))
                    .child(cancel),
            )
            .when(!failed && graph.is_none(), |d| d.child(tv::bar(p, if v.phase == OpPhase::Done { Some(1.) } else { v.frac }, color, None)))
            .children(graph)
            .when(details && running, |d| {
                d.child(
                    v_flex()
                        .gap_1()
                        .child(line(texts().name, v.current.as_deref().map(|c| xfer::middle_truncate(c, 52)).unwrap_or_default()))
                        .children(v.bytes.map(|b| line(texts().done, tv::bytes_text(b))))
                        .children(v.pace.eta_secs.map(|s| line(texts().left, crate::status_center::fmt_duration(s as f32)))),
                )
            })
            .into_any_element()
    }
}

impl Render for ProgressWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        let host = cx.global::<Host>();
        let details = host.details;
        let rows = rows(&self.ops, &host.closed, cx);
        let title = if rows.is_empty() { self.title.clone() } else { title_of(&rows) };
        if title != self.title {
            window.set_window_title(&title);
            self.title = title.clone();
        }
        let running = rows.iter().any(|v| v.phase == OpPhase::Running);
        let toggle = h_flex()
            .id("pw-details")
            .gap_1p5()
            .items_center()
            .text_xs()
            .cursor_pointer()
            .text_color(p.text_secondary)
            .hover(|s| s.text_color(p.text))
            .child(Icon::new(if details { L::ChevronUp } else { L::ChevronDown }).size(icon::XS))
            .child(if details { texts().less } else { texts().more })
            .on_click(cx.listener(|_, _, _, cx| {
                let host = cx.global_mut::<Host>();
                host.details = !host.details;
                cx.notify();
            }));
        let height = window.viewport_size().height;
        let mut list = v_flex().px_4().pb_3().gap_3();
        for (i, v) in rows.iter().enumerate() {
            if i > 0 {
                list = list.child(div().h(px(1.)).w_full().bg(p.border));
            }
            list = list.child(self.row(v, details, host.graphs.get(&v.id), &p));
        }
        div()
            .size_full()
            .bg(if p.window_bg.a >= 1.0 { p.window_bg } else { p.card_bg })
            .text_color(p.text)
            .font_family(cx.global::<rf_ui::Theme>().font_family.clone())
            .child(
                v_flex()
                    .relative()
                    .w_full()
                    .child(p.title_bar(theme::TITLEBAR_H, div().px_1().text_xs().child(title)))
                    .child(list.when(running, |d| d.child(toggle)))
                    // the window is as high as what it says
                    .child(
                        canvas(
                            move |b, window, _| {
                                let h = b.size.height.ceil();
                                if (f32::from(h) - f32::from(height)).abs() > 1. {
                                    window.on_next_frame(move |w, _| w.resize(size(px(WIDTH), h)));
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    // (not `use super::*`: the toolkit's glob brings an attribute named `test` that shadows the real one)
    use super::{Graph, has_row};
    use rf_core::transfer::{Outcome, Stage};

    #[test]
    fn a_row_stays_while_it_has_something_to_say() {
        assert!(has_row(Stage::Running, None));
        assert!(has_row(Stage::Asking, None));
        assert!(!has_row(Stage::Hidden, None), "a short operation never opens the window");
        assert!(has_row(Stage::Result(Outcome::Done), Some(100)));
        assert!(!has_row(Stage::Result(Outcome::Done), Some(2000)));
        assert!(!has_row(Stage::Result(Outcome::Cancelled), Some(0)));
        assert!(has_row(Stage::Result(Outcome::Failed), Some(3_600_000)), "a failure waits to be read");
    }

    #[test]
    fn the_graph_goes_by_what_is_done_and_leaves_pauses_out() {
        let mut g = Graph::default();
        for i in 0..=5u64 {
            g.note(i as f64, (i * 100, 1000), false);
        }
        assert_eq!(g.points.len(), 5);
        assert_eq!(g.points.last(), Some(&(0.5, 100.)));
        // an hour's pause, then on at the same speed: no dip
        g.note(6., (500, 1000), true);
        g.note(3600., (500, 1000), false);
        g.note(3601., (600, 1000), false);
        assert_eq!(g.points.last(), Some(&(0.6, 100.)));
        // a disk that stops answering brings the last point down, without a new one
        g.note(3602., (600, 1000), false);
        assert_eq!((g.points.len(), g.points.last().unwrap().1), (6, 50.));
        let (line, level) = g.curve(0.6).unwrap();
        assert_eq!((line[0].0, line.last().unwrap().0), (0., 0.6));
        assert!(line.iter().all(|p| (0. ..=0.75).contains(&p.1)) && level < line[1].1);
        assert!(Graph::default().curve(0.3).is_none());
    }

    #[test]
    fn with_the_window_nothing_is_drawn_in_the_others_and_the_dialog_asks() {
        use crate::settings::TransferProgress::Window;
        use crate::transfer_view::{Surface, question_in_dialog, surface};
        assert!(surface(Window, true, false) == Surface::Nothing && surface(Window, false, false) == Surface::Nothing);
        assert!(question_in_dialog(Window, false, true));
    }

    #[test]
    fn the_choice_is_kept_in_the_file_and_is_not_the_default() {
        use crate::settings::{Settings, TransferProgress};
        assert_eq!(Settings::default().transfer_progress, TransferProgress::StatusBar);
        assert_eq!(Settings::parse_migrated("transfer_progress = \"window\"\n").unwrap().transfer_progress, TransferProgress::Window);
    }
}
