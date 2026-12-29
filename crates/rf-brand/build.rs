//! Reads the brand named by `RF_BRAND` and writes its names as constants. With no `RF_BRAND` every name is the original's, so that the
//! original's own tests run unchanged; such a build is for development only and is never handed out (FORK.md).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=RF_BRAND");
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let brand = std::env::var("RF_BRAND").ok().filter(|b| !b.trim().is_empty());
    let dir = brand.as_deref().map(|b| find(&root, b));
    let values = dir.as_deref().map(read).unwrap_or_default();
    let get = |key: &str, original: &str| -> String {
        match (&dir, values.get(key)) {
            (None, _) => original.to_string(),
            (Some(_), Some(v)) => v.clone(),
            (Some(d), None) => panic!("{}: `{key}` is missing", d.join("brand.txt").display()),
        }
    };
    let branded = dir.is_some();
    let name = get("name", "rustyfiles");
    let id = get("id", "rustyfiles");
    let publisher = get("publisher", "Gelen Medya");
    let support = get("support", "");
    let updates = get("updates", "");
    // The id names files, folders, registry keys, pipes and tasks: letters and digits only, and never the original's.
    assert!(id.chars().all(|c| c.is_ascii_alphanumeric()), "brand id `{id}`: letters and digits only");
    assert!(!branded || !id.eq_ignore_ascii_case("rustyfiles"), "a brand cannot use the original's name");
    assert!(!branded || !name.to_lowercase().contains("rustyfiles"), "a brand cannot use the original's name");
    for url in [&support, &updates] {
        assert!(url.is_empty() || url.starts_with("https://"), "`{url}`: an https address, or nothing");
    }

    let mut out = String::new();
    let mut text = |k: &str, v: &str| out.push_str(&format!("pub const {k}: &str = {v:?};\n"));
    text("NAME", &name);
    text("ID", &id);
    text("ID_LOWER", &id.to_lowercase());
    text("PUBLISHER", &publisher);
    text("SUPPORT_URL", &support);
    text("EXE", &format!("{id}.exe"));
    text("HELPER_EXE", &format!("{id}-elevated.exe"));
    text("HELPER_DIR", &format!("{id}-helper"));
    text("GUARD_EXE", &format!("{id}-shellguard.exe"));
    text("DIALOG_DLL", &format!("{}_dialog.dll", if branded { id.to_lowercase() } else { id.clone() }));
    text("PROGID", &format!("{id}.Archive"));
    text("LINK", &format!("{name}.lnk"));
    text("LINK_PORTABLE", &format!("{name} (portable).lnk"));
    text("DOCK", &format!("{id}-dock"));
    let app_id = if branded { format!("Xescosoft.{id}") } else { "velopack.rustyfiles".into() };
    text("APP_ID", &app_id);
    text("APP_ID_PORTABLE", &format!("{app_id}.portable"));
    // DirectLook runs in the same program, as an instance group and a start-up entry of its own
    text("LOOK", &if branded { format!("{id}-directlook") } else { "directlook".into() });
    text("LOOK_RUN", &if branded { format!("{id} DirectLook") } else { "DirectLook".into() });
    out.push_str(&format!("pub const BRANDED: bool = {branded};\n"));
    out.push_str(&format!("const OURS: u32 = {};\n", if branded { ours(&root) } else { 0 }));
    out.push_str(&format!("pub const UPDATE_REPO: Option<&str> = {:?};\n", (!updates.is_empty()).then_some(updates)));
    let file = |f: &str| -> Option<PathBuf> {
        let p = std::fs::canonicalize(dir.as_ref()?.join(f)).unwrap_or_else(|e| panic!("brand file {f}: {e}"));
        println!("cargo:rerun-if-changed={}", plain(&p));
        Some(p)
    };
    for (k, f) in [("SMALL_LOGO", "logo.svg"), ("WORDMARK", "wordmark.svg")] {
        let v = file(f).map_or("None".into(), |p| format!("Some(include_str!({:?}))", plain(&p)));
        out.push_str(&format!("pub const {k}: Option<&str> = {v};\n"));
    }
    for (k, f) in [("ICON", "icon.ico"), ("LOOK_ICON", "look.ico")] {
        out.push_str(&format!("pub const {k}: Option<&str> = {:?};\n", file(f).map(|p| plain(&p))));
    }
    std::fs::write(PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("brand.rs"), out).unwrap();
}

/// Our number of `brands/version.txt`, the fourth. The other three must be the author's in Cargo.toml: after their new version is merged
/// this stops the build until ours has been set too.
fn ours(root: &Path) -> u32 {
    let file = root.join("brands/version.txt");
    println!("cargo:rerun-if-changed={}", file.display());
    let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let line = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#')).unwrap_or_default();
    let base = std::env::var("CARGO_PKG_VERSION").unwrap();
    let base = base.split(['-', '+']).next().unwrap();
    line.strip_prefix(base)
        .and_then(|r| r.strip_prefix('.'))
        .and_then(|n| n.parse().ok())
        .filter(|n| (1..=65535).contains(n))
        .unwrap_or_else(|| panic!("brands/version.txt says `{line}`; the author's version is {base}, so ours is {base}.1 or higher"))
}

/// A path the resource compiler and `include_str!` both take (no `\\?\`, forward slashes).
fn plain(p: &Path) -> String {
    p.display().to_string().trim_start_matches(r"\\?\").replace('\\', "/")
}

/// `RF_BRAND`: a folder's path, or the name of one in `brands/` or `brands/private/`.
fn find(root: &Path, brand: &str) -> PathBuf {
    [PathBuf::from(brand), root.join("brands").join(brand), root.join("brands/private").join(brand)]
        .into_iter()
        .find(|d| d.join("brand.txt").is_file())
        .unwrap_or_else(|| panic!("RF_BRAND={brand}: no brand.txt in that folder, in brands/ or in brands/private/"))
}

/// `key = value` lines; `#` starts a comment line.
fn read(dir: &Path) -> BTreeMap<String, String> {
    let path = dir.join("brand.txt");
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split_once('=').unwrap_or_else(|| panic!("{}: `{l}` is not `key = value`", path.display())))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}
