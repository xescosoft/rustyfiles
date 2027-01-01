//! One look and one set of settings for every user of the PC (this fork).
//!
//! An administrator presses the button in Settings: the settings and the themes they name go into one file (the same kind an export with
//! themes writes) beside the program, where only an administrator can write. Each user's next start takes that file once; what the user
//! changes afterwards is theirs, until the administrator presses the button again.
//!
//! What is the user's own stays out: folders, searches, sessions, the programs of somebody's profile, and whether folders open here in
//! place of File Explorer, which each user chooses.

use std::path::{Path, PathBuf};

use gpui::*;
use rf_ui::{FluentBuilder as _, IconName as L, h_flex};
use toml::{Table, Value};

use crate::settings::{self, Settings};
use crate::settings_transfer::{FOLDER_KEYS, PRIVATE_KEYS, PROGRAM_KEYS};
use crate::settings_view::{button, card};
use crate::theme::Palette;

/// Beside the program.
const FILE: &str = "all-users.zip";
/// In the user's settings folder: which file was taken, and the themes that came with it.
const TAKEN: &str = "all-users-taken.toml";
/// The user's own settings as they were before the first one was taken, in case they are wanted back.
const OWN: &str = "settings-before-all-users.toml";
/// Stands for each user's settings folder in a path.
const HOME: &str = "%SETTINGS%";

/// Kept by each user beside what an export leaves out: memory of this user's own clicks, things of one screen or one drive, and icon
/// packs, which do not travel.
const OWN_KEYS: &[&str] = &[
    "beta_updates",
    "catch_explorer_windows",
    "project_open",
    "ferry_enabled",
    "ferry_visibility",
    "ferry_auto_accept_trusted",
    "state_api",
    "whats_new_seen",
    "quick_setup_clicked",
    "tips_done",
    "tips_waiting",
    "dialog_windows_apps",
    "dialog_windows_off",
    "window_display",
    "seasonal_notice",
    "seasonal_strip_seen",
    "discord_answered_ms",
    "discord_next_ms",
    "discord_shown_ms",
    "copy_disk_kinds",
    "hyperdrive_letters",
    "quick_search_bar_moved",
    "index_excluded",
    "index_clouds",
    "history_excluded",
    "icon_theme",
    "icon_theme_pack",
    "parts_unnamed_in_old_file",
];

/// Not written while they are at their usual value: missing in the file means that value, and not the user's own.
const LOOK_OR_NOTHING: &[&str] = &["tint", "font", "dock_opacity", "background_image", "windows_preview_icons"];

fn is_own(key: &str) -> bool {
    // (the style's edition is private for an export, and part of the look here)
    key != "w11_look" && (PRIVATE_KEYS.contains(&key) || FOLDER_KEYS.contains(&key) || OWN_KEYS.contains(&key))
}

fn is_under<'a>(path: &'a str, folder: &str) -> Option<&'a str> {
    let folder = folder.trim_end_matches('\\');
    let (head, rest) = (path.get(..folder.len())?, path.get(folder.len()..)?);
    (!folder.is_empty() && head.eq_ignore_ascii_case(folder) && (rest.is_empty() || rest.starts_with('\\'))).then_some(rest)
}

/// The settings as they go into the file. A picture or a program in the administrator's own folders is left out: nobody else can read it.
fn to_share(settings: &Table, home: &str, profile: &str) -> Table {
    let mut out = Table::new();
    for (k, v) in settings.iter().filter(|(k, _)| !is_own(k)) {
        let v = match v.as_str() {
            Some(s) => match is_under(s, home) {
                Some(rest) if rest.starts_with("\\themes\\") || rest.trim_start_matches('\\') == crate::fork_run::START => Value::String(format!("{HOME}{rest}")),
                Some(_) => continue,
                None if PROGRAM_KEYS.contains(&k.as_str()) && is_under(s, profile).is_some() => continue,
                None => v.clone(),
            },
            // (lists that name programs: one of this user's own takes the whole list out)
            None if PROGRAM_KEYS.contains(&k.as_str()) && !profile.is_empty() && v.to_string().to_lowercase().contains(&profile.replace('\\', "\\\\").to_lowercase()) => continue,
            None => v.clone(),
        };
        out.insert(k.clone(), v);
    }
    out
}

