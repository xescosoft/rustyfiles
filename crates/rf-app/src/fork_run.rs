//! Two switches of our brands, on the page where the program takes File Explorer's place and in the first start's question. The parts
//! they turn are the original's own (`run_mode`, the theme folders); only the choosing is ours:
//! * "always on": the program starts with Windows, opens folders and Win+E, and its Dock stands in for the taskbar. Off, folders are
//!   Explorer's again and a Dock that is switched on is there only while a window of the program is open;
//! * the Familiar look (`brands/themes/familiar`), close to Windows 11.
//!
//! Explorer's process stays underneath either way: Windows' own Settings, dialogs and Store apps need it.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use gpui::{AnyElement, App, Window};
use rf_ui::IconName as L;

use crate::run_mode::Mode;
use crate::settings::{self, Settings};
use crate::settings_view::{apply_run_plan, card, run_mode_now, switch};
use crate::theme::Palette;

struct Texts {
    always: &'static str,
    always_on: &'static str,
    always_off: &'static str,
    /// (one line in a narrow box, cut at about 53 letters)
    always_ask: &'static str,
    look: &'static str,
    look_why: &'static str,
    look_ask: &'static str,
}

const CA: Texts = Texts {
    always: "Activa permanentment",
    always_on: "S'obre amb Windows i fa la feina de l'Explorador: carpetes, Win+E i barra de tasques. L'Explorador queda per sota, sense que es vegi, perquè Windows el necessita.",
    always_off: "Ara les carpetes són de l'Explorador, i el Dock, si està activat, només hi és mentre el programa està obert. Activa-ho perquè s'obri amb Windows i ocupi el lloc de l'Explorador.",
    always_ask: "Activa permanentment, amb barra de tasques pròpia",
    look: "Aspecte familiar",
    look_why: "Colors, mides i Dock semblants a Windows 11. En desactivar-ho tornen els teus ajustos.",
    look_ask: "Aspecte familiar, semblant a Windows 11",
};

const ES: Texts = Texts {
    always: "Activar permanentemente",
    always_on: "Se abre con Windows y hace el trabajo del Explorador: carpetas, Win+E y barra de tareas. El Explorador queda por debajo, sin verse, porque Windows lo necesita.",
    always_off: "Ahora las carpetas son del Explorador, y el Dock, si está activado, solo está mientras el programa está abierto. Actívalo para que se abra con Windows y ocupe el lugar del Explorador.",
    always_ask: "Activar permanentemente, con barra de tareas propia",
    look: "Aspecto familiar",
    look_why: "Colores, tamaños y Dock parecidos a Windows 11. Al desactivarlo vuelven tus ajustes.",
    look_ask: "Aspecto familiar, parecido a Windows 11",
};

const EN: Texts = Texts {
    always: "Always on",
    always_on: "Starts with Windows and does File Explorer's work: folders, Win+E and the taskbar. File Explorer stays underneath, out of sight, because Windows needs it.",
    always_off: "Folders are File Explorer's now, and the Dock, if it is on, is there only while the program is open. Turn this on to start with Windows and take File Explorer's place.",
    always_ask: "Always on, with its own taskbar",
    look: "Familiar look",
    look_why: "Colours, sizes and Dock close to Windows 11. Turning it off brings your settings back.",
    look_ask: "Familiar look, close to Windows 11",
};

fn texts() -> &'static Texts {
    match crate::i18n::active().code() {
        "ca" => &CA,
        "es-ES" | "es-419" => &ES,
        _ => &EN,
    }
}

// ---------------------------------------------------------------- always on

/// Whether the Dock outlives the program's windows: only while the program has File Explorer's place.
fn stays(s: &Settings, default_fm: bool) -> bool {
    default_fm && s.catch_explorer_windows && s.run_in_background
}

/// No window is open and the Dock goes with them: nothing starts it until one opens (`dock::control` asks before every start).
static ASLEEP: AtomicBool = AtomicBool::new(false);

pub(crate) fn asleep() -> bool {
    ASLEEP.load(Relaxed)
}

/// Only the program's main process decides about the Dock (not an Open / Save window of another program, nor a helper).
fn decides() -> bool {
    rf_brand::BRANDED && !crate::background::side_process() && !crate::background::one_shot() && std::env::args().nth(1).as_deref() != Some("--pick")
}

/// The start at sign-in, before anything is loaded: whether the Dock waits for the first window.
pub(crate) fn asleep_at_sign_in(s: &Settings) -> bool {
    if decides() && !stays(s, rf_win::default_fm::is_enabled(rf_win::default_fm::CLASSES)) {
        ASLEEP.store(true, Relaxed);
    }
    asleep()
}

