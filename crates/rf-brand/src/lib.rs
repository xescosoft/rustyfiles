//! What a brand of this fork is called, in one place: the visible name, and the names of its files, folders, registry keys, pipes and
//! tasks, so that brands and the original rustyfiles can be installed side by side. The values come from `brands/<name>/brand.txt`,
//! chosen with `RF_BRAND` when the program is built (build.rs); without it they are the original's, for development and its tests.
//!
//! The original program is rustyfiles by Özer Güzel (MIT): [`CREDIT_URL`] and [`CREDIT_NAME`] are shown by every brand.

use std::borrow::Cow;

include!(concat!(env!("OUT_DIR"), "/brand.rs"));

pub const CREDIT_NAME: &str = "rustyfiles, Özer Güzel";
pub const CREDIT_URL: &str = "https://github.com/gelenmedya/rustyfiles";

/// The original's name, as its texts write it.
const ORIGINAL: &str = "rustyfiles";

/// Whether a command line or a path from the registry is this brand's program. The original looked for its name anywhere in it, which
/// would also match a folder called so; a brand looks for its own exe, so it never takes the original's entries for its own.
pub fn is_ours(command: &str) -> bool {
    let c = command.to_lowercase();
    if BRANDED { c.contains(&format!("\\{ID_LOWER}.exe")) } else { c.contains(ORIGINAL) }
}

/// One of the interface's texts with the program's name in it. File and folder names get the technical name; web addresses stay.
pub fn text(s: &str) -> Cow<'_, str> {
    if BRANDED { rename(s, NAME, ID) } else { Cow::Borrowed(s) }
}

