//! What our own installer (installers/setup.iss) needs from the program and Velopack did for the original: an uninstall for ALL users.
//!
//! WHY every user of the PC: the default file manager is a choice each user makes, written in that user's part of the registry. With
//! the program in Program Files, an administrator's uninstall would take it away from the others too, and a folder verb that names a
//! program that is gone leaves Windows unable to open any folder for them. So each user's choices are undone there, signed in or not.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LUID, WPARAM};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_BACKUP_NAME, SE_PRIVILEGE_ENABLED, SE_RESTORE_NAME, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_USERS, RegLoadKeyW, RegOverridePredefKey, RegUnLoadKeyW};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW,
    TerminateProcess,
};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE};
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR};
use windows_registry::{CURRENT_USER, LOCAL_MACHINE, USERS};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const WINLOGON: &str = r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon";
const PROFILES: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList";

/// Undoes one user's choices. `hive` is that user's part of the registry and `classes` its classes, as paths under HKEY_CURRENT_USER
/// (which [`undo_every_user`] points at HKEY_USERS meanwhile; the tests use a scratch key).
fn undo_user(hive: &str, classes: &str) {
    if crate::default_fm::is_enabled(classes) {
        let _ = crate::default_fm::disable(classes);
    }
    let _ = crate::dialog_reg::disable(classes);
    let writable = |key: &str| CURRENT_USER.options().read().write().open(format!(r"{hive}\{key}"));
    if let Ok(run) = writable(RUN_KEY) {
        for name in [rf_brand::ID, rf_brand::LOOK_RUN] {
            // (only an entry that starts this program: the name of DirectLook's could be another's)
            if run.get_string(name).is_ok_and(|c| rf_brand::is_ours(&c)) {
                let _ = run.remove_value(name);
            }
        }
    }
    if let Ok(k) = writable(WINLOGON)
        && k.get_string("Shell").is_ok_and(|v| crate::shell_switch::is_ours(&v))
    {
        let _ = k.remove_value("Shell");
    }
}

/// HKEY_CURRENT_USER is HKEY_USERS for this process while it lives: the undoing code then reaches any user's keys unchanged.
struct EveryUser;

impl EveryUser {
    fn new() -> Option<EveryUser> {
        unsafe { RegOverridePredefKey(HKEY_CURRENT_USER, Some(HKEY_USERS)) }.is_ok().then_some(EveryUser)
    }
}

impl Drop for EveryUser {
    fn drop(&mut self) {
        let _ = unsafe { RegOverridePredefKey(HKEY_CURRENT_USER, None) };
    }
}

/// A registry file of a user who is not signed in, open under HKEY_USERS until this goes.
struct Loaded(HSTRING);

impl Loaded {
    fn new(name: &str, file: &Path) -> Option<Loaded> {
        let name = HSTRING::from(name);
        let r = unsafe { RegLoadKeyW(HKEY_USERS, &name, &HSTRING::from(file)) };
        if r.is_err() {
            log::warn!("uninstall: {}: {r:?}", file.display());
        }
        r.is_ok().then_some(Loaded(name))
    }
}

impl Drop for Loaded {
    fn drop(&mut self) {
        let r = unsafe { RegUnLoadKeyW(HKEY_USERS, &self.0) };
        if r.is_err() {
            log::warn!("uninstall: a user's registry stays open until the next start of Windows: {r:?}");
        }
    }
}

/// Opening another user's registry file asks for these two, which an administrator has but switched off.
fn allow_loading() {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token).is_err() {
            return;
        }
        for name in [SE_BACKUP_NAME, SE_RESTORE_NAME] {
            let mut luid = LUID::default();
            if LookupPrivilegeValueW(PCWSTR::null(), name, &mut luid).is_ok() {
                let one = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }] };
                let _ = AdjustTokenPrivileges(token, false, Some(&one), 0, None, None);
            }
        }
        let _ = CloseHandle(token);
    }
}

/// Undoes the choices of every user of the PC. Needs administrator rights. False when some user's could not be reached.
pub fn undo_every_user() -> bool {
    let Ok(list) = LOCAL_MACHINE.open(PROFILES) else { return false };
    let Ok(sids) = list.keys() else { return false };
    let people: Vec<(String, PathBuf)> = sids
        // (people's accounts, local or of a domain, and Entra ID's; not Windows' own)
        .filter(|s| s.starts_with("S-1-5-21-") || s.starts_with("S-1-12-1-"))
        .filter_map(|s| Some((s.clone(), PathBuf::from(list.open(&s).ok()?.get_string("ProfileImagePath").ok()?))))
        .collect();
    allow_loading();
    let Some(_every) = EveryUser::new() else { return false };
    let mut all = true;
    for (sid, home) in people {
        if USERS.open(&sid).is_ok() {
            undo_user(&sid, &format!("{sid}_Classes"));
            continue;
        }
        let file = home.join("NTUSER.DAT");
        // (a profile whose folder is gone has nothing to undo)
        if !file.is_file() {
            continue;
        }
        // (a name of our own: Windows opens the user's under the SID if they sign in at this moment)
        let name = format!("{}-undo", rf_brand::ID);
        let hive = Loaded::new(&name, &file);
        let classes = Loaded::new(&format!("{name}_Classes"), &home.join(r"AppData\Local\Microsoft\Windows\UsrClass.dat"));
        all &= hive.is_some() && classes.is_some();
        if hive.is_some() || classes.is_some() {
            undo_user(&name, &format!("{name}_Classes"));
        }
    }
    all
}

