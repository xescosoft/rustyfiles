//! What our own installer (installers/setup.iss) asks the program to do, in place of Velopack's hooks: it runs the installed program
//! with one of these arguments and waits for it. No window is opened.

/// Runs what the arguments ask for; `None`: this is no call of the installer.
pub(crate) fn run() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).take(2).collect();
    let all_users = args.get(1).is_some_and(|a| a == "--all-users");
    match args.first()?.as_str() {
        // before an update puts the new files in place
        "--setup-close" => {
            stop();
            Some(0)
        }
        // after an update, as the user: the Open/Save DLL and the start with Windows follow the new version
        "--setup-updated" => {
            crate::installer::after_install_or_update();
            Some(0)
        }
        // the look and the settings for all users, from the button in Settings and with an administrator's rights
        "--setup-share" => Some(crate::fork_all_users::put(Some(std::path::Path::new(args.get(1)?)))),
        "--setup-unshare" => Some(crate::fork_all_users::put(None)),
        // before an uninstall deletes the files. With administrator rights when it was installed for all users
        "--setup-undo" => Some(undo(all_users)),
        _ => None,
    }
}

fn stop() {
    rf_win::single_instance::send_to(&crate::look::ipc::app_name(), &crate::look::ipc::Msg::Quit.encode());
    crate::dock::control::stop_for_update();
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(std::path::Path::to_path_buf)) {
        rf_win::fork_setup::end_programs_in(&dir);
    }
}

fn undo(all_users: bool) -> i32 {
    crate::installer::before_uninstall();
    stop();
    let mut ok = true;
    if all_users {
        ok = rf_win::fork_setup::undo_every_user();
        ok &= rf_elevate::win::remove_for_all_users();
    } else if let Some(sid) = rf_elevate::win::user_sid().filter(|s| rf_elevate::win::task_exists(s)) {
        // the administrator helper, only when this user turned it on: Windows asks before it goes, as when it was put there
        let helper = std::env::current_exe().unwrap_or_default().with_file_name(rf_elevate::EXE_NAME);
        let r = rf_elevate::win::run_elevated(&helper, &format!("uninstall --user {sid}"));
        ok = matches!(r, rf_elevate::win::PromptResult::Ran(rf_elevate::exit::OK));
    }
    // (the folder verb is what must not stay: without its program Windows opens no folder)
    if rf_win::default_fm::is_enabled(rf_win::default_fm::CLASSES) {
        return 2;
    }
    if ok { 0 } else { 1 }
}