/// A user's settings with the shared ones in them.
fn merged(own: &Table, shared: &Table, home: &str) -> Table {
    let mut out = own.clone();
    LOOK_OR_NOTHING.iter().for_each(|k| drop(out.remove(*k)));
    for (k, v) in shared.iter().filter(|(k, _)| !is_own(k)) {
        let v = match v.as_str().and_then(|s| is_under(s, HOME)) {
            Some(rest) => Value::String(format!("{}{rest}", home.trim_end_matches('\\'))),
            None => v.clone(),
        };
        out.insert(k.clone(), v);
    }
    out
}

/// Which file it is: the administrator's button writes a new one each time.
fn stamp(file: &Path) -> Option<String> {
    let m = std::fs::metadata(file).ok()?;
    let at = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(format!("{}-{}", at.as_nanos(), m.len()))
}

/// Tells a theme's folder from the same one changed since.
fn folder_mark(dir: &Path) -> String {
    let mut files = Vec::new();
    for sub in ["", "icons", "fonts"] {
        for e in std::fs::read_dir(dir.join(sub)).into_iter().flatten().flatten() {
            if let Some(m) = e.metadata().ok().filter(|m| m.is_file()) {
                let at = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
                files.push(format!("{sub}/{}:{}:{at}", e.file_name().to_string_lossy(), m.len()));
            }
        }
    }
    files.sort();
    format!("{:016x}", files.join("|").bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)))
}

fn write_taken(home: &Path, stamp: &str, themes: Table) -> std::io::Result<()> {
    let mut t = Table::new();
    t.insert("file".into(), stamp.into());
    t.insert("themes".into(), Value::Table(themes));
    std::fs::write(home.join(TAKEN), toml::to_string(&t).unwrap_or_default())
}

/// Puts the shared file into the settings folder `home`, when it is not the one taken last. True when something was taken.
fn take(file: &Path, home: &Path) -> anyhow::Result<bool> {
    let Some(stamp) = stamp(file) else { return Ok(false) };
    let taken: Table = std::fs::read_to_string(home.join(TAKEN)).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default();
    if taken.get("file").and_then(|f| f.as_str()) == Some(&stamp) {
        return Ok(false);
    }
    let path = home.join("settings.toml");
    use rf_settings::merge::{FileState, Saved};
    let own = match rf_settings::merge::read_state(&path) {
        FileState::Table(t) => t,
        FileState::Missing => Table::new(),
        // (the start that follows deals with it; the next one takes the file)
        FileState::Broken | FileState::Unreadable => return Ok(false),
    };
    std::fs::create_dir_all(home)?;
    let themes_dir = home.join("themes");
    // a theme that came this way before and was not touched since makes room for the administrator's newer one
    let mut marks = taken.get("themes").and_then(|t| t.as_table()).cloned().unwrap_or_default();
    let everything = crate::settings_bundle::read(file, Some(&home.join(".none")))?;
    let mut themes = Vec::new();
    for name in everything.new_themes {
        let dir = themes_dir.join(&name);
        if !dir.exists() {
            themes.push(name);
        } else if marks.get(&name).and_then(|m| m.as_str()).is_some_and(|m| m == folder_mark(&dir)) {
            std::fs::remove_dir_all(&dir)?;
            themes.push(name);
        }
    }
    let failed = crate::settings_bundle::install_themes(file, &themes_dir, &themes);
    for name in themes.iter().filter(|n| !failed.contains(n)) {
        marks.insert(name.clone(), folder_mark(&themes_dir.join(name)).into());
    }
    let shared: Table = toml::from_str(&everything.settings)?;
    let new = merged(&own, &shared, &home.to_string_lossy());
    let s = Settings::parse_lenient_pub(&toml::to_string(&new)?).map_err(|e| anyhow::anyhow!("{e}"))?;
    if path.exists() && !home.join(OWN).exists() {
        std::fs::copy(&path, home.join(OWN))?;
    }
    crate::fork_run::style_came(&s, home)?;
    match rf_settings::merge::save_with(&path, &own, &new) {
        Saved::Failed | Saved::Unreadable => anyhow::bail!("the settings could not be saved"),
        _ => {}
    }
    write_taken(home, &stamp, marks)?;
    Ok(true)
}

