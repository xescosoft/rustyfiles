//! The switches of our brands, on the page where the program takes File Explorer's place and in the first start's question. The parts
//! they turn are the original's own (`run_mode`, the theme folders); only the choosing is ours:
//! * "always on": the program starts with Windows, opens folders and Win+E, and its Dock stands in for the taskbar. Off, folders are
//!   Explorer's again and a Dock that is switched on is there only while a window of the program is open;
//! * the styles (`brands/themes`), each with a list of settings of its own, and light windows over Remote Desktop.
//!
//! Explorer's process stays underneath either way: Windows' own Settings, dialogs and Store apps need it.

use std::path::Path;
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
    look_newer: &'static str,
    original: &'static str,
    original_why: &'static str,
    xescosoft: &'static str,
    xescosoft_why: &'static str,
    familiar: &'static str,
    familiar_why: &'static str,
    dock: &'static str,
    dock_why: &'static str,
    joined: &'static str,
    joined_why: &'static str,
    look_ask: &'static str,
    bar: &'static str,
    bar_why: &'static str,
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
    look_why: "Colors, lateral, cerca i mides com els de Windows 11. Activa també el Dock com el de Windows 11. En desactivar-ho tornen els teus ajustos.",
    look_newer: "En aquesta versió l'estil porta novetats. Desactiva'l i torna'l a activar per tenir-les.",
    original: "Estil original",
    original_why: "L'aspecte i la distribució de rustyfiles, d'Özer Güzel, amb els teus ajustos.",
    xescosoft: "Estil Xescosoft",
    xescosoft_why: "L'aspecte original amb les nostres millores: progrés en finestra, preguntes més clares i botó d'Inici blanc.",
    familiar: "Estil Familiar",
    familiar_why: "Colors i mides com els de Windows 11, amb les icones pròpies del programa. En desactivar-ho tornen els teus ajustos.",
    dock: "Dock com el de Windows 11",
    dock_why: "Barra plana i fosca o clara segons el tema, icones centrades i costat dret compacte. En desactivar-ho tornen els teus ajustos. No engega el Dock.",
    look_ask: "Estil W11 i Dock com el de Windows 11",
    bar: "Color de la barra",
    bar_why: "El de la barra del Dock quan segueix els colors del tema. Per defecte, el del tema.",
    joined: "Botó de Windows i Cerca junts amb les aplicacions",
    joined_why: "Són dues icones més de la fila: mateixa mida i mateixes animacions, centrades o a l'esquerra com la resta. Desactivat, van a part. Val per a tots els estils.",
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
    look_why: "Colores, lateral, búsqueda y medidas como los de Windows 11. Activa también el Dock como el de Windows 11. Al desactivarlo vuelven tus ajustes.",
    look_newer: "En esta versión el estilo trae novedades. Desactívalo y vuelve a activarlo para tenerlas.",
    original: "Estilo original",
    original_why: "El aspecto y la distribución de rustyfiles, de Özer Güzel, con tus ajustes.",
    xescosoft: "Estilo Xescosoft",
    xescosoft_why: "El aspecto original con nuestras mejoras: progreso en ventana, preguntas más claras y botón de Inicio blanco.",
    familiar: "Estilo Familiar",
    familiar_why: "Colores y medidas como los de Windows 11, con los iconos propios del programa. Al desactivarlo vuelven tus ajustes.",
    dock: "Dock como el de Windows 11",
    dock_why: "Barra plana y oscura o clara según el tema, iconos centrados y lado derecho compacto. Al desactivarlo vuelven tus ajustes. No enciende el Dock.",
    look_ask: "Estilo W11 y Dock como el de Windows 11",
    bar: "Color de la barra",
    bar_why: "El de la barra del Dock cuando sigue los colores del tema. Por defecto, el del tema.",
    joined: "Botón de Windows y Búsqueda junto a las aplicaciones",
    joined_why: "Son dos iconos más de la fila: mismo tamaño y mismas animaciones, centrados o a la izquierda como el resto. Desactivado, van aparte. Vale para todos los estilos.",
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
    look_why: "Colours, sidebar, search and sizes like Windows 11's. Turns on the Dock like Windows 11's too. Turning it off gives your own settings back.",
    look_newer: "This version has something new in the style. Turn it off and on again to get it.",
    original: "Original style",
    original_why: "The look and arrangement of rustyfiles, by Özer Güzel, with your own settings.",
    xescosoft: "Xescosoft style",
    xescosoft_why: "The original look with our additions: progress in a window, clearer questions and a white Start button.",
    familiar: "Familiar style",
    familiar_why: "Colours and sizes like Windows 11's, with the program's own icons. Turning it off gives your own settings back.",
    dock: "Dock like Windows 11's",
    dock_why: "A flat bar, dark or light as the theme, centred icons and a compact right side. Turning it off gives your own settings back. It does not turn the Dock on.",
    look_ask: "W11 style and a Dock like Windows 11's",
    bar: "Bar colour",
    bar_why: "The Dock's bar while it follows the theme's colours. By default, the theme's.",
    joined: "Windows button and Search together with the apps",
    joined_why: "Two more icons of the row: the same size and the same motion, centred or at the left as the rest. Off, they stand apart. It works with every style.",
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

