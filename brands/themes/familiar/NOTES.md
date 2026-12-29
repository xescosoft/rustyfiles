# Familiar

Tema perquè qui ve de Windows 11 s'hi trobi com a casa.

| Fitxer | Què és |
|---|---|
| `theme.toml` | Carpeta de tema: colors clar i fosc, tipografia i aparença. S'instal·la com a `themes\Familiar\`. |
| `settings.toml` | Ajustos de finestra i Dock. L'aplica l'interruptor «Aspecte familiar» (`crates/rf-app/src/fork_run.rs`), que en apagar-se torna els valors de l'usuari. No engega el Dock. |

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

## Què no es pot només amb ajustos

| Diferència | On es canviaria (`crates/rf-app/src/`) |
|---|---|
| La fila triada porta la barreta d'èmfasi i cantonades arrodonides. | `theme.rs` (`selection_pill`), `folder_view.rs` |
| Una sola clau `selection` per a llista i tauler lateral: en clar tots dos queden blaus; a l'Explorador el tauler és gris. | `themes.rs`, `theme.rs` |
| La columna Mida diu «Calcular tamaño» a les carpetes. | `folder_view.rs` |
| La cerca de la finestra és una icona, no un camp ample «Cerca a…». | `workspace.rs` |
| El tauler lateral té seccions pròpies, Paperera i Configuració a baix; no hi ha «Aquest equip». | `workspace.rs` |
| Botons de més: tauler lateral, consola a l'adreça i tasques. | `workspace.rs` |
| La barra del Dock agafa `card_bg` (#2C2C2C / #F9F9F9), una mica més clara que la de Windows, i és opaca, sense acrílic. | `dock/look.rs` (`solid_bar_rgb`), `dock/host.rs` |
| Inici, safata, calendari i centre de control són els del programa, amb el seu aspecte. | `dock/` |
| No hi ha botó de Vista de tasques ni de ginys (el temps només si es posa una ciutat). | `dock/` |

El botó d'Inici són quatre quadrats dibuixats pel codi original, molt semblants al logotip de Windows. Es pot canviar per la icona
de la marca amb `dock_start_icon`.

## Contrast (WCAG AA, calculat sobre els colors opacs)

- Text principal i secundari: passen a tot arreu, en clar i fosc.
- Text terciari i vermell d'error sobre una **fila triada** en fosc (3,3 i 3,6), i vermell en clar (4,3): no arriben a 4,5.
- El color d'èmfasi és de l'usuari i no s'ha comprovat.

## No comprovat

El Dock en clar i en altres pantalles, Windows 10, l'aplicació de `[appearance]` en triar el tema des de Configuració, menús oberts, i les altres vistes
(icones, columnes).