fn file() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join(FILE))
}

/// At the start, before anything reads the settings. Not while the program runs already: it would not see them, and its next save would
/// mix the two.
pub(crate) fn take_at_start() {
    if !rf_brand::BRANDED {
        return;
    }
    let first = std::env::args().nth(1);
    if first.is_some_and(|a| a.starts_with("--") && a != crate::background::START_ARG) {
        return;
    }
    let (Some(file), Some(home)) = (file().filter(|f| f.is_file()), settings::app_dir()) else { return };
    // (a copy that runs beside another on purpose has settings of its own)
    if std::env::var_os("RUSTYFILES_MULTI_INSTANCE").is_none() && rf_win::single_instance::runs(&rf_win::single_instance::instance_name()) {
        return;
    }
    match take(&file, &home) {
        Ok(true) => log::info!("the look and the settings for all users were taken"),
        Ok(false) => {}
        Err(e) => log::warn!("the look and the settings for all users were not taken: {e:#}"),
    }
}

/// The administrator's part, in a process of its own with those rights: puts the file `from` beside the program, or takes it away.
pub(crate) fn put(from: Option<&Path>) -> i32 {
    let done = || -> anyhow::Result<()> {
        let to = file().ok_or_else(|| anyhow::anyhow!("no program folder"))?;
        let Some(from) = from else {
            return match std::fs::remove_file(&to) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
                _ => Ok(()),
            };
        };
        // (copied first and read afterwards: what is checked is what stays)
        let part = to.with_extension("part");
        std::fs::write(&part, std::fs::read(from)?)?;
        let good = crate::settings_bundle::read(&part, None).and_then(|f| Ok(toml::from_str::<Table>(&f.settings)?));
        if let Err(e) = good {
            let _ = std::fs::remove_file(&part);
            return Err(e);
        }
        Ok(std::fs::rename(&part, &to)?)
    };
    match done() {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

// ---------------------------------------------------------------- Settings

struct Texts {
    title: &'static str,
    why: &'static str,
    on: &'static str,
    apply: &'static str,
    again: &'static str,
    stop: &'static str,
    ask: &'static str,
    yes: &'static str,
    no: &'static str,
    done: &'static str,
    stopped: &'static str,
    failed: &'static str,
}

const CA: Texts = Texts {
    title: "El mateix tema i ajustos per a tots els usuaris",
    why: "Posa el vostre tema i els vostres ajustos a tots els usuaris d'aquest ordinador. Cal permís d'administrador.",
    on: "Activat: cada usuari rep el tema i els ajustos que es van desar. Si n'heu canviat alguna cosa, torneu-ho a aplicar.",
    apply: "Aplica a tothom…",
    again: "Torna-ho a aplicar…",
    stop: "Deixa de fer-ho",
    ask: "Cada usuari rebrà el vostre tema i els vostres ajustos, també els del Dock, la propera vegada que obri el programa. Substituiran els que tingui ara. Després podrà canviar el que vulgui.\n\nNo es comparteixen les carpetes fixades, l'historial, les sessions ni qui obre les carpetes de Windows.",
    yes: "Aplica",
    no: "Cancel·la",
    done: "Fet. Cada usuari ho rebrà la propera vegada que obri el programa.",
    stopped: "Fet. Els usuaris nous començaran amb l'aspecte original. Els que ja ho havien rebut es queden com estan.",
    failed: "No s'ha pogut fer. No ha canviat res.",
};
const ES: Texts = Texts {
    title: "El mismo tema y ajustes para todos los usuarios",
    why: "Pone tu tema y tus ajustes a todos los usuarios de este equipo. Hace falta permiso de administrador.",
    on: "Activado: cada usuario recibe el tema y los ajustes que se guardaron. Si has cambiado algo, vuelve a aplicarlo.",
    apply: "Aplicar a todos…",
    again: "Volver a aplicar…",
    stop: "Dejar de hacerlo",
    ask: "Cada usuario recibirá tu tema y tus ajustes, también los del Dock, la próxima vez que abra el programa. Sustituirán a los que tenga ahora. Después podrá cambiar lo que quiera.\n\nNo se comparten las carpetas fijadas, el historial, las sesiones ni quién abre las carpetas de Windows.",
    yes: "Aplicar",
    no: "Cancelar",
    done: "Hecho. Cada usuario lo recibirá la próxima vez que abra el programa.",
    stopped: "Hecho. Los usuarios nuevos empezarán con el aspecto original. Los que ya lo habían recibido se quedan como están.",
    failed: "No se ha podido hacer. No ha cambiado nada.",
};
const EN: Texts = Texts {
    title: "The same theme and settings for all users",
    why: "Gives your theme and your settings to every user of this PC. It needs an administrator's permission.",
    on: "On: each user gets the theme and settings that were saved. If you changed something since, apply it again.",
    apply: "Apply to everyone…",
    again: "Apply again…",
    stop: "Stop doing it",
    ask: "Each user gets your theme and your settings, those of the Dock too, the next time they open the program. They replace the ones they have now. Afterwards they can change what they like.\n\nPinned folders, history, sessions and what opens Windows' folders are not shared.",
    yes: "Apply",
    no: "Cancel",
    done: "Done. Each user gets it the next time they open the program.",
    stopped: "Done. New users start with the original look. Those who had it already stay as they are.",
    failed: "It could not be done. Nothing changed.",
};

fn texts() -> &'static Texts {
    match crate::i18n::active().code() {
        "ca" => &CA,
        "es-ES" | "es-419" => &ES,
        _ => &EN,
    }
}