/// A style over the original's look, one at a time. Another one is a line in each `match` here and a folder in `brands/themes`:
/// * Xescosoft: the original's look, with what this fork adds;
/// * W11: Windows 11's, with its icons;
/// * Familiar: Windows 11's colours with the program's own icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    Xescosoft,
    W11,
    Familiar,
}

impl Look {
    const ALL: [Look; 3] = [Look::Xescosoft, Look::W11, Look::Familiar];

    /// Its theme folder's name. Without one the theme is the user's own.
    fn folder(self) -> Option<&'static str> {
        match self {
            Look::Xescosoft => None,
            Look::W11 => Some("W11"),
            Look::Familiar => Some("Familiar"),
        }
    }

    fn settings(self) -> &'static str {
        match self {
            Look::Xescosoft => XESCOSOFT_SETTINGS,
            Look::W11 => LOOK_SETTINGS,
            Look::Familiar => FAMILIAR_SETTINGS,
        }
    }
}

/// Raised whenever the window's part of `settings.toml` or the theme changes. Who has the style on gets what a newer edition brings by
/// itself (`renew_look`); an update changes nothing for who did not choose it.
const EDITION: u8 = 4;
/// The edition that brought Windows' pictures for the network's items and its question about names that already exist.
pub(crate) const W11_FILES: u8 = 4;
/// The Start button's picture, in the settings folder: four blue squares of our own drawing.
pub(crate) const START: &str = "start-w11.svg";
const START_PICTURE: &str = include_str!("../../../brands/themes/w11/start.svg");
const LOOK_THEME: &str = include_str!("../../../brands/themes/w11/theme.toml");
const LOOK_SETTINGS: &str = include_str!("../../../brands/themes/w11/settings.toml");
const XESCOSOFT_SETTINGS: &str = include_str!("../../../brands/themes/xescosoft/settings.toml");
const FAMILIAR_SETTINGS: &str = include_str!("../../../brands/themes/familiar/settings.toml");
/// The user's own values of what the look changes, in the settings folder while it is on.
const BEFORE: &str = "familiar-before.toml";
/// The same for the Dock's part, which has a switch of its own. The W11 style turns that one on too (`dock_goes`).
const DOCK_BEFORE: &str = "dock-before.toml";
/// Set, and given back, by the theme folder itself (its `[appearance]`, `theme_bundle`).
const BY_THEME: [&str; 5] = ["theme_folder", "backdrop", "menu_material", "accent_active_tab", "accent_address_bar"];

fn is_dock(key: &str) -> bool {
    key.starts_with("dock_")
}

