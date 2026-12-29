//! What a brand of this fork says about itself in Settings › About and Updates, in place of the original's own links: whose program
//! it is based on, first and with a link (FORK.md, "Crèdits"), and where help for this version is. Our own texts are here, in the
//! three languages we write ourselves, and not in the original's translations: a text of ours there would have to be merged with
//! every change of theirs.

use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};
use rf_ui::IconName as L;

use crate::settings_view::{card, link_row, open_url, section};
use crate::theme::Palette;

struct Texts {
    based: &'static str,
    author: &'static str,
    unofficial: &'static str,
    licence: &'static str,
    coffee: &'static str,
    coffee_why: &'static str,
    help: &'static str,
    updates: &'static str,
    no_updates: &'static str,
}

const CA: Texts = Texts {
    based: "Basat en rustyfiles",
    author: "El programa original, creat per Özer Güzel",
    unofficial: "Aquesta és una versió modificada i no oficial. L'autor original no la fa ni en dona suport.",
    licence: "Llicència MIT · © Özer Güzel",
    coffee: "Convida l'autor original a un cafè",
    coffee_why: "Els diners van a Özer Güzel, no a nosaltres.",
    help: "Ajuda i errors d'aquesta versió",
    updates: "Actualitzacions",
    no_updates: "Aquesta versió no s'actualitza sola. Per actualitzar-la, executa l'instal·lador nou.",
};

const ES: Texts = Texts {
    based: "Basado en rustyfiles",
    author: "El programa original, creado por Özer Güzel",
    unofficial: "Esta es una versión modificada y no oficial. El autor original no la hace ni le da soporte.",
    licence: "Licencia MIT · © Özer Güzel",
    coffee: "Invita al autor original a un café",
    coffee_why: "El dinero va a Özer Güzel, no a nosotros.",
    help: "Ayuda y errores de esta versión",
    updates: "Actualizaciones",
    no_updates: "Esta versión no se actualiza sola. Para actualizarla, ejecuta el instalador nuevo.",
};

const EN: Texts = Texts {
    based: "Based on rustyfiles",
    author: "The original program, made by Özer Güzel",
    unofficial: "This is a modified, unofficial version. The original author does not make or support it.",
    licence: "MIT License · © Özer Güzel",
    coffee: "Buy the original author a coffee",
    coffee_why: "The money goes to Özer Güzel, not to us.",
    help: "Help and bugs of this version",
    updates: "Updates",
    no_updates: "This version does not update itself. To update it, run the new installer.",
};

fn texts() -> &'static Texts {
    match crate::i18n::active().code() {
        "ca" => &CA,
        "es-ES" | "es-419" => &ES,
        _ => &EN,
    }
}

/// The About page's rows between the version and the open source notices.
pub(crate) fn rows(p: &Palette) -> Vec<AnyElement> {
    let t = texts();
    let mut v = vec![
        section(p, &format!("{} {}", t.based, env!("CARGO_PKG_VERSION"))),
        link_row(p, "fork-original", L::Heart, t.author, Some(rf_brand::CREDIT_URL.trim_start_matches("https://")), |_, _| open_url(rf_brand::CREDIT_URL)),
        link_row(p, "fork-coffee", L::Coffee, t.coffee, Some(t.coffee_why), |_, _| open_url(crate::installer::DONATE)),
        div().px_1().text_xs().text_color(p.text_secondary).child(format!("{} {}", t.unofficial, t.licence)).into_any_element(),
    ];
    if !rf_brand::SUPPORT_URL.is_empty() {
        v.push(link_row(p, "fork-help", L::MessageSquare, t.help, Some(rf_brand::SUPPORT_URL), |_, _| open_url(rf_brand::SUPPORT_URL)));
    }
    v
}

/// The Updates card of a brand that has no address to update from.
pub(crate) fn updates_card(p: &Palette) -> AnyElement {
    let t = texts();
    card(p, L::RefreshCw, t.updates, Some(t.no_updates), div().into_any_element())
}