/// Installed for all users by our installer, from this folder.
fn for_all_users() -> bool {
    static YES: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *YES.get_or_init(|| {
        let key = format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{}_is1", rf_brand::APP_ID);
        let place = windows_registry::LOCAL_MACHINE.open(key).and_then(|k| k.get_string("InstallLocation"));
        let here = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
        here.zip(place.ok()).is_some_and(|(here, place)| here.to_string_lossy().eq_ignore_ascii_case(place.trim_end_matches('\\')))
    })
}

/// The card on the page of the copies and exports of the settings.
pub(crate) fn share_card(p: &Palette) -> Option<AnyElement> {
    let on = file().is_some_and(|f| f.is_file());
    if !rf_brand::BRANDED || !(on || for_all_users()) {
        return None;
    }
    let t = texts();
    let buttons = h_flex()
        .gap_2()
        .when(on, |d| d.child(button("all-users-stop", p, t.stop, |window, cx| start(false, window, cx))))
        .child(button("all-users-apply", p, if on { t.again } else { t.apply }, |window, cx| {
            let (t, origin) = (texts(), window.window_handle());
            use crate::prompt::Kind;
            let answer = crate::prompt::pick_rich(t.title, t.ask.into(), None, vec![(t.yes.into(), Kind::Primary), (t.no.into(), Kind::Normal)], window, cx);
            cx.spawn(async move |cx| {
                if answer.await == Ok(0) {
                    let _ = origin.update(cx, |_, window, cx| start(true, window, cx));
                }
            })
            .detach();
        }));
    Some(card(p, L::Users, t.title, Some(if on { t.on } else { t.why }), buttons.into_any_element()))
}

enum Outcome {
    Done,
    Declined,
    Failed,
}

fn start(on: bool, window: &mut Window, cx: &mut App) {
    let origin = window.window_handle();
    let s = cx.global::<Settings>().clone();
    cx.spawn(async move |cx| {
        let outcome = cx
            .background_executor()
            .spawn(async move {
                share(on, &s).unwrap_or_else(|e| {
                    log::warn!("settings for all users: {e:#}");
                    Outcome::Failed
                })
            })
            .await;
        let t = texts();
        let text = match outcome {
            Outcome::Declined => return,
            Outcome::Done if on => t.done,
            Outcome::Done => t.stopped,
            Outcome::Failed => t.failed,
        };
        let _ = origin.update(cx, |_, window, cx| {
            crate::prompt::notice(t.title, text.into(), window, cx);
            window.refresh();
        });
    })
    .detach();
}