/// The window's part of the look.
fn look_values(look: Look) -> toml::Table {
    let mut t: toml::Table = toml::from_str(look.settings()).unwrap_or_default();
    t.retain(|k, _| !is_dock(k) && !BY_THEME.iter().any(|b| k == *b));
    t
}

/// The Dock's part.
fn dock_values() -> toml::Table {
    let mut t: toml::Table = toml::from_str(LOOK_SETTINGS).unwrap_or_default();
    t.retain(|k, _| is_dock(k));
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
    // (not written while it is the usual one: named here, or the look's place for the bin stayed after the look was gone)
    if keys.contains_key("sidebar_recycle_place") {
        t.entry("sidebar_recycle_place").or_insert_with(|| "bottom".into());
    }
    t
}

/// The user's own values, to be given back when the look goes. Those kept at an earlier start of the look win: what the settings hold
/// now is the look's (the program was updated to a newer edition, or another theme was picked meanwhile, which used to lose them).
fn own_values(now: toml::Table, kept: Option<toml::Table>) -> toml::Table {
    let mut own = now;
    own.extend(kept.unwrap_or_default());
    own
}

/// In `BEFORE`: whether the Dock was like Windows 11's before the W11 style came.
const DOCK_OWN: &str = "dock_w11";

/// What a change of look does to the Dock's switch (`now`): the W11 style turns it on, and one that was off before the style (`own`) goes
/// off with it. The switch can still be moved alone meanwhile, and no other look touches it.
fn dock_goes(to: Option<Look>, from: Option<Look>, now: bool, own: Option<bool>) -> Option<bool> {
    if to == Some(Look::W11) {
        (!now).then_some(true)
    } else {
        (from == Some(Look::W11) && now && own == Some(false)).then_some(false)
    }
}

/// One look on, the other one with it off, or none.
fn set_look(to: Option<Look>, cx: &mut App) {
    let (Some(themes), Some(before)) = (crate::themes::dir(), settings::app_dir().map(|d| d.join(BEFORE))) else { return };
    let s = cx.global::<Settings>();
    // (the keys of all: what one look changes and another does not goes back to the user's own)
    let mut keys = toml::Table::new();
    Look::ALL.iter().for_each(|l| keys.extend(look_values(*l)));
    let (from, dock_stays, theme_now) = (look_on(s), s.dock_w11, s.theme_folder.clone());
    let was_on = from.is_some();
    let mut now = values_of(s, &keys);
    now.insert("theme_folder".into(), theme_now.clone().into());
    cx.spawn(async move |cx| {
        let values = cx
            .background_executor()
            .spawn(async move {
                let mut kept = std::fs::read_to_string(&before).ok().and_then(|t| toml::from_str::<toml::Table>(&t).ok());
                let dock_own = kept.as_mut().and_then(|k| k.remove(DOCK_OWN)).and_then(|v| v.as_bool());
                let dock = dock_goes(to, from, dock_stays, dock_own);
                if let Some(look) = to {
                    if let Some(folder) = look.folder().map(|f| themes.join(f)) {
                        std::fs::create_dir_all(&folder)?;
                        std::fs::write(folder.join("theme.toml"), LOOK_THEME)?;
                    }
                    let mut own = own_values(now, kept);
                    if look == Look::W11 {
                        own.insert(DOCK_OWN.into(), dock_own.filter(|_| from == to).unwrap_or(dock_stays).into());
                    }
                    std::fs::write(&before, toml::to_string(&own).unwrap_or_default())?;
                    own.remove(DOCK_OWN);
                    own.extend(look_values(look));
                    return Ok((own, dock));
                }
                let _ = std::fs::remove_file(&before);
                // (without the file, the defaults: the look is not left half on)
                Ok::<_, std::io::Error>((kept.unwrap_or_else(|| values_of(&Settings::default(), &keys)), dock))
            })
            .await;
        let _ = cx.update(|cx| match values {
            Ok((mut values, dock)) => {
                // (an earlier version kept the Dock's values here too: they go back with the look, unless the Dock has its own now)
                values.retain(|k, _| !is_dock(k) || !dock_stays && to.is_none() && was_on);
                let theme = match (to.and_then(Look::folder), values.remove("theme_folder")) {
                    (Some(folder), _) => folder.to_string(),
                    // (another theme picked while the look was on is the user's choice: it stays)
                    _ if !is_look(&theme_now) => theme_now,
                    (None, Some(toml::Value::String(theme))) => theme,
                    _ => String::new(),
                };
                settings::update(cx, |s| {
                    if let Some(new) = with(s, &values) {
                        *s = new;
                    }
                    s.w11_look = if to == Some(Look::W11) { EDITION } else { 0 };
                    s.xescosoft_look = to == Some(Look::Xescosoft);
                });
                // (picked again, a theme would put its own background back over the user's)
                if theme != cx.global::<Settings>().theme_folder {
                    crate::theme_bundle::select(theme, cx);
                }
                if let Some(on) = dock {
                    set_dock(on, cx);
                }
            }
            Err(e) => log::warn!("the look could not be written: {e}"),
        });
    })
    .detach();
}

