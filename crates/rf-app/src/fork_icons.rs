//! The W11 style: Windows' own pictures for the items of a shell folder that have no file behind them, the Network's computers, printers
//! and cameras among them. The original draws a folder or a sheet of paper for each. They are asked of the user's Windows, not shipped.

use super::*;

impl FolderView {
    pub(super) fn w11_picture(&self, ei: u32, px: u32, cx: &mut Context<Self>) -> Option<Arc<RenderImage>> {
        if crate::settings::w11_edition() < crate::fork_run::W11_FILES {
            return None;
        }
        let Location::Shell { parsing: folder, .. } = self.location() else { return None };
        let item = self.shell_items.get(ei as usize)?;
        // (a real file or folder has its picture already; a computer, `\\nas`, stands in no folder)
        if item.fs_path.as_deref().is_some_and(|p| p.parent().is_some()) {
            return None;
        }
        if in_device(folder) {
            // a phone answers one question at a time: the picture of the type, which Windows has at hand
            let e = self.entries.get(ei as usize)?;
            return self.images.update(cx, |c, cx| c.windows_icon(Path::new("sftp://device"), e, px, cx));
        }
        // (a computer's own picture is asked of the computer: one that is off kept a worker waiting, and the row without a picture.
        // Windows draws nearly all of them as this one)
        let computer = item.is_folder && item.parsing.starts_with(r"\\");
        let parsing = if computer { rf_win::shellfolder::THIS_PC.to_string() } else { item.parsing.clone() };
        self.images.update(cx, |c, cx| c.shell_icon(&parsing, px, cx))
    }
}

/// Whether a shell folder is a phone's or a camera's, or in one: Windows names those by the device's own path.
fn in_device(parsing: &str) -> bool {
    parsing.contains(r"\\?\")
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_phone_is_told_from_the_network() {
        assert!(super::in_device(r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\\\?\usb#vid_0000&pid_0000#1#{6ac27878-a6fa-4155-ba85-f98f491d4f33}\SID-{1}"));
        assert!(!super::in_device(rf_win::shellfolder::NETWORK) && rf_win::sftp::is_sftp(std::path::Path::new("sftp://device")));
    }
}
