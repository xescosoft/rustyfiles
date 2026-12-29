//! The switches of our brands, on the page where the program takes File Explorer's place and in the first start's question. The parts
//! they turn are the original's own (`run_mode`, the theme folders); only the choosing is ours:
//! * "always on": the program starts with Windows, opens folders and Win+E, and its Dock stands in for the taskbar. Off, folders are
//!   Explorer's again and a Dock that is switched on is there only while a window of the program is open;
//! * the W11 style (`brands/themes/w11`), close to Windows 11, and light windows over Remote Desktop.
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
    remote: &'static str,
    remote_why: &'static str,
    battery: &'static str,
    battery_why: &'static str,
}

const CA: Texts = Texts {
    always: "Activa permanentment",
    always_on: "S'obre amb Windows i fa la feina de l'Explorador: carpetes, Win+E i barra de tasques. L'Explorador queda per sota, sense que es vegi, perquè Windows el necessita.",
    always_off: "Ara les carpetes són de l'Explorador, i el Dock, si està activat, només hi és mentre el programa està obert. Activa-ho perquè s'obri amb Windows i ocupi el lloc de l'Explorador.",
    always_ask: "Activa permanentment, amb barra de tasques pròpia",
    look: "Estil W11",
    look_why: "Colors, lateral, cerca, mides i Dock com els de Windows 11. En desactivar-ho tornen els teus ajustos.",
    look_ask: "Estil W11, semblant a Windows 11",
    remote: "Lleuger per Escriptori remot",
    remote_why: "Sense transparències ni animacions mentre la sessió és remota.",
    battery: "Bateria com la de Windows 11",
    battery_why: "S'omple segons la càrrega: verda si carrega, groga si en queda poca o estalvia, vermella si s'acaba. Només en ordinadors amb bateria.",
};

const ES: Texts = Texts {
    always: "Activar permanentemente",
    always_on: "Se abre con Windows y hace el trabajo del Explorador: carpetas, Win+E y barra de tareas. El Explorador queda por debajo, sin verse, porque Windows lo necesita.",
    always_off: "Ahora las carpetas son del Explorador, y el Dock, si está activado, solo está mientras el programa está abierto. Actívalo para que se abra con Windows y ocupe el lugar del Explorador.",
    always_ask: "Activar permanentemente, con barra de tareas propia",
    look: "Estilo W11",
    look_why: "Colores, lateral, búsqueda, tamaños y Dock como los de Windows 11. Al desactivarlo vuelven tus ajustes.",
    look_ask: "Estilo W11, parecido a Windows 11",
    remote: "Ligero por Escritorio remoto",
    remote_why: "Sin transparencias ni animaciones mientras la sesión es remota.",
    battery: "Batería como la de Windows 11",
    battery_why: "Se llena según la carga: verde si carga, amarilla si queda poca o ahorra, roja si se acaba. Solo en ordenadores con batería.",
};