/// Writes the file for all users from `s` into `to`.
fn write_file(to: &Path, s: &Settings, home: &Path, profile: &str) -> anyhow::Result<()> {
    let text = toml::to_string_pretty(&to_share(&Table::try_from(s)?, &home.to_string_lossy(), profile))?;
    let root = home.join("themes");
    // (the one in use: the others are this user's collection)
    let names: Vec<String> = crate::themes::read_list(&root)?.into_iter().filter(|n| n.eq_ignore_ascii_case(&s.theme_folder)).collect();
    crate::settings_bundle::write(to, &text, &root, &names)?;
    Ok(())
}

/// Blocks until the administrator has answered.
fn share(on: bool, s: &Settings) -> anyhow::Result<Outcome> {
    use rf_elevate::win::{PromptResult, run_elevated};
    let exe = std::env::current_exe()?;
    let asked = if on {
        let home = settings::app_dir().ok_or_else(|| anyhow::anyhow!("no settings folder"))?;
        let from = std::env::temp_dir().join(format!("{}-all-users-{}.zip", rf_brand::ID, std::process::id()));
        write_file(&from, s, &home, &crate::settings_transfer::profile())?;
        let r = run_elevated(&exe, &format!("--setup-share \"{}\"", from.display()));
        let _ = std::fs::remove_file(&from);
        if matches!(r, PromptResult::Ran(0))
            && let Some(stamp) = file().and_then(|f| stamp(&f))
        {
            // (who shared it has it already)
            let kept: Table = std::fs::read_to_string(home.join(TAKEN)).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default();
            write_taken(&home, &stamp, kept.get("themes").and_then(|t| t.as_table()).cloned().unwrap_or_default())?;
        }
        r
    } else {
        run_elevated(&exe, "--setup-unshare")
    };
    Ok(match asked {
        PromptResult::Ran(0) => Outcome::Done,
        PromptResult::Declined => Outcome::Declined,
        PromptResult::Ran(_) | PromptResult::NotStarted => Outcome::Failed,
    })
}

