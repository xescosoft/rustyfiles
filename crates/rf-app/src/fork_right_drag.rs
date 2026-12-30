//! A press of the right button on an item where the menu used to open at once: the desktop's icons, the other columns of the Columns
//! view, Home's recent items. As in File Explorer, the button let go where it went down opens the menu, and a move with it held drags
//! the item, so that the drop asks (Copy here, Move here, Create shortcuts here). The folder's own list did this already
//! (`FolderView::right_press`), with the same distance.

#[cfg(windows)]
use std::path::Path;
use std::path::PathBuf;

use gpui::{MouseButton, Pixels, Point, px};
#[cfg(windows)]
use {
    crate::fluent_menu::{self, Item, MenuIcon},
    gpui::{App, AsyncApp},
    rf_win::ctxmenu::{self, ShellItem},
    std::{rc::Rc, time::Duration},
};

/// How far the pointer goes with the button held before it is a drag, as in the folder's own list.
const FAR: f32 = 8.;

/// What a move of the pointer makes of the press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Wait,
    Drag,
    /// The button is up and nobody told us (let go over another window).
    Over,
}

pub(crate) fn step(from: Point<Pixels>, now: Point<Pixels>, held: Option<MouseButton>) -> Step {
    if held != Some(MouseButton::Right) {
        Step::Over
    } else if (now - from).x.abs() + (now - from).y.abs() > px(FAR) {
        Step::Drag
    } else {
        Step::Wait
    }
}

/// The press on an item outside the folder's own list.
pub(crate) struct SidePress {
    pub at: Point<Pixels>,
    pub item: PathBuf,
    /// Its column and its name there, for the menu (`None`: a recent item of Home).
    pub column: Option<(PathBuf, String)>,
    /// It can be handed over by its path alone (nothing inside an archive or on a server).
    pub drags: bool,
}

impl SidePress {
    pub fn step(&self, now: Point<Pixels>, held: Option<MouseButton>) -> Step {
        match step(self.at, now, held) {
            Step::Drag if !self.drags => Step::Wait,
            s => s,
        }
    }
}

/// The icon of one of the menu's own rows: none with the Windows 11 style, as in Windows.
#[cfg(windows)]
pub(crate) fn icon(icon: rf_ui::IconName) -> MenuIcon {
    if crate::settings::w11_look() { MenuIcon::None } else { MenuIcon::Lucide(icon) }
}

/// How long the menu waits for what other programs add to it. After that it opens without them.
#[cfg(windows)]
const PROGRAMS: Duration = Duration::from_millis(1500);

/// The shell's menu of one program, let go once no row needs it.
#[cfg(windows)]
struct Session(u64);

#[cfg(windows)]
impl Drop for Session {
    fn drop(&mut self) {
        let id = self.0;
        rf_win::sta::run_menu(move |_| ctxmenu::release(id));
    }
}

/// The rows other programs have for `sources` let go in `dest` (WinRAR's submenu), and the line under them; they stand first, as in
/// Windows. Asked while the drag ends; nothing where only we know the items or the folder (an archive's inside, a server, a phone).
#[cfg(windows)]
pub(crate) fn ask_programs(sources: &[PathBuf], dest: &Path, cx: &App) -> impl AsyncFnOnce(&mut AsyncApp) -> Vec<Item> + use<> {
    let ours_only = crate::archive_view::dropped_from_inside(sources)
        || sources.iter().map(PathBuf::as_path).chain([dest]).any(|p| rf_win::ftp::is_remote(p) || rf_win::shellfolder::is_namespace_name(&p.to_string_lossy()));
    let (tx, rx) = futures::channel::oneshot::channel();
    if !ours_only {
        let (sources, dest) = (sources.to_vec(), dest.to_path_buf());
        rf_win::sta::run_menu(move |_| {
            // (nobody waits any more: the sessions end here)
            if let Err(late) = tx.send(ctxmenu::fork_drop::build(&sources, &dest)) {
                late.into_iter().for_each(|(id, _)| ctxmenu::release(id));
            }
        });
    }
    let limit = cx.background_executor().timer(PROGRAMS);
    let dest = dest.to_path_buf();
    async move |cx| {
        futures::pin_mut!(limit);
        let found = match futures::future::select(rx, limit).await {
            futures::future::Either::Left((found, _)) => found.unwrap_or_default(),
            futures::future::Either::Right(_) => {
                log::warn!("drop menu: the other programs' commands did not come in time");
                Vec::new()
            }
        };
        cx.update(|cx| found.into_iter().flat_map(|(id, rows)| shell_rows(&Rc::new(Session(id)), &rows, &dest, cx)).collect())
    }
}

#[cfg(windows)]
fn shell_rows(session: &Rc<Session>, rows: &[ShellItem], dest: &Path, cx: &mut App) -> Vec<Item> {
    rows.iter()
        .map(|it| {
            if it.separator {
                return Item::Separator;
            }
            let icon = it.icon.as_ref().map_or(MenuIcon::None, |i| fluent_menu::shell_menu_icon(i, cx));
            if !it.children.is_empty() {
                return Item::sub(it.label.clone(), icon, shell_rows(session, &it.children, dest, cx)).mnemonic(it.mnemonic);
            }
            let (session, id, dest) = (session.clone(), it.id, dest.to_path_buf());
            Item::action(it.label.clone(), icon, move |_, cx| run(&session, id, &dest, cx)).enabled(it.enabled).checked(it.checked).mnemonic(it.mnemonic)
        })
        .collect()
}

/// Runs a program's command, then reads the folder again (a folder that is not watched would not show what it made).
#[cfg(windows)]
fn run(session: &Rc<Session>, id: u32, dest: &Path, cx: &mut App) {
    let (held, dest, number) = (session.clone(), dest.to_path_buf(), session.0);
    let (tx, rx) = futures::channel::oneshot::channel();
    rf_win::sta::run_menu(move |owner| {
        let mut at = windows::Win32::Foundation::POINT::default();
        let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut at) };
        if let Err(e) = ctxmenu::invoke(owner, number, id, (at.x, at.y)) {
            log::warn!("drop menu: {e:#}");
        }
        let _ = tx.send(crate::status_center::within(&[dest]));
    });
    cx.spawn(async move |cx| {
        let touched = rx.await;
        drop(held);
        if let Ok(touched) = touched {
            cx.update(|cx| crate::workspace::reread_touched(&touched, cx));
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::point;

    #[test]
    fn a_right_press_becomes_a_drag_only_when_it_moves_with_the_button_held() {
        let at = point(px(100.), px(100.));
        let right = Some(MouseButton::Right);
        assert_eq!(step(at, point(px(103.), px(104.)), right), Step::Wait, "a hand that shakes still gets the menu");
        assert_eq!(step(at, point(px(106.), px(97.)), right), Step::Drag, "any direction counts");
        assert_eq!(step(at, point(px(150.), px(100.)), None), Step::Over);
        assert_eq!(step(at, point(px(150.), px(100.)), Some(MouseButton::Left)), Step::Over);
    }

    #[test]
    fn what_has_to_be_fetched_first_keeps_its_menu_and_is_not_dragged() {
        let press = |drags| SidePress { at: point(px(0.), px(0.)), item: "x".into(), column: None, drags };
        let far = point(px(40.), px(0.));
        assert_eq!(press(true).step(far, Some(MouseButton::Right)), Step::Drag);
        assert_eq!(press(false).step(far, Some(MouseButton::Right)), Step::Wait);
        assert_eq!(press(false).step(far, None), Step::Over);
    }
}
