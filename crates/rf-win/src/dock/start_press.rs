//! The press on the Start button when Windows' own Start menu is to open (this fork).
//!
//! The dock used to send the Windows key and nothing more. Windows drops keys a program sends while the window in front belongs to a
//! program run as administrator (UIPI), and `SendInput` says that all went well: the button did nothing until another window, such as
//! the desktop, was clicked. So the menu is asked for in the way that does not depend on the window in front: the command that
//! Explorer's own taskbar answers (`SC_TASKLIST`). The key stays the first choice, as it opens the menu on the screen in use; the
//! command comes when the key cannot arrive, or did not.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// How long the key has to open or close the menu before the command is sent. Start comes in a fifth of a second; a slow machine
/// takes longer, and a command sent too early would close what the key has just opened.
const WAIT: Duration = Duration::from_millis(900);
const LOOK_EVERY: Duration = Duration::from_millis(60);

/// The last press: an older one stops waiting, or its command would undo this one.
static PRESS: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    Wait,
    Done,
    Command,
}

/// What to do after the key went out. `before` and `now`: whether the menu is on the screen (`None`: Windows does not say, and then
/// nothing is sent, as it could close the menu).
fn next(before: Option<bool>, now: Option<bool>, waited: Duration) -> Next {
    match (before, now) {
        (Some(a), Some(b)) if a == b => if waited < WAIT { Next::Wait } else { Next::Command },
        _ => Next::Done,
    }
}

/// The user pressed the Start button: Windows' Start menu opens, or closes when it is open. Returns at once.
pub fn press() {
    let mine = PRESS.fetch_add(1, Ordering::Relaxed) + 1;
    // (here and not in the thread: the right to come to the front is this click's)
    let front = crate::window::foreground();
    allow_front();
    let spawned = std::thread::Builder::new().name("rf-start-press".into()).spawn(move || {
        if front != 0 && crate::cliphist::paste::target_is_higher_integrity(front) {
            log::info!("start button: the window in front runs as administrator, so the taskbar was asked instead of the key ({})", command());
            return;
        }
        let menu = Menu::new();
        let before = menu.open();
        if !super::triggers::start_menu() {
            log::warn!("start button: the Windows key was not accepted; the taskbar was asked ({})", command());
            return;
        }
        let sent = Instant::now();
        loop {
            std::thread::sleep(LOOK_EVERY);
            if PRESS.load(Ordering::Relaxed) != mine {
                return;
            }
            match next(before, menu.open(), sent.elapsed()) {
                Next::Wait => {}
                Next::Done => return,
                Next::Command => {
                    log::warn!("start button: the Windows key did nothing (in front: {}); the taskbar was asked ({})", front_program(front), command());
                    return;
                }
            }
        }
    });
    if spawned.is_err() {
        super::triggers::start_menu();
    }
}

/// The window's program and class, without its title: that can be private.
fn front_program(hwnd: isize) -> String {
    let all = crate::window::describe(hwnd);
    all.split(" '").next().unwrap_or_default().to_string()
}

/// Whether a window's description is the Start menu's or its search's: a second sign that it is open, as a command sent while it is
/// would close it.
fn is_start(described: &str) -> bool {
    ["StartMenuExperienceHost.exe[", "SearchHost.exe["].iter().any(|exe| described.split(" '").next().is_some_and(|d| d.contains(exe)))
}

fn allow_front() {
    use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
    // SAFETY: no pointers.
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}

/// Asks Explorer's taskbar for the menu. Whether the message was left with it.
fn command() -> bool {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, SC_TASKLIST, WM_SYSCOMMAND};
    // (Explorer's own: the tray host has a window of the same class)
    let Some(tray) = super::system::explorer_taskbar() else { return false };
    // SAFETY: a handle that is gone makes the call fail.
    unsafe { PostMessageW(Some(HWND(tray as *mut _)), WM_SYSCOMMAND, WPARAM(SC_TASKLIST as usize), LPARAM(0)) }.is_ok()
}

/// Whether the Start menu is on the screen, as Windows tells programs. For one thread.
struct Menu {
    visible: Option<windows::Win32::UI::Shell::IAppVisibility>,
    com: bool,
}

impl Menu {
    fn new() -> Menu {
        use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
        // SAFETY: a thread of our own; `drop` undoes it, after the interface is gone.
        unsafe {
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            Menu { visible: CoCreateInstance(&windows::Win32::UI::Shell::AppVisibility, None, CLSCTX_ALL).ok(), com }
        }
    }

    fn open(&self) -> Option<bool> {
        // SAFETY: a live interface of this thread.
        self.visible.as_ref().and_then(|v| unsafe { v.IsLauncherVisible() }.ok()).map(|b| b.as_bool() || is_start(&crate::window::describe(crate::window::foreground())))
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        self.visible = None;
        if self.com {
            // SAFETY: balances `new`.
            unsafe { windows::Win32::System::Com::CoUninitialize() };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_taskbar_is_asked_only_when_the_key_changed_nothing() {
        let (soon, late) = (Duration::from_millis(60), WAIT);
        assert_eq!(next(Some(false), Some(false), soon), Next::Wait);
        assert_eq!(next(Some(false), Some(true), soon), Next::Done, "opened");
        assert_eq!(next(Some(true), Some(false), late), Next::Done, "closed");
        assert_eq!(next(Some(false), Some(false), late), Next::Command);
        assert_eq!(next(None, None, late), Next::Done, "Windows does not say: a second toggle could close it");
        assert_eq!(next(Some(false), None, late), Next::Done);
    }

    #[test]
    fn the_menu_is_told_by_its_program_and_not_by_a_title() {
        assert!(is_start("0x1a StartMenuExperienceHost.exe[41] Windows.UI.Core.CoreWindow 'Start'"));
        assert!(is_start("0x1a SearchHost.exe[41] Windows.UI.Core.CoreWindow 'Search'"));
        assert!(!is_start("0x1a notepad.exe[7] Notepad 'SearchHost.exe[1] - notes'"));
    }

    #[test]
    fn windows_says_whether_the_menu_is_open() {
        // (a machine without a shell, such as a build server, has no answer)
        let menu = Menu::new();
        assert_eq!(menu.open().is_some(), menu.visible.is_some());
    }
}
