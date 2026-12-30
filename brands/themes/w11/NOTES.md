# Estil W11

Tema perquè qui ve de Windows 11 s'hi trobi com a casa.

| Fitxer | Què és |
|---|---|
| `theme.toml` | Carpeta de tema: colors clar i fosc, tipografia i aparença. S'instal·la com a `themes\W11\`. |
| `start.svg` | Quatre quadrats blaus per al botó d'Inici del Dock. Dibuixats per nosaltres. |
| `settings.toml` | Ajustos de finestra i Dock. Els apliquen dos interruptors, «Estil W11» i «Dock com el de Windows 11» (els `dock_`); el primer activa també el segon, que es pot apagar sol, a `crates/rf-app/src/fork_run.rs`. En apagar-se tornen els valors de l'usuari. No engega el Dock. |
| `../xescosoft/settings.toml` | L'«Estil Xescosoft»: l'aspecte original amb les nostres millores. Sense carpeta de tema ni colors propis. |
| `../familiar/settings.toml` | L'«Estil Familiar»: els mateixos colors i mides, amb les icones del programa. |
| `crates/rf-app/src/fork_search.rs` | Camp de cerca i «Aquest equip». |

S'activen des de tres llocs: el menú de la cantonada de la finestra, **Aparença › Tema** i **Xesco Files i Windows**. En una instal·lació nova
vénen apagats i es veu l'aspecte del programa original.

Va dins del programa, i per tant de l'instal·lador de cada marca. **Actualitzar no canvia mai l'aspecte**, tret del logo que la 1.3.5.1 posava a l'Inici, que passa a ser els quatre quadrats. Si es canvia `theme.toml` o la
part de finestra de `settings.toml`, cal pujar `EDITION` a `fork_run.rs`. Qui ja té l'estil activat rep les novetats en obrir el programa (`renew_look`): només les claus noves de `settings.toml`, i el tema.

## Els estils

Un sol estil actiu alhora. L'original és no tenir-ne cap: res del que hi ha aquí no el canvia.

| | Original | Xescosoft | W11 | Familiar |
|---|---|---|---|---|
| Colors | els de l'usuari | els de l'usuari | W11 | W11 |
| Icones | del programa | del programa | de Windows, també a Xarxa | del programa |
| Progrés | on digui l'usuari | finestra a part | finestra a part | on digui l'usuari |
| Noms que ja existeixen | diàleg original | diàleg original | com el de Windows 11 | diàleg original |
| El mateix en enganxar des d'un altre equip | botons originals | una resposta per fila | una resposta per fila, com Windows 11 | una resposta per fila |
| Botó d'Inici, amb «Dock com el de Windows 11» | quadrats blaus | blanc, l'original | quadrats blaus | quadrats blaus |
| Icones ocultes del Dock | originals | 4 per fila, vores rodones | 4 per fila, vores rodones | originals |
| Centre de control | original | original | com el de Windows 11 | original |

A tots, la pregunta diu si s'està copiant o movent.

**Afegir-ne un:** una carpeta a `brands/themes` amb `settings.toml` (i `theme.toml` si té colors), una línia a cada `match` de `Look` a
`fork_run.rs`, i el nom i la descripció a `Texts`. En canviar d'estil tornen sols els valors de l'usuari.

## Origen dels colors

Recursos de tema de WinUI (`microsoft-ui-xaml`, llicència MIT) i mesura de l'Explorador de Windows 11 en fosc.
Cada valor porta la marca dins de `theme.toml`. No s'ha copiat cap icona, imatge ni fitxer de Microsoft.

**Icones:** no n'hi ha a posta. Sense carpeta `icons\`, el programa ja mostra les del Windows de cada usuari.

**Lletra:** Segoe UI Variable només pel nom. Si no hi és (Windows 10), queda la de l'usuari o Segoe UI.

**Color d'èmfasi:** el de Windows de cada usuari.

## Què coincideix