/// The last window has closed. Without Explorer the Dock is the only taskbar there is: it stays.
pub(crate) fn last_window_gone(cx: &App) {
    let s = cx.global::<Settings>();
    if decides() && !stays(s, crate::DEFAULT_FM.load(Relaxed)) && crate::dock::parts::host_wanted(s) && rf_win::engine_guard::shell_present() {
        ASLEEP.store(true, Relaxed);
        // (here and now: this process may be about to end)
        crate::dock::control::stop_now();
    }
}

/// A window opens while none was open.
pub(crate) fn first_window(cx: &App) {
    if ASLEEP.swap(false, Relaxed) {
        crate::dock::control::start_if_wanted(cx.global::<Settings>());
    }
}

fn is_always(mode: Option<Mode>, starts_with_windows: bool) -> bool {
    matches!(mode, Some(Mode::WithDock | Mode::Shell)) && starts_with_windows
}

fn set_always(on: bool, window: &mut Window, cx: &mut App) {
    let (_, now, guard) = run_mode_now(cx.global::<Settings>());
    let running_as_shell = rf_win::shellhost::mode::detect() == rf_win::shellhost::ShellMode::Shell;
    let mut plan = crate::run_mode::plan(if on { Mode::WithDock } else { Mode::Beside }, &now, running_as_shell);
    if !on {
        // the Dock's own switch is left as it is: it now comes and goes with the windows
        plan.dock = None;
        plan.start_with_windows = now.start_with_windows.then_some(false);
    }
    apply_run_plan(plan, guard, window, cx);
}

/// The rest of "always on", after the first start's question has already made the program the file manager.
fn add_dock_and_start(cx: &mut App) {
    settings::update(cx, |s| {
        s.dock_enabled = true;
        s.desktop_only = false;
        s.run_in_background = true;
    });
    std::thread::spawn(|| {
        let Ok(exe) = std::env::current_exe().map(|e| rf_win::package::launch_path(&e)) else { return };
        if let Err(e) = rf_win::dialogs::set_start_with_windows(&exe, true) {
            log::warn!("always on, start with Windows: {e}");
        }
    });
}

// ---------------------------------------------------------------- the Familiar look

const LOOK: &str = "Familiar";
const LOOK_THEME: &str = include_str!("../../../brands/themes/familiar/theme.toml");
const LOOK_SETTINGS: &str = include_str!("../../../brands/themes/familiar/settings.toml");
/// The user's own values of what the look changes, in the settings folder while it is on.
const BEFORE: &str = "familiar-before.toml";
/// Set, and given back, by the theme folder itself (its `[appearance]`, `theme_bundle`).
const BY_THEME: [&str; 5] = ["theme_folder", "backdrop", "menu_material", "accent_active_tab", "accent_address_bar"];

fn look_values() -> toml::Table {
    let mut t: toml::Table = toml::from_str(LOOK_SETTINGS).unwrap_or_default();
    t.retain(|k, _| !BY_THEME.iter().any(|b| k == *b));
    t
}

/// `s` with the values of `over` in it.
fn with(s: &Settings, over: &toml::Table) -> Option<Settings> {
    let mut t = toml::Table::try_from(s).ok()?;
    t.extend(over.clone());
    Settings::parse_lenient(&toml::to_string(&t).ok()?).ok()
}

/// What `s` has for each of `keys`.
fn values_of(s: &Settings, keys: &toml::Table) -> toml::Table {
    let mut t = toml::Table::try_from(s).unwrap_or_default();
    t.retain(|k, _| keys.contains_key(k));
    t
}