/// The Dock's part on or off: the user's own values are kept beside the settings meanwhile.
fn set_dock(on: bool, cx: &mut App) {
    let Some(dir) = settings::app_dir() else { return };
    let mut look = dock_values();
    look.insert("dock_start_icon".into(), dir.join(START).to_string_lossy().into_owned().into());
    let own = values_of(cx.global::<Settings>(), &look);
    cx.spawn(async move |cx| {
        let values = cx
            .background_executor()
            .spawn(async move {
                let before = dir.join(DOCK_BEFORE);
                if on {
                    std::fs::write(dir.join(START), START_PICTURE)?;
                    std::fs::write(&before, toml::to_string(&own).unwrap_or_default())?;
                    return Ok(look);
                }
                let mut kept = std::fs::read_to_string(&before).ok().and_then(|t| toml::from_str::<toml::Table>(&t).ok());
                // (kept while that logo was still there: it does not come back)
                if let Some(kept) = kept.as_mut()
                    && kept.get("dock_start_icon").and_then(|v| v.as_str()).is_some_and(|i| is_old_start_logo(i, &dir.join("themes"), rf_brand::SMALL_LOGO))
                {
                    kept.insert("dock_start_icon".into(), look["dock_start_icon"].clone());
                }
                let _ = std::fs::remove_file(&before);
                Ok::<_, std::io::Error>(kept.unwrap_or_else(|| values_of(&Settings::default(), &look)))
            })
            .await;
        let _ = cx.update(|cx| match values {
            Ok(values) => settings::update(cx, |s| {
                if let Some(new) = with(s, &values) {
                    *s = new;
                }
                s.dock_w11 = on;
            }),
            Err(e) => log::warn!("the Dock like Windows 11's could not be written: {e}"),
        });
    })
    .detach();
}