/// The other processes started from a program in `dir`.
fn processes_in(dir: &Path) -> Vec<(u32, String)> {
    let dir = format!(r"{}\", dir.display().to_string().trim_end_matches('\\')).to_lowercase();
    let mut out = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap, &mut e).is_ok();
        while more {
            let pid = e.th32ProcessID;
            if pid != std::process::id()
                && let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
            {
                let (mut buf, mut len) = ([0u16; 1024], 1024u32);
                if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok() {
                    let path = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
                    if path.starts_with(&dir) {
                        out.push((pid, path));
                    }
                }
                let _ = CloseHandle(p);
            }
            more = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    out
}

unsafe extern "system" fn close_if_ours(hwnd: HWND, ours: LPARAM) -> BOOL {
    let pids = unsafe { &*(ours.0 as *const Vec<u32>) };
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pids.contains(&pid) && IsWindowVisible(hwnd).as_bool() {
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    true.into()
}

/// Ends the programs that run from `dir`: their windows are closed as with the X, and what still runs after a moment is ended (the
/// app stays in the background after its last window). The taskbar's guard goes last: when the Dock ends it gives the taskbar back.
pub fn end_programs_in(dir: &Path) {
    let guard = rf_brand::GUARD_EXE.to_lowercase();
    let others = |with_guard: bool| -> Vec<u32> { processes_in(dir).into_iter().filter(|(_, p)| with_guard || !p.ends_with(&guard)).map(|(pid, _)| pid).collect() };
    let gone = |with_guard: bool, secs: u64| {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            if others(with_guard).is_empty() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        false
    };
    let pids = others(false);
    if !pids.is_empty() {
        let _ = unsafe { EnumWindows(Some(close_if_ours), LPARAM(&pids as *const Vec<u32> as isize)) };
    }
    for (with_guard, secs) in [(false, 4), (true, 4)] {
        if gone(with_guard, secs) {
            continue;
        }
        for pid in others(with_guard) {
            unsafe {
                if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, pid) {
                    let _ = TerminateProcess(p, 0);
                    let _ = CloseHandle(p);
                }
            }
        }
        gone(with_guard, 3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Another user's registry has its classes beside it (`<sid>` and `<sid>_Classes`), not inside: our choices go from both, another
    /// program's folder handler comes back, and what is not ours stays.
    #[test]
    fn a_users_choices_are_undone_in_both_parts_of_their_registry() {
        let hive = format!(r"Software\rf-fork-setup-test-{}", std::process::id());
        let classes = format!("{hive}_Classes");
        let exe = format!(r"C:\Program Files\X\{}", rf_brand::EXE);
        CURRENT_USER.create(&hive).unwrap();
        CURRENT_USER.create(&classes).unwrap();
        crate::default_fm::enable(&exe, &classes).unwrap();
        assert!(crate::default_fm::is_enabled(&classes));
        let apps = format!(r"{hive}\Software\RegisteredApplications");
        assert!(CURRENT_USER.open(&apps).unwrap().get_string(rf_brand::NAME).is_ok(), "the registration is in the user's own part");
        let run = CURRENT_USER.create(format!(r"{hive}\{RUN_KEY}")).unwrap();
        run.set_string(rf_brand::ID, format!("\"{exe}\" --background")).unwrap();
        run.set_string("Another", r"C:\another.exe").unwrap();
        let logon = CURRENT_USER.create(format!(r"{hive}\{WINLOGON}")).unwrap();
        logon.set_string("Shell", format!(r"C:\X\{}", rf_brand::GUARD_EXE)).unwrap();

        undo_user(&hive, &classes);

        assert!(!crate::default_fm::is_enabled(&classes));
        assert!(CURRENT_USER.open(format!(r"{classes}\Folder\shell\open")).is_err(), "no folder verb is left");
        assert!(CURRENT_USER.open(&apps).unwrap().get_string(rf_brand::NAME).is_err());
        assert!(run.get_string(rf_brand::ID).is_err() && run.get_string("Another").is_ok());
        assert!(logon.get_string("Shell").is_err());
        // someone else's shell stays
        logon.set_string("Shell", "other.exe").unwrap();
        undo_user(&hive, &classes);
        assert!(logon.get_string("Shell").is_ok());
        drop((run, logon));
        let _ = CURRENT_USER.remove_tree(&hive);
        let _ = CURRENT_USER.remove_tree(&classes);
    }

    #[test]
    fn programs_are_told_by_their_folder() {
        let me = std::env::current_exe().unwrap();
        // (this process itself is never one of them)
        assert!(!processes_in(me.parent().unwrap()).iter().any(|(pid, _)| *pid == std::process::id()));
        let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        assert!(!processes_in(&windows).is_empty());
        assert!(processes_in(Path::new(r"C:\no such folder")).is_empty());
    }
}