#[cfg(test)]
mod tests {
    // (not `*`: gpui has a `test` of its own)
    use super::{OWN, OWN_KEYS, TAKEN, is_own, is_under, take, to_share, write_file};
    use crate::settings::Settings;
    use std::path::{Path, PathBuf};

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rf-all-users-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn user(d: &Path, name: &str, settings: &str) -> PathBuf {
        let home = d.join(name);
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join("settings.toml"), settings).unwrap();
        home
    }

    fn of(home: &Path) -> Settings {
        Settings::parse_lenient_pub(&std::fs::read_to_string(home.join("settings.toml")).unwrap()).unwrap()
    }

    #[test]
    fn a_user_gets_the_look_once_and_keeps_what_is_theirs() {
        let d = folder("once");
        let (boss, file) = (user(&d, "boss", ""), d.join("all-users.zip"));
        std::fs::create_dir_all(boss.join("themes/Blau")).unwrap();
        std::fs::write(boss.join("themes/Blau/theme.toml"), "[dark]\naccent = '#0000ff'").unwrap();
        let mut s = Settings { theme_folder: "Blau".into(), show_hidden: true, w11_look: 4, pinned: Some(vec![]), ..Default::default() };
        s.dock_start_icon = boss.join(crate::fork_run::START).to_string_lossy().into_owned();
        write_file(&file, &s, &boss, r"C:\Users\boss").unwrap();

        let ann = user(&d, "ann", "show_hidden = false\npinned = ['D:\\Ann']\nsearch_history = ['mine']\ntint = 5\n");
        assert!(take(&file, &ann).unwrap());
        let got = of(&ann);
        assert!(got.show_hidden && got.theme_folder == "Blau" && got.w11_look == 4 && got.tint.is_none());
        assert_eq!((got.pinned.unwrap().len(), got.search_history.len()), (1, 1), "hers");
        assert_eq!(Path::new(&got.dock_start_icon), ann.join(crate::fork_run::START));
        assert!(ann.join(crate::fork_run::START).is_file() && ann.join("themes/Blau/theme.toml").is_file());
        assert!(std::fs::read_to_string(ann.join(OWN)).unwrap().contains("tint = 5"));

        // what she changes afterwards stays
        std::fs::write(ann.join("settings.toml"), "show_hidden = false\n").unwrap();
        assert!(!take(&file, &ann).unwrap());
        assert!(!of(&ann).show_hidden);

        // somebody who never opened the program
        let new = d.join("new");
        assert!(take(&file, &new).unwrap() && of(&new).show_hidden && new.join(TAKEN).is_file());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_newer_theme_of_the_administrator_arrives_unless_the_user_changed_it() {
        let d = folder("theme");
        let (boss, file) = (user(&d, "boss", ""), d.join("all-users.zip"));
        let (theirs, s) = (boss.join("themes/Blau/theme.toml"), Settings { theme_folder: "Blau".into(), ..Default::default() });
        std::fs::create_dir_all(theirs.parent().unwrap()).unwrap();
        std::fs::write(&theirs, "first").unwrap();
        write_file(&file, &s, &boss, "").unwrap();
        let (a, b) = (d.join("a"), d.join("b"));
        assert!(take(&file, &a).unwrap() && take(&file, &b).unwrap());
        std::fs::write(b.join("themes/Blau/theme.toml"), "b's own colours").unwrap();
        std::fs::write(&theirs, "second one").unwrap();
        write_file(&file, &s, &boss, "").unwrap();
        assert!(take(&file, &a).unwrap() && take(&file, &b).unwrap());
        let read = |u: &Path| std::fs::read_to_string(u.join("themes/Blau/theme.toml")).unwrap();
        assert_eq!((read(&a).as_str(), read(&b).as_str()), ("second one", "b's own colours"));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn nothing_of_the_administrators_own_folders_goes_out() {
        let t: toml::Table = toml::from_str(
            r"git_path = 'C:\Users\Boss\git.exe'
ide_path = 'C:\Program Files\ide.exe'
background_image = 'C:\Users\Boss\AppData\Roaming\X\themes\Blau\background.png'
app_icon = 'C:\Users\Boss\AppData\Roaming\X\other.ico'
pinned = ['C:\Users\Boss\Private']
search_history = ['secret']
catch_explorer_windows = true
",
        )
        .unwrap();
        let out = to_share(&t, r"C:\Users\Boss\AppData\Roaming\X", r"c:\users\boss");
        assert_eq!(out.keys().collect::<Vec<_>>(), ["background_image", "ide_path"]);
        assert_eq!(out["background_image"].as_str(), Some(r"%SETTINGS%\themes\Blau\background.png"));
        assert_eq!(is_under(r"C:\Users\Bossy\x", r"C:\Users\Boss"), None);
    }

    #[test]
    fn a_broken_file_changes_nothing() {
        let d = folder("broken");
        let (home, file) = (user(&d, "ann", "show_hidden = true\n"), d.join("all-users.zip"));
        std::fs::write(&file, "= not settings").unwrap();
        assert!(take(&file, &home).is_err());
        assert_eq!(std::fs::read_to_string(home.join("settings.toml")).unwrap(), "show_hidden = true\n");
        assert!(!home.join(TAKEN).exists());
        std::fs::remove_dir_all(d).unwrap();
    }

    /// A name that is no longer a setting would let the administrator's value through.
    #[test]
    fn what_is_kept_are_settings_that_exist() {
        let src = include_str!("../../rf-settings/src/lib.rs");
        for k in OWN_KEYS {
            assert!(src.contains(&format!("pub {k}: ")), "{k}");
        }
        assert!(is_own("pinned") && !is_own("w11_look") && !is_own("theme_folder"));
    }
}