/// The settings `s` came whole from elsewhere, with a style on in them (`fork_all_users`): what turning it off gives back are the usual
/// values, as the user's own ones from before are not of this style, and the Start button's picture is put where `s` looks for it.
pub(crate) fn style_came(s: &Settings, home: &Path) -> std::io::Result<()> {
    let usual = Settings::default();
    let keep = |name: &str, on: bool, values: toml::Table| match on {
        true => std::fs::write(home.join(name), toml::to_string(&values).unwrap_or_default()),
        false => match std::fs::remove_file(home.join(name)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
    };
    let mut keys = toml::Table::new();
    Look::ALL.iter().for_each(|l| keys.extend(look_values(*l)));
    let mut own = values_of(&usual, &keys);
    own.insert("theme_folder".into(), "".into());
    if look_on(s) == Some(Look::W11) {
        own.insert(DOCK_OWN.into(), false.into());
    }
    keep(BEFORE, look_on(s).is_some(), own)?;
    let mut dock = dock_values();
    dock.insert("dock_start_icon".into(), "".into());
    keep(DOCK_BEFORE, s.dock_w11, values_of(&usual, &dock))?;
    if Path::new(&s.dock_start_icon) == home.join(START) {
        std::fs::write(home.join(START), START_PICTURE)?;
    }
    Ok(())
}

/// Whether `icon` is the brand's logo as 1.3.5.1's style put it on the Start button: its place, and nothing but that picture in it.
fn is_old_start_logo(icon: &str, themes: &Path, logo: Option<&str>) -> bool {
    let (icon, Some(logo)) = (Path::new(icon), logo) else { return false };
    Look::ALL.iter().filter_map(|l| l.folder()).any(|f| icon == themes.join(f).join("start.svg")) && std::fs::read(icon).is_ok_and(|b| b == logo.as_bytes())
}

/// The one thing an update changes by itself: the user did not choose that logo, the style of 1.3.5.1 brought it. The four squares take
/// its place; a picture the user picked stays.
pub(crate) fn drop_old_start_logo(cx: &mut App) {
    let (Some(themes), Some(dir)) = (crate::themes::dir(), settings::app_dir()) else { return };
    if !decides() || !is_old_start_logo(&cx.global::<Settings>().dock_start_icon, &themes, rf_brand::SMALL_LOGO) {
        return;
    }
    let squares = dir.join(START);
    match std::fs::write(&squares, START_PICTURE) {
        Ok(()) => settings::update(cx, |s| s.dock_start_icon = squares.to_string_lossy().into_owned()),
        Err(e) => log::warn!("the Start button's picture could not be written: {e}"),
    }
}

/// What a style that is on has got since it was turned on: the settings the version before did not know, which are not among the user's own
/// kept ones. The rest stays as it is now, also what the user changed meanwhile.
fn newer_values(look: Look, kept: &toml::Table) -> toml::Table {
    let mut new = look_values(look);
    new.retain(|k, _| !kept.contains_key(k));
    new
}

/// At the start, before the Dock: the style that is on takes what this version brings to it. The user asked for it: one had to turn the
/// style off and on again, and nobody knew.
pub(crate) fn renew_look(cx: &mut App) {
    let s = cx.global::<Settings>();
    let (Some(look), Some(themes), Some(before)) = (look_on(s).filter(|_| decides()), crate::themes::dir(), settings::app_dir().map(|d| d.join(BEFORE))) else { return };
    let kept = std::fs::read_to_string(&before).ok().and_then(|t| toml::from_str::<toml::Table>(&t).ok());
    let (new, old_edition) = (kept.as_ref().map(|k| newer_values(look, k)).unwrap_or_default(), look == Look::W11 && s.w11_look < EDITION);
    if new.is_empty() && !old_edition {
        return;
    }
    if let Some(mut kept) = kept.filter(|_| !new.is_empty()) {
        kept.extend(values_of(s, &new));
        if let Err(e) = std::fs::write(&before, toml::to_string(&kept).unwrap_or_default()) {
            log::warn!("the style's news could not be taken: {e}");
            return;
        }
    }
    if old_edition && s.theme_folder == "W11" {
        let file = themes.join("W11").join("theme.toml");
        if std::fs::read(&file).is_ok_and(|t| t != LOOK_THEME.as_bytes()) && std::fs::write(&file, LOOK_THEME).is_ok() {
            crate::themes::set("");
            crate::themes::set("W11");
        }
    }
    settings::update(cx, |s| {
        if let Some(newer) = with(s, &new) {
            *s = newer;
        }
        if old_edition {
            s.w11_look = EDITION;
        }
    });
}

fn is_look(theme: &str) -> bool {
    Look::ALL.iter().any(|l| l.folder() == Some(theme))
}

/// The look that is on. Familiar has no mark in the settings but its theme.
fn look_on(s: &Settings) -> Option<Look> {
    if s.w11_look != 0 {
        Some(Look::W11)
    } else if s.xescosoft_look {
        Some(Look::Xescosoft)
    } else {
        (Some(s.theme_folder.as_str()) == Look::Familiar.folder()).then_some(Look::Familiar)
    }
}

/// Whether one of our styles is on: without one, what the original asks looks as the original draws it.
pub(crate) fn styled(cx: &App) -> bool {
    look_on(cx.global::<Settings>()).is_some()
}

/// The parts of the Dock that the W11 style draws as Windows 11's own.
pub(crate) fn windows_parts(s: &Settings) -> bool {
    s.w11_look >= W11_FILES
}

/// Windows 11's round corners on the Dock's panels: with the W11 style and with the Xescosoft one.
pub(crate) fn windows_corners(s: &Settings) -> bool {
    windows_parts(s) || s.xescosoft_look
}

/// [`windows_corners`] for where the settings are not at hand; `settings::apply_side_effects` keeps it.
pub(crate) static ROUND_PANELS: AtomicBool = AtomicBool::new(false);

/// The Start button's picture. The blue squares come with the Dock like Windows 11's; the Xescosoft style keeps the original's white
/// one there. A picture the user picked is always theirs.
pub(crate) fn start_picture(s: &Settings) -> &str {
    let squares = Path::new(&s.dock_start_icon).file_name().is_some_and(|n| n == START);
    if squares && look_on(s) == Some(Look::Xescosoft) { "" } else { &s.dock_start_icon }
}

/// From the first window on, the session is watched for Remote Desktop.
pub(crate) fn keep_look(cx: &mut App) {
    static ONCE: AtomicBool = AtomicBool::new(false);
    if rf_brand::BRANDED && decides() && !ONCE.swap(true, Relaxed) {
        watch_session(cx);
    }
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

/// The looks' switches: here, and first on the page of the themes, where people look for them. One turns the others off, and the
/// original's is on while none of ours is.
pub(crate) fn look_cards(p: &Palette, s: &Settings) -> [AnyElement; 4] {
    let (t, now) = (texts(), look_on(s));
    let one = |look: Look, id: &'static str, title: &'static str, why: &'static str| {
        let on = now == Some(look);
        card(p, L::Palette, title, Some(why), switch(id, p, on, move |_, cx| set_look((!on).then_some(look), cx)))
    };
    let why = if now == Some(Look::W11) && s.w11_look < EDITION { t.look_newer } else { t.look_why };
    let original = now.is_none();
    let back = switch("fork-original", p, original, move |_, cx| {
        if !original {
            set_look(None, cx)
        }
    });
    [
        card(p, L::Palette, t.original, Some(t.original_why), back),
        one(Look::Xescosoft, "fork-xescosoft", t.xescosoft, t.xescosoft_why),
        one(Look::W11, "fork-look", t.look, why),
        one(Look::Familiar, "fork-familiar", t.familiar, t.familiar_why),
    ]
}

/// The Dock's own switch: beside the style's, and with the Dock's look.
pub(crate) fn dock_card(p: &Palette, s: &Settings) -> AnyElement {
    let (t, on) = (texts(), s.dock_w11);
    card(p, L::PanelBottom, t.dock, Some(t.dock_why), switch("fork-dock", p, on, move |_, cx| set_dock(!on, cx)))
}

/// Shift is down now.
pub(crate) fn shift_held() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT};
    unsafe { GetAsyncKeyState(i32::from(VK_SHIFT.0)) < 0 }
}

