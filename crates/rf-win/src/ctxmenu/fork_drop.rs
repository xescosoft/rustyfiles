//! What other programs add to the menu of a drop made with the right button (WinRAR's submenu, PowerToys' "Resize pictures here"): their
//! `DragDropHandlers`, which File Explorer asks for the folder the items were let go in, with the items as they were dragged. Copy,
//! move and shortcuts stay our own.

use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::IShellExtInit;

use super::*;

/// The registry keys File Explorer reads for a drop on `dest`.
fn classes(dest: &Path) -> [&'static str; 2] {
    if dest.parent().is_none() { ["Drive", "Folder"] } else { ["Directory", "Folder"] }
}

fn class_id(s: &str) -> Option<GUID> {
    GUID::try_from(s.trim().strip_prefix('{')?.strip_suffix('}')?).ok()
}

/// The handlers for a drop on `dest`, each once, without the ones switched off in Windows or found hanging in this run.
fn handlers(dest: &Path) -> Vec<GUID> {
    let blocked = crate::pkgverbs::blocked();
    let mut out: Vec<GUID> = Vec::new();
    for class in classes(dest) {
        let Ok(key) = windows_registry::CLASSES_ROOT.open(format!(r"{class}\shellex\DragDropHandlers")) else { continue };
        for name in key.keys().into_iter().flatten() {
            // the id is the key's value, or the key's own name
            let value = key.open(&name).and_then(|k| k.get_string("")).unwrap_or_default();
            if let Some(id) = class_id(&value).or_else(|| class_id(&name))
                && !out.contains(&id)
                && !blocked.contains(&id)
                && !crate::menuskip::is_left_out(&id)
            {
                out.push(id);
            }
        }
    }
    out
}

fn ask(clsid: &GUID, dest: &Pidl, dir: &Path, items: &[PathBuf], data: &IDataObject) -> anyhow::Result<Option<(u64, Vec<ShellItem>)>> {
    unsafe {
        let init: IShellExtInit = CoCreateInstance(clsid, None, CLSCTX_INPROC_SERVER)?;
        init.Initialize(Some(dest.0), data, None)?;
        let cm: IContextMenu = init.cast()?;
        let hmenu = CreatePopupMenu()?;
        if let Err(e) = cm.QueryContextMenu(hmenu, 0, 1, 0x7FFF, CMF_NORMAL).ok() {
            let _ = DestroyMenu(hmenu);
            return Err(e.into());
        }
        let cm3: Option<IContextMenu3> = cm.cast().ok();
        let cm2: Option<IContextMenu2> = cm.cast().ok();
        init_submenu(cm3.as_ref(), cm2.as_ref(), hmenu, 0);
        let mut rows = read_menu(&cm, cm3.as_ref(), cm2.as_ref(), hmenu, 0, None);
        trim_separators(&mut rows);
        let id = NEXT_SESSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let session = Session { id, cm, site: None, dir: Some(dir.to_path_buf()), hmenu, deferred: Vec::new(), ext: None, items: items.to_vec() };
        // (a program with nothing to say for these items: its session ends here)
        if rows.iter().all(|r| r.separator) {
            return Ok(None);
        }
        keep_session(session);
        Ok(Some((id, rows)))
    }
}

/// The rows other programs have for `items` let go in the folder `dest`, program by program, each with the session its commands run
/// in ([`invoke`], [`release`]). Call on the menu thread (`sta::run_menu`).
pub fn build(items: &[PathBuf], dest: &Path) -> Vec<(u64, Vec<ShellItem>)> {
    let ids = handlers(dest);
    if ids.is_empty() || items.is_empty() {
        return Vec::new();
    }
    let ready = parse(dest).and_then(|pidl| Ok((pidl, data_object_for(items)?)));
    let (pidl, data) = match ready {
        Ok(r) => r,
        Err(e) => {
            log::debug!("drop menu: {e:#}");
            return Vec::new();
        }
    };
    let mut out = Vec::new();
    for id in ids {
        match ask(&id, &pidl, dest, items, &data) {
            Ok(rows) => out.extend(rows),
            // (WinRAR registers a 32-bit twin that a 64-bit program cannot load)
            Err(e) => log::debug!("drop menu: {{{id:?}}}: {e:#}"),
        }
        // (more would push the first ones' sessions out)
        if out.len() == MAX_SESSIONS {
            break;
        }
    }
    crate::extpin::pin_loaded();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drive_and_a_folder_have_their_own_handlers() {
        assert_eq!(classes(Path::new(r"C:\")), ["Drive", "Folder"]);
        assert_eq!(classes(Path::new(r"C:\a")), ["Directory", "Folder"]);
        assert!(class_id("{B41DB860-64E4-11D2-9906-E49FADC173CA}").is_some());
        assert!(class_id("WinRAR").is_none());
    }

    /// What this PC's programs offer: `cargo test -p rf-win fork_drop -- --ignored --nocapture`.
    #[test]
    #[ignore = "depends on the programs installed"]
    fn the_programs_of_this_pc() {
        let dir = std::env::temp_dir().join(format!("rf-drop-menu-{}", std::process::id()));
        let to = dir.join("to");
        std::fs::create_dir_all(&to).unwrap();
        let file = dir.join("a.txt");
        std::fs::write(&file, b"x").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        crate::sta::run_menu(move |_| {
            let rows = build(&[file], &to);
            let _ = tx.send(rows.iter().map(|(_, r)| format!("{:?}", r.iter().map(|i| (&i.label, i.icon.is_some(), i.children.iter().map(|c| &c.label).collect::<Vec<_>>())).collect::<Vec<_>>())).collect::<Vec<_>>());
            for (id, _) in rows {
                release(id);
            }
        });
        println!("{:#?}", rx.recv_timeout(std::time::Duration::from_secs(20)).unwrap());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