- Pestanyes a dalt, barra d'adreces, barra d'ordres, tauler lateral i llista amb les mides de l'Explorador.
- Fons foscos i clars, textos, menús acrílics i Mica.
- Panell de vista prèvia tancat i dates en format de Windows.
- Dock (vist a Windows 11, en fosc, 1920x1080 al 125 %, amb 16 aplicacions): barra plana a tota l'amplada, sense buit,
  cantonades rectes, 48 px, Inici i cerca amb les aplicacions al centre, marca d'èmfasi a l'activa, safata i rellotge a la dreta, escriptori al racó.

## Què posa el codi, amb l'estil activat

| Part | On (`crates/`) |
|---|---|
| Camp «Cerca a…» al costat de l'adreça, sense consola. En una finestra estreta torna a ser un botó. | `rf-app/src/fork_search.rs`, `workspace.rs` |
| «Aquest equip» damunt de les unitats; sense etiquetes al lateral. | `fork_search.rs`, `settings.toml` |
| Paperera entre les carpetes fixades del lateral. És la del programa original, amb els seus ajustos. | `settings.toml` |
| Fila triada sense barreta, i lateral gris en clar. | `folder_view.rs`, `recycle_view.rs`, `theme.rs` (`selected_place`) |
| Mida de les carpetes, buida. | `folder_view.rs` |
| Imatges de Windows per als equips, impressores i càmeres de Xarxa. Es demanen al Windows de l'usuari; no se'n distribueix cap. | `rf-app/src/fork_icons.rs` |
| «Substitueix o omet fitxers», amb la comparació dels dos. | `rf-app/src/fork_conflict.rs` |
| Centre de control en graella de tres, amb nom a sota i la bateria al peu. | `rf-app/src/dock/w11_centre.rs`, `cc_model.rs` |
| Icones ocultes: 4 per fila, damunt de la fletxa. | `rf-app/src/dock/tray_strip.rs`, `rf-win/src/dock/tray_strip.rs` |
| Bateria del Dock: s'omple segons la càrrega i pren color segons l'estat; endollada, verda i amb un llamp. Té interruptor propi (Dock i escriptori) i es pot fer servir sense l'estil. | `rf-app/src/dock/w11_battery.rs` |
| Barra gairebé negra o clara, segons el tema; color propi si es vol (`dock_bar_color`). | `rf-app/src/dock/look.rs`, `w11_side.rs` |
| Costat dret compacte, sense ratlles, amb els símbols i la lletra petita (Segoe UI Variable Small) del Windows de l'usuari (no les distribuïm). | `rf-app/src/dock/w11_side.rs`, `plan.rs` |
| Sense campana: el rellotge obre les notificacions amb el calendari a sota. | `rf-app/src/dock/notif_view.rs`, `cal_view.rs`, `panel_more.rs` |
| Botó d'Inici amb quatre quadrats blaus dibuixats aquí. El logotip de Windows és una marca de Microsoft: no se'n copia el fitxer. | `start.svg` |

## Escriptori remot

L'interruptor «Lleuger per Escriptori remot» és a part de l'estil i ve activat a les nostres marques. Mentre la sessió és remota
(`SM_REMOTESESSION`), no hi ha Mica, acrílic, HyperGlass ni animacions; en tornar a l'ordinador, tornen. Es mira cada 3 segons.
No detecta programes com TeamViewer o AnyDesk, que mostren la sessió normal. Per veure-ho sense connexió: `RUSTYFILES_REMOTE=1`.

## Què continua diferent

- La configuració és a baix del lateral, i hi ha els botons de tauler lateral i de tasques.
- La barra del Dock és opaca, sense el Mica de Windows.
- Inici i calendari són els del programa. El centre de control té més botons que el de Windows i el micròfon és dins de «Dispositius de sortida». No hi ha Vista de tasques ni ginys.

## Contrast (WCAG AA, calculat sobre els colors opacs)

- Text principal i secundari: passen a tot arreu, en clar i fosc.
- Text terciari i vermell d'error sobre una **fila triada** en fosc (3,3 i 3,6), i vermell en clar (4,3): no arriben a 4,5.
- El color d'èmfasi és de l'usuari i no s'ha comprovat.

## No comprovat

El Dock en clar i en altres pantalles, Windows 10, l'aplicació de `[appearance]` en triar el tema des de Configuració, menús oberts, i les altres vistes
(icones, columnes).
