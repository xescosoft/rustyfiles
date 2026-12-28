# Normes d'aquest fork

Fork no oficial de [rustyfiles](https://github.com/gelenmedya/rustyfiles), creat per **Özer Güzel (gelenmedya)**, llicència MIT.

Aquest fitxer mana sobre `AGENTS.md` i `CONTRIBUTING.md`, que són de l'autor i regulen els pull requests al seu projecte.
D'allà continuem seguint les normes de codi, compilació i proves; no les de basar-se en el `main` de l'autor ni les d'enviar PR.

## Branques

| Branca | Ús |
|---|---|
| `main` | Còpia exacta del `main` de l'autor. **Mai cap commit nostre.** Només avança amb fast-forward. |
| `master` | La nostra branca principal: normes, documents i canvis propis. |
| `feature/...`, `fix/...` | Surten de `master` i tornen a `master`. |

Remots: `origin` és el nostre fork; `upstream` és l'autor, només de lectura.

### Portar canvis de l'autor

```bash
git fetch upstream --no-tags
git switch main
git merge --ff-only upstream/main
git push origin main
git switch master
git merge main
```

Si `--ff-only` falla, `main` té alguna cosa que no hi hauria de ser: aturar-se i mirar-ho, no forçar.

## Normes

### 1. Crèdits

És una norma ètica, no només legal: davant del dubte, s'atribueix.

- Conservar `LICENSE` intacte, amb el copyright d'Özer Güzel. El nostre copyright, si cal, s'hi afegeix; no el substitueix.
- Conservar `THIRD-PARTY-NOTICES.md`, les llicències de `themes/` i `crates/rf-ui/assets/icons/LICENSE-LUCIDE`.
- Conservar els crèdits del README i els de dins del programa.
- El nostre programa ha de dir de forma visible «basat en rustyfiles, d'Özer Güzel», amb enllaç, i incloure les llicències a l'instal·lador.
- Codi, idees, icones o tipografies de tercers: anotar autor, enllaç i llicència al mateix commit que els incorpora.
- **Claude ha d'avisar** quan una feina exigeixi atribuir, o quan fer-ho sigui bona idea.

### 2. Cap contribució a l'original

- No obrir-hi PR, issues, discussions ni comentaris. No fer-hi push.
- Compte amb `gh`: comprovar que apunta a `xescosoft/rustyfiles`, o passar-hi `-R xescosoft/rustyfiles`.
- No escriure `gelenmedya/rustyfiles#123`, `@gelenmedya` ni enllaços a issues als nostres commits o PR: GitHub ho mostra a l'autor.
- El codi és públic: si l'autor en vol res, ho pot agafar o dir-nos-ho.
- **Claude ha d'avisar** si veu a GitHub cap missatge de l'autor o relacionat amb el fork. No respondre sense acord.

### 3. No confondre ningú

- El README de l'autor avisa contra webs i còpies falses. No ens hem de presentar mai com la versió oficial.
- Per distribuir una versió modificada: nom i logo propis. La llicència MIT no dona drets sobre la marca.
- No redistribuir els instal·ladors originals: enllaçar les Releases de l'autor.
- No usar la signatura de codi de l'autor (SignPath).
- Les incidències de la nostra versió són nostres: cap enllaç de suport ha de portar els usuaris a l'autor.

### 4. Tags i GitHub Actions

- **No pujar mai tags `v*` ni fer `git push --tags`**: `release.yml` publicaria una Release amb el nom de l'autor.
- Abans d'activar cap workflow heretat, revisar-lo a `master`.

### 5. Altres llicències

- GPUI (`gelenmedya/rf-gpui`) és Apache-2.0: conservar la llicència i els avisos, i indicar els fitxers modificats.
- Dependències MPL-2.0: si se'n modifica un fitxer i es distribueix, cal publicar aquell fitxer.
- Tipografies OFL: no es poden vendre soles i conserven la seva llicència.
- No afegir dependències GPL, LGPL o AGPL (`deny.toml`) sense parlar-ne abans.

### 6. Autoria dels commits

- Cap commit ni PR nostre porta Claude o Anthropic com a autor o coautor: ni `Co-Authored-By`, ni «Generated with Claude Code».
- Els commits de l'autor original no es reescriuen mai, portin el que portin.

## Canvis petits i separats

Per reduir conflictes amb l'autor: codi nostre en fitxers o crates propis, no reformatar (`cargo fmt` prohibit) i mirar
primer si n'hi ha prou amb un add-on (`docs/addons.md`).

## Documentació nostra

Va a [`docs/fork/`](docs/fork/README.md). La resta de `docs/` és de l'autor i no es toca.

## El nostre exe

Objectiu: un sol instal·lador x64 per a Windows 11 i Windows 10. L'autor diu que Windows 10 funciona però està menys
provat i perd alguns efectes, com Mica. Cal provar cada versió nostra als dos sistemes.

Ha de ser un instal·lador amb assistent, no silenciós com l'original:

- Preguntar si s'instal·la només per a l'usuari actual o per a tots els usuaris (aquest cas demana administrador).
- Preguntar carpeta, accessos directes i si es vol com a gestor de fitxers per defecte (desmarcat).
- Mostrar la llicència i els crèdits de l'autor original.
- Desinstal·lar-ho tot net.

Els instal·ladors van a [`installers/`](installers/README.md).

### Abans del primer exe

- [ ] Eines: Rust 1.100 o posterior, Visual Studio Build Tools (C++) i `vpk` (Velopack).
- [ ] Decidir nom i logo.
- [ ] Triar l'eina de l'instal·lador. Velopack, tal com el fa servir l'autor, instal·la per usuari i sense preguntar; per a tots els usuaris cal repensar també l'actualitzador.
- [ ] Actualitzador: `REPO`, `NIGHTLY_REPO` i l'API de Releases a `crates/rf-app/src/installer.rs`. Si no, la nostra versió es pot substituir per l'oficial.
- [ ] Identitat pròpia: `packId` de Velopack, carpeta d'instal·lació, carpeta de configuració i claus de registre, perquè convisqui amb l'original.
- [ ] Metadades de l'exe (`CompanyName`, `ProductName`): `build.rs` dels crates i opcions de `vpk`.
- [ ] Enllaços a l'autor: `settings_view.rs`, `bench_view.rs`, `whats_new.rs`, `look/viewers/markdown.rs` (rf-app), `addrcmd.rs` (rf-core), `shell.rs` (rf-win). Els de suport es canvien; els de crèdit es queden.
- [ ] Catàlegs `addons.json` i `themes.json`: es llegeixen del repositori de l'autor. Decidir si ho mantenim.
- [ ] Signatura de codi pròpia, o assumir avisos de SmartScreen.
- [ ] Provar-lo a Windows 11 i a Windows 10.