fn set_look(on: bool, cx: &mut App) {
    let (Some(themes), Some(before)) = (crate::themes::dir(), settings::app_dir().map(|d| d.join(BEFORE))) else { return };
    let look = look_values();
    let mut own = values_of(cx.global::<Settings>(), &look);
    own.insert("theme_folder".into(), cx.global::<Settings>().theme_folder.clone().into());
    cx.spawn(async move |cx| {
        let values = cx
            .background_executor()
            .spawn(async move {
                if on {
                    let folder = themes.join(LOOK);
                    std::fs::create_dir_all(&folder)?;
                    std::fs::write(folder.join("theme.toml"), LOOK_THEME)?;
                    std::fs::write(&before, toml::to_string(&own).unwrap_or_default())?;
                    return Ok(look);
                }
                // (without the file, the defaults: the look is not left half on)
                let kept = std::fs::read_to_string(&before).ok().and_then(|t| toml::from_str(&t).ok());
                let _ = std::fs::remove_file(&before);
                Ok::<_, std::io::Error>(kept.unwrap_or_else(|| values_of(&Settings::default(), &look)))
            })
            .await;
        let _ = cx.update(|cx| match values {
            Ok(mut values) => {
                let theme = match values.remove("theme_folder") {
                    _ if on => LOOK.to_string(),
                    Some(toml::Value::String(theme)) => theme,
                    _ => String::new(),
                };
                settings::update(cx, |s| {
                    if let Some(new) = with(s, &values) {
                        *s = new;
                    }
                });
                crate::theme_bundle::select(theme, cx);
            }
            Err(e) => log::warn!("the Familiar look could not be written: {e}"),
        });
    })
    .detach();
}

// ---------------------------------------------------------------- where they are shown

/// The cards on top of the "Replace File Explorer" page.
pub(crate) fn cards(p: &Palette, s: &Settings) -> Vec<AnyElement> {
    if !rf_brand::BRANDED {
        return Vec::new();
    }
    let t = texts();
    let (mode, facts, _) = run_mode_now(s);
    let on = is_always(mode, facts.start_with_windows);
    let look = s.theme_folder == LOOK;
    let mut v = Vec::new();
    // (a portable copy that can go away may not open folders, `run_mode::can_choose`)
    if on || crate::run_mode::can_choose(Mode::WithDock, &facts, rf_win::portable::can_go_away()) {
        let line = if on { t.always_on } else { t.always_off };
        v.push(card(p, L::Power, t.always, Some(line), switch("fork-always", p, on, move |window, cx| set_always(!on, window, cx))));
    }
    v.push(card(p, L::Palette, t.look, Some(t.look_why), switch("fork-look", p, look, move |_, cx| set_look(!look, cx))));
    v
}

/// The two boxes of the first start's question, both unticked: each changes how Windows looks from then on.
#[derive(Clone, Default)]
pub(crate) struct FirstStart {
    always: std::rc::Rc<std::cell::Cell<bool>>,
    look: std::rc::Rc<std::cell::Cell<bool>>,
}

impl FirstStart {
    pub(crate) fn checks(&self) -> Vec<crate::prompt::Check> {
        if !rf_brand::BRANDED {
            return Vec::new();
        }
        let t = texts();
        [(t.always_ask, &self.always), (t.look_ask, &self.look)]
            .map(|(label, on)| crate::prompt::Check { label: label.into(), note: "".into(), on: on.clone() })
            .into()
    }

    /// The question was answered with Yes: the program is already the file manager.
    pub(crate) fn apply(&self, cx: &mut App) {
        if self.always.get() {
            add_dock_and_start(cx);
        }
        if self.look.get() {
            set_look(true, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every line of the look is a setting this version knows, with a value it takes: a misspelt one would be dropped in silence.
    #[test]
    fn the_look_sets_every_value_it_names_and_gives_the_users_back() {
        let look = look_values();
        assert!(look.len() > 25 && !look.contains_key("dock_enabled"), "the look never turns the Dock on");
        let own = Settings { dock_enabled: true, show_statusbar: false, dock_icon_gap: 7, ..Default::default() };
        let before = values_of(&own, &look);
        let on = with(&own, &look).unwrap();
        assert_eq!(values_of(&on, &look), look);
        assert!(on.dock_enabled);
        let back = with(&on, &before).unwrap();
        assert_eq!(toml::Table::try_from(&back).unwrap(), toml::Table::try_from(&own).unwrap());
    }

    #[test]
    fn the_look_is_a_theme_with_both_palettes() {
        assert!(crate::themes::parse(LOOK_THEME).unwrap().has_both_palettes());
        assert!(crate::themes_market::valid_id(LOOK));
    }

    #[test]
    fn the_dock_outlives_the_windows_only_in_explorers_place() {
        let s = Settings { catch_explorer_windows: true, run_in_background: true, dock_enabled: true, ..Default::default() };
        assert!(stays(&s, true));
        assert!(!stays(&s, false), "folders are Explorer's");
        assert!(!stays(&Settings { run_in_background: false, ..s.clone() }, true));
        assert!(is_always(Some(Mode::WithDock), true) && is_always(Some(Mode::Shell), true));
        assert!(!is_always(Some(Mode::WithDock), false) && !is_always(Some(Mode::Instead), true) && !is_always(None, true));
    }
}