/// Whether Start and search stand in the apps' island: the original's switch and its one island, or ours, which also counts in one bar.
pub(crate) fn start_joined(s: &Settings) -> bool {
    s.dock_unified || s.dock_start_joined || (s.dock_merge_left && !s.dock_backdrop_always)
}

fn join_start(on: bool, cx: &mut App) {
    settings::update(cx, |s| {
        s.dock_start_joined = on;
        s.dock_merge_left &= on;
    });
}

/// Ours, with the Dock's look (nothing to choose while the Dock is one island: they are always in it).
pub(crate) fn joined_card(p: &Palette, s: &Settings) -> Option<AnyElement> {
    let (t, on) = (texts(), start_joined(s));
    (!s.dock_unified).then(|| card(p, L::Layers, t.joined, Some(t.joined_why), switch("fork-joined", p, on, move |_, cx| join_start(!on, cx))))
}

/// The bar's colour (`dock_bar_color`), with the Dock's look.
pub(crate) fn bar_card(p: &Palette, picker: AnyElement) -> AnyElement {
    let t = texts();
    card(p, L::Paintbrush, t.bar, Some(t.bar_why), picker)
}

/// The same in the menu of the window's corner, two clicks from any folder.
pub(crate) fn look_items(cx: &App) -> Vec<crate::fluent_menu::Item> {
    use crate::fluent_menu::{Item, MenuIcon};
    if !rf_brand::BRANDED {
        return Vec::new();
    }
    let (t, s) = (texts(), cx.global::<Settings>());
    let (now, dock) = (look_on(s), s.dock_w11);
    let look = |look: Look, title: &'static str| {
        let on = now == Some(look);
        Item::action(title, MenuIcon::Lucide(L::Palette), move |_, cx| set_look((!on).then_some(look), cx)).checked(on)
    };
    let original = now.is_none();
    let (one_island, joined) = (s.dock_unified, start_joined(s));
    let mut items = vec![
        Item::action(t.original, MenuIcon::Lucide(L::Palette), move |_, cx| {
            if !original {
                set_look(None, cx)
            }
        })
        .checked(original),
        look(Look::Xescosoft, t.xescosoft),
        look(Look::W11, t.look),
        look(Look::Familiar, t.familiar),
        Item::action(t.dock, MenuIcon::Lucide(L::PanelBottom), move |_, cx| set_dock(!dock, cx)).checked(dock),
    ];
    if !one_island {
        items.push(Item::action(t.joined, MenuIcon::Lucide(L::Layers), move |_, cx| join_start(!joined, cx)).checked(joined));
    }
    items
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
    v.extend(look_cards(p, s));
    v.push(dock_card(p, s));
    v.extend(joined_card(p, s));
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
            // (and the Dock's switch with it)
            set_look(Some(Look::W11), cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every line of the look is a setting this version knows, with a value it takes: a misspelt one would be dropped in silence.
    #[test]
    fn the_look_sets_every_value_it_names_and_gives_the_users_back() {
        let familiar = look_values(Look::Familiar);
        let on = with(&Settings::default(), &familiar).unwrap();
        assert_eq!(values_of(&on, &familiar), familiar);
        let mut look = look_values(Look::W11);
        assert!(look.len() > 12 && look.keys().all(|k| !is_dock(k)), "the window's switch leaves the Dock alone");
        let dock = dock_values();
        assert!(dock.len() > 20 && !dock.contains_key("dock_enabled"), "the look never turns the Dock on");
        look.extend(dock);
        look.extend(familiar);
        look.extend(look_values(Look::Xescosoft));
        look.extend(look_values(Look::W11));
        assert!(Look::ALL.iter().all(|l| values_of(&with(&Settings::default(), &look_values(*l)).unwrap(), &look_values(*l)) == look_values(*l)));
        assert_eq!(values_of(&Settings::default(), &look).len(), look.len(), "every value has one of the user's to go back to");
        let own = Settings { dock_enabled: true, show_statusbar: false, dock_icon_gap: 7, ..Default::default() };
        let before = values_of(&own, &look);
        let on = with(&own, &look).unwrap();
        assert_eq!(values_of(&on, &look), look);
        assert!(on.dock_enabled);
        let back = with(&on, &before).unwrap();
        assert_eq!(toml::Table::try_from(&back).unwrap(), toml::Table::try_from(&own).unwrap());
    }

    #[test]
    fn the_w11_style_brings_its_dock_and_takes_it_away_unless_it_was_there_before() {
        let (w11, other) = (Some(Look::W11), Some(Look::Xescosoft));
        assert_eq!(dock_goes(w11, None, false, None), Some(true));
        assert_eq!(dock_goes(w11, other, true, None), None, "on already: its own values are kept once");
        for to in [None, other] {
            assert_eq!(dock_goes(to, w11, true, Some(false)), Some(false));
            assert_eq!(dock_goes(to, w11, true, Some(true)), None, "the user's own choice before the style");
            assert_eq!(dock_goes(to, w11, true, None), None, "a style from before the two went together");
            assert_eq!(dock_goes(to, w11, false, Some(true)), None, "turned off by hand meanwhile");
        }
        assert_eq!(dock_goes(None, other, true, Some(false)), None);
        assert_eq!(dock_goes(other, None, false, None), None);
    }

    #[test]
    fn the_look_is_a_theme_with_both_palettes() {
        assert!(crate::themes::parse(LOOK_THEME).unwrap().has_both_palettes());
        assert!(Look::ALL.iter().filter_map(|l| l.folder()).all(crate::themes_market::valid_id));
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
        assert!(look_on(&Settings { theme_folder: "Familiar".into(), ..Default::default() }) == Some(Look::Familiar) && look_on(&Settings::default()).is_none());
        assert!(look_on(&Settings { w11_look: EDITION, theme_folder: "Other".into(), ..Default::default() }) == Some(Look::W11));
    }

    #[test]
    fn a_style_that_is_on_takes_only_what_is_new_in_it() {
        let mut kept = look_values(Look::W11);
        assert!(newer_values(Look::W11, &kept).is_empty(), "nothing new: nothing the user changed meanwhile goes back");
        kept.remove("picker_sidebar_rail");
        let new = newer_values(Look::W11, &kept);
        assert_eq!((new.len(), new["picker_sidebar_rail"].as_bool()), (1, Some(false)));
        assert!(newer_values(Look::Familiar, &look_values(Look::Familiar)).is_empty());
    }

    #[test]
    fn only_the_logo_the_old_style_brought_leaves_the_start_button() {
        let dir = std::env::temp_dir().join(format!("rf-start-logo-{}", std::process::id()));
        let ours = dir.join("W11").join("start.svg");
        std::fs::create_dir_all(ours.parent().unwrap()).unwrap();
        std::fs::write(&ours, "logo").unwrap();
        std::fs::write(dir.join("mine.svg"), "logo").unwrap();
        let old = |icon: &Path, logo| super::is_old_start_logo(&icon.to_string_lossy(), &dir, logo);
        assert!(old(&ours, Some("logo")));
        assert!(!old(&ours, Some("another")), "the user's own picture in that place");
        assert!(!old(&dir.join("mine.svg"), Some("logo")) && !old(Path::new(""), Some("logo")) && !old(&ours, None));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_xescosoft_style_keeps_the_white_start_button_and_the_users_picture() {
        let squares = format!(r"C:\x\{START}");
        let s = Settings { xescosoft_look: true, dock_start_icon: squares.clone(), ..Default::default() };
        assert_eq!((look_on(&s), start_picture(&s)), (Some(Look::Xescosoft), ""));
        assert_eq!(start_picture(&Settings { dock_start_icon: r"C:\x\mine.png".into(), ..s.clone() }), r"C:\x\mine.png");
        assert_eq!(start_picture(&Settings { xescosoft_look: false, ..s }), squares);
    }

    #[test]
    fn a_new_installation_looks_as_the_original() {
        let s = Settings::default();
        assert!(look_on(&s).is_none() && !s.dock_w11 && s.dock_start_icon.is_empty() && s.dock_bar_color.is_empty() && s.theme_folder.is_empty());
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