const EN: Texts = Texts {
    always: "Always on",
    always_on: "Starts with Windows and does File Explorer's work: folders, Win+E and the taskbar. File Explorer stays underneath, out of sight, because Windows needs it.",
    always_off: "Folders are File Explorer's now, and the Dock, if it is on, is there only while the program is open. Turn this on to start with Windows and take File Explorer's place.",
    always_ask: "Always on, with its own taskbar",
    look: "W11 style",
    look_why: "Colours, sidebar, search, sizes and Dock like Windows 11's. Turning it off brings your settings back.",
    look_ask: "W11 style, close to Windows 11",
    remote: "Light over Remote Desktop",
    remote_why: "No transparency or animations while the session is remote.",
    battery: "Battery like Windows 11's",
    battery_why: "Filled as far as its charge: green while charging, yellow when low or saving, red when nearly empty. Only on computers with a battery.",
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

// ---------------------------------------------------------------- the W11 style

/// The theme folder's name. The look's first edition had the other one.
const LOOK: &str = "W11";
const LOOK_1: &str = "Familiar";
/// Raised whenever `settings.toml` or the theme changes: who has the look on gets it with the next start.
const EDITION: u8 = 2;
/// The Start button's picture, in the theme's folder.
const START: &str = "start.svg";
const LOOK_THEME: &str = include_str!("../../../brands/themes/w11/theme.toml");
const LOOK_SETTINGS: &str = include_str!("../../../brands/themes/w11/settings.toml");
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

/// The user's own values, to be given back when the look goes. Those kept at an earlier start of the look win: what the settings hold
/// now is the look's (the program was updated to a newer edition, or another theme was picked meanwhile, which used to lose them).
fn own_values(now: toml::Table, kept: Option<toml::Table>) -> toml::Table {
    let mut own = now;
    own.extend(kept.unwrap_or_default());
    own
}

fn set_look(on: bool, cx: &mut App) {
    let (Some(themes), Some(before)) = (crate::themes::dir(), settings::app_dir().map(|d| d.join(BEFORE))) else { return };
    let s = cx.global::<Settings>();
    let mut look = look_values();
    if on && rf_brand::SMALL_LOGO.is_some() {
        // the brand's own picture on the Start button: the original's four squares are too near Windows' logo
        look.insert("dock_start_icon".into(), themes.join(LOOK).join(START).to_string_lossy().into_owned().into());
    }
    let theme_now = s.theme_folder.clone();
    let mut own = values_of(s, &look);
    own.insert("theme_folder".into(), theme_now.clone().into());
    cx.spawn(async move |cx| {
        let values = cx
            .background_executor()
            .spawn(async move {
                let kept = std::fs::read_to_string(&before).ok().and_then(|t| toml::from_str::<toml::Table>(&t).ok());
                if on {
                    let folder = themes.join(LOOK);
                    std::fs::create_dir_all(&folder)?;
                    std::fs::write(folder.join("theme.toml"), LOOK_THEME)?;
                    if let Some(logo) = rf_brand::SMALL_LOGO {
                        std::fs::write(folder.join(START), logo)?;
                    }
                    std::fs::write(&before, toml::to_string(&own_values(own, kept)).unwrap_or_default())?;
                    // the folder of the first edition, if it holds nothing but what we put there
                    let old = themes.join(LOOK_1);
                    let _ = std::fs::remove_file(old.join("theme.toml"));
                    let _ = std::fs::remove_dir(old);
                    return Ok(look);
                }
                let _ = std::fs::remove_file(&before);
                // (without the file, the defaults: the look is not left half on)
                Ok::<_, std::io::Error>(kept.unwrap_or_else(|| values_of(&Settings::default(), &look)))
            })
            .await;
        let _ = cx.update(|cx| match values {
            Ok(mut values) => {
                let theme = match values.remove("theme_folder") {
                    _ if on => LOOK.to_string(),
                    // (another theme picked while the look was on is the user's choice: it stays)
                    _ if !is_look(&theme_now) => theme_now,
                    Some(toml::Value::String(theme)) => theme,
                    _ => String::new(),
                };
                settings::update(cx, |s| {
                    if let Some(new) = with(s, &values) {
                        *s = new;
                    }
                    s.w11_look = if on { EDITION } else { 0 };
                });
                crate::theme_bundle::select(theme, cx);
            }
            Err(e) => log::warn!("the W11 style could not be written: {e}"),
        });
    })
    .detach();
}

fn is_look(theme: &str) -> bool {
    theme == LOOK || theme == LOOK_1
}

/// The look is on. Its first edition, "Familiar", had no mark in the settings but its theme.
fn look_on(s: &Settings) -> bool {
    s.w11_look != 0 || s.theme_folder == LOOK_1
}

/// With the first window: a look put on by an earlier version of the program gets what is new in it; and from here on the session is
/// watched for Remote Desktop.
pub(crate) fn keep_look(cx: &mut App) {
    static ONCE: AtomicBool = AtomicBool::new(false);
    if !rf_brand::BRANDED || !decides() || ONCE.swap(true, Relaxed) {
        return;
    }
    let s = cx.global::<Settings>();
    if look_on(s) && s.w11_look < EDITION {
        set_look(true, cx);
    }
    watch_session(cx);
}

/// The light windows of Remote Desktop come and go with the connection: Windows moves the same session from the desk to the network.
fn watch_session(cx: &mut App) {
    cx.spawn(async move |cx| {
        let mut was = settings::light_session();
        loop {
            cx.background_executor().timer(std::time::Duration::from_secs(3)).await;
            let now = settings::light_session();
            if now != was {
                was = now;
                let _ = cx.update(session_changed);
            }
        }
    })
    .detach();
}

fn session_changed(cx: &mut App) {
    settings::follow_system_motion(cx);
    settings::apply_window_theme(cx);
    cx.refresh_windows();
}

// ---------------------------------------------------------------- where they are shown

/// The battery's switch on the Dock's tray page (`dock_battery_w11`). One drawing at a time: the block would hide this one.
pub(crate) fn battery_card(p: &Palette, s: &Settings) -> AnyElement {
    let t = texts();
    let on = s.dock_battery_w11 && !s.dock_battery_block;
    let flip = move |_: &mut Window, cx: &mut App| {
        settings::update(cx, |s| {
            s.dock_battery_w11 = !on;
            s.dock_battery_block &= on;
        });
    };
    card(p, L::BatteryLow, t.battery, Some(t.battery_why), switch("fork-battery", p, on, flip))
}

/// The W11 style's switch: here, and first on the page of the themes, where people look for it.
pub(crate) fn look_card(p: &Palette, s: &Settings) -> AnyElement {
    let (t, on) = (texts(), look_on(s));
    card(p, L::Palette, t.look, Some(t.look_why), switch("fork-look", p, on, move |_, cx| set_look(!on, cx)))
}

/// The same in the menu of the window's corner, two clicks from any folder.
pub(crate) fn look_item(cx: &App) -> Option<crate::fluent_menu::Item> {
    use crate::fluent_menu::{Item, MenuIcon};
    let on = look_on(cx.global::<Settings>());
    rf_brand::BRANDED.then(|| Item::action(texts().look, MenuIcon::Lucide(L::Palette), move |_, cx| set_look(!on, cx)).checked(on))
}

/// The cards on top of the "Replace File Explorer" page.
pub(crate) fn cards(p: &Palette, s: &Settings) -> Vec<AnyElement> {
    if !rf_brand::BRANDED {
        return Vec::new();
    }
    let t = texts();
    let (mode, facts, _) = run_mode_now(s);
    let on = is_always(mode, facts.start_with_windows);
    let mut v = Vec::new();
    // (a portable copy that can go away may not open folders, `run_mode::can_choose`)
    if on || crate::run_mode::can_choose(Mode::WithDock, &facts, rf_win::portable::can_go_away()) {
        let line = if on { t.always_on } else { t.always_off };
        v.push(card(p, L::Power, t.always, Some(line), switch("fork-always", p, on, move |window, cx| set_always(!on, window, cx))));
    }
    v.push(look_card(p, s));
    let light = s.remote_light;
    let flip = move |_: &mut Window, cx: &mut App| {
        settings::update(cx, |s| s.remote_light = !light);
        session_changed(cx);
    };
    v.push(card(p, L::Monitor, t.remote, Some(t.remote_why), switch("fork-remote", p, light, flip)));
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

    /// What the user had before the first edition comes back after an update, also what only the newer edition changes.
    #[test]
    fn the_users_own_values_outlive_an_update_and_another_theme() {
        let first: toml::Table = toml::from_str("dock_icon_gap = 7\ntheme_folder = \"\"").unwrap();
        let now: toml::Table = toml::from_str("dock_icon_gap = 18\nthis_pc_opens_home = true\ntheme_folder = \"Familiar\"").unwrap();
        let own = own_values(now.clone(), Some(first));
        assert_eq!(own["dock_icon_gap"].as_integer(), Some(7));
        assert_eq!(own["this_pc_opens_home"].as_bool(), Some(true));
        assert_eq!(own["theme_folder"].as_str(), Some(""));
        assert_eq!(own_values(now.clone(), None), now);
        assert!(look_on(&Settings { theme_folder: LOOK_1.into(), ..Default::default() }) && !look_on(&Settings::default()));
        assert!(look_on(&Settings { w11_look: EDITION, theme_folder: "Other".into(), ..Default::default() }));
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