/// [`text`] for a text that lives as long as the program. The new one is kept for good: call it once for each text.
pub fn text_static(s: &'static str) -> &'static str {
    match text(s) {
        Cow::Borrowed(_) => s,
        Cow::Owned(o) => Box::leak(o.into_boxed_str()),
    }
}

fn rename<'a>(s: &'a str, name: &str, id: &str) -> Cow<'a, str> {
    if !s.contains(ORIGINAL) {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 16);
    let mut rest = s;
    while let Some(at) = rest.find(ORIGINAL) {
        let (before, after) = (&rest[..at], &rest[at + ORIGINAL.len()..]);
        out.push_str(before);
        let web = before.ends_with('/') || after.starts_with(".com") || after.starts_with("app");
        let file = before.ends_with('\\') || after.starts_with('\\') || after.starts_with(".exe") || after.starts_with('-') || after.starts_with('_');
        out.push_str(if web { ORIGINAL } else if file { id } else { name });
        rest = after;
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// The version of this copy from the author's (`CARGO_PKG_VERSION`): a brand's has our number after the three of theirs
/// (`brands/version.txt`), "1.3.5" is "1.3.5.1".
pub fn version(authors: &str) -> String {
    if BRANDED { with_ours(authors, OURS) } else { authors.to_string() }
}

fn with_ours(authors: &str, ours: u32) -> String {
    let end = authors.find(['-', '+']).unwrap_or(authors.len());
    format!("{}.{ours}{}", &authors[..end], &authors[end..])
}

/// For the build scripts: the resource script of one of the programs (icon, name, company) with the brand's instead of the original's.
/// The original's copyright stays in it, as its licence asks.
pub fn resource(rc: &str) -> String {
    if !BRANDED {
        return rc.to_string();
    }
    let mut out = String::from("#pragma code_page(65001)\n");
    for line in rc.lines() {
        let icon = match line.trim_end().trim_end_matches('"') {
            _ if !line.contains(" ICON ") => None,
            l if l.ends_with("directlook.ico") => LOOK_ICON,
            l if l.ends_with("rustyfiles.ico") => ICON,
            _ => None,
        };
        if let Some(icon) = icon {
            let id = line.split(' ').next().unwrap_or("1");
            out.push_str(&format!("{id} ICON \"{icon}\"\n"));
            continue;
        }
        if line.contains("\"LegalCopyright\"") {
            continue;
        }
        let line = resource_version(line, OURS);
        let line = line.replace("Gelen Medya", PUBLISHER).replace("rustyfiles_dialog.dll", DIALOG_DLL);
        out.push_str(&rename(&line, NAME, ID));
        out.push('\n');
        if line.contains("\"ProductName\"") {
            out.push_str("      VALUE \"LegalCopyright\", \"MIT License. Based on rustyfiles, © Özer Güzel\"\n");
        }
    }
    out
}

/// A line of a resource script with our number in its version, if it has one.
fn resource_version(line: &str, ours: u32) -> String {
    let at = line.trim_start();
    if at.starts_with("FILEVERSION") || at.starts_with("PRODUCTVERSION") {
        if let Some(l) = line.trim_end().strip_suffix(",0") {
            return format!("{l},{ours}");
        }
    }
    if at.starts_with("VALUE \"FileVersion\"") || at.starts_with("VALUE \"ProductVersion\"") {
        if let Some((head, authors)) = line.trim_end().strip_suffix('"').and_then(|l| l.rsplit_once('"')) {
            return format!("{head}\"{}\"", with_ours(authors, ours));
        }
    }
    line.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_number_follows_the_authors_three() {
        assert_eq!(with_ours("1.3.5", 1), "1.3.5.1");
        assert_eq!(with_ours("1.3.6-beta.1", 2), "1.3.6.2-beta.1");
        assert_eq!(resource_version("FILEVERSION 1,3,5,0", 7), "FILEVERSION 1,3,5,7");
        assert_eq!(resource_version("PRODUCTVERSION 1,3,5,0", 7), "PRODUCTVERSION 1,3,5,7");
        assert_eq!(resource_version("      VALUE \"FileVersion\", \"1.3.5\"", 7), "      VALUE \"FileVersion\", \"1.3.5.7\"");
        assert_eq!(resource_version("      VALUE \"ProductName\", \"x\"", 7), "      VALUE \"ProductName\", \"x\"");
        assert_eq!(resource_version("FILEOS 0x40004", 7), "FILEOS 0x40004");
    }

    #[test]
    fn a_text_gets_the_name_and_a_file_the_technical_one() {
        let r = |s| rename(s, "My Files", "MyFiles").into_owned();
        assert_eq!(r("Open in rustyfiles"), "Open in My Files");
        assert_eq!(r("rustyfiles'ı aç, rustyfiles"), "My Files'ı aç, My Files");
        assert_eq!(r(r"%LOCALAPPDATA%\rustyfiles\bench"), r"%LOCALAPPDATA%\MyFiles\bench");
        assert_eq!(r("run rustyfiles.exe --dock"), "run MyFiles.exe --dock");
        assert_eq!(r("rustyfiles."), "My Files.");
        assert_eq!(r("nothing here"), "nothing here");
    }

    #[test]
    fn web_addresses_stay_the_authors() {
        let r = |s| rename(s, "My Files", "MyFiles").into_owned();
        for s in ["https://github.com/gelenmedya/rustyfiles", "rustyfiles.com", "r/rustyfilesapp"] {
            assert_eq!(r(s), s);
        }
    }

    #[test]
    fn a_brand_shares_no_name_with_the_original() {
        if !BRANDED {
            assert_eq!((NAME, EXE, APP_ID, LOOK, PROGID), ("rustyfiles", "rustyfiles.exe", "velopack.rustyfiles", "directlook", "rustyfiles.Archive"));
            return;
        }
        for v in [NAME, ID, EXE, HELPER_EXE, HELPER_DIR, GUARD_EXE, DIALOG_DLL, PROGID, LINK, DOCK, APP_ID, LOOK] {
            assert!(!v.to_lowercase().contains("rustyfiles") && v != "directlook", "{v}");
        }
        assert!(is_ours(&format!("\"C:\\Program Files\\{ID}\\{EXE}\" \"%1\"")));
        assert!(!is_ours(r#""C:\Users\u\AppData\Local\rustyfiles\current\rustyfiles.exe" "%1""#));
        let rc = resource("1 ICON \"C:/a/rustyfiles.ico\"\n      VALUE \"CompanyName\", \"Gelen Medya\"\n      VALUE \"ProductName\", \"rustyfiles\"");
        assert!(rc.contains(ICON.unwrap()) && rc.contains(PUBLISHER) && rc.contains("Özer Güzel") && !rc.contains("Gelen Medya"));
    }
}
