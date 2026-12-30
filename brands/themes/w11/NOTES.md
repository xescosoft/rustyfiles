# Estil W11

Tema perquè qui ve de Windows 11 s'hi trobi com a casa.

| Fitxer | Què és |
|---|---|
| `theme.toml` | Carpeta de tema: colors clar i fosc, tipografia i aparença. S'instal·la com a `themes\W11\`. |
| `start.svg` | Quatre quadrats blaus per al botó d'Inici del Dock. Dibuixats per nosaltres. |
| `settings.toml` | Ajustos de finestra i Dock. Els apliquen dos interruptors separats, «Estil W11» i «Dock com el de Windows 11» (els `dock_`), a `crates/rf-app/src/fork_run.rs`. En apagar-se tornen els valors de l'usuari. No engega el Dock. |
| `../familiar/settings.toml` | L'«Estil Familiar»: els mateixos colors i mides, amb les icones del programa. |
| `crates/rf-app/src/fork_search.rs` | Camp de cerca i «Aquest equip». |

S'activen des de tres llocs: el menú de la cantonada de la finestra, **Aparença › Tema** i **Xesco Files i Windows**. En una instal·lació nova
vénen apagats i es veu l'aspecte del programa original.

Va dins del programa, i per tant de l'instal·lador de cada marca. **Actualitzar no canvia mai l'aspecte**, tret del logo que la 1.3.5.1 posava a l'Inici, que passa a ser els quatre quadrats. Si es canvia `theme.toml` o la
part de finestra de `settings.toml`, cal pujar `EDITION` a `fork_run.rs`: qui ja té l'estil activat veu un avís que hi ha novetats.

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
| Bateria del Dock: s'omple segons la càrrega i pren color segons l'estat. Té interruptor propi (Dock i escriptori) i es pot fer servir sense l'estil. | `rf-app/src/dock/w11_battery.rs` |
| Barra gairebé negra o clara, segons el tema; color propi si es vol (`dock_bar_color`). | `rf-app/src/dock/look.rs`, `w11_side.rs` |
| Costat dret compacte, sense ratlles, amb els símbols de la lletra d'icones del Windows de l'usuari (no la distribuïm). | `rf-app/src/dock/w11_side.rs`, `plan.rs` |
| Botó d'Inici amb quatre quadrats blaus dibuixats aquí. El logotip de Windows és una marca de Microsoft: no se'n copia el fitxer. | `start.svg` |

## Escriptori remot

L'interruptor «Lleuger per Escriptori remot» és a part de l'estil i ve activat a les nostres marques. Mentre la sessió és remota
(`SM_REMOTESESSION`), no hi ha Mica, acrílic, HyperGlass ni animacions; en tornar a l'ordinador, tornen. Es mira cada 3 segons.
No detecta programes com TeamViewer o AnyDesk, que mostren la sessió normal. Per veure-ho sense connexió: `RUSTYFILES_REMOTE=1`.

## Què continua diferent

- La configuració és a baix del lateral, i hi ha els botons de tauler lateral i de tasques.
- La barra del Dock és opaca, sense el Mica de Windows.
- Inici, safata, calendari i centre de control són els del programa. No hi ha Vista de tasques ni ginys.

## Contrast (WCAG AA, calculat sobre els colors opacs)

- Text principal i secundari: passen a tot arreu, en clar i fosc.
- Text terciari i vermell d'error sobre una **fila triada** en fosc (3,3 i 3,6), i vermell en clar (4,3): no arriben a 4,5.
- El color d'èmfasi és de l'usuari i no s'ha comprovat.

## No comprovat

El Dock en clar i en altres pantalles, Windows 10, l'aplicació de `[appearance]` en triar el tema des de Configuració, menús oberts, i les altres vistes
(icones, columnes).
