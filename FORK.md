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
- Xesco Files ha de dir de forma visible «basat en rustyfiles, d'Özer Güzel», amb enllaç: a l'instal·lador, a «Quant a» i al README. L'instal·lador inclou les llicències.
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
- La nostra versió es diu **Xesco Files**, amb logo propi. No fa servir el nom ni el logo de rustyfiles com a seus: la llicència MIT no dona drets sobre la marca.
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

Hi haurà dues modalitats del mateix programa:

| | Normal (Inno Setup) | Velopack |
|---|---|---|
| Per a qui | Tots els usuaris (per defecte) o només l'actual | Només l'usuari actual |
| Carpeta | Arxius de programa, o la de l'usuari | `%LOCALAPPDATA%` |
| Administrador | Sí, per a tots els usuaris | No |
| Pregunta | Sí, assistent complet | No |
| Actualitzar | Executar l'instal·lador nou | Sol, des de les nostres Releases |

Primer es fa la normal. La de Velopack necessita Releases pròpies per actualitzar-se.

L'instal·lador normal:

- Pregunta per a qui s'instal·la, carpeta i icona a l'escriptori. Si ja hi és, pregunta si es vol actualitzar, i ho fa a
  la mateixa carpeta.
- Mostra la llicència MIT i els crèdits de l'autor original.
- Editor: Xescosoft, perquè la versió modificada la fem nosaltres. L'assistent no porta el logo de Xescosoft; la icona
  de Xesco Files sí que en porta el símbol.
- No toca el gestor de fitxers per defecte: és un ajust de cada usuari i es tria dins del programa («Activa permanentment», també
  com a casella sense marcar el primer cop).
- No canvia mai l'aspecte: en una instal·lació nova es veu el del programa original i una actualització deixa el que hi havia.
  Qui té activat un estil nostre en rep les novetats, però no el que hagi canviat a mà.
  Única excepció: el logo que la 1.3.5.1 posava a l'Inici passa a ser els quatre quadrats.
- Un administrador pot donar el seu tema i els seus ajustos a tots els usuaris, amb un botó de Configuració. Mai ho fa l'instal·lador sol.
- Les dues modalitats s'han de detectar entre elles, per no quedar instal·lades alhora sense voler.

Arxius de programa no fa anar el programa més lent. Configuració, índex i complements van a les carpetes de cada usuari.

Els instal·ladors van a [`installers/`](installers/README.md).

### Marques

El programa pot sortir amb més d'una marca. Xesco Files n'és una.

- Un sol codi a `master`; la marca es tria en compilar. Cap branca per marca. Com funciona: [`docs/fork/marques.md`](docs/fork/marques.md).
- Només es distribueix el que surt de `brands\build.ps1`, mai un `cargo build` directe.
- **Cada versió es publica amb totes les marques alhora**, amb el mateix número de versió.
- **Número de versió: quatre xifres, `1.3.5.1`.** Les tres primeres són de l'autor (`Cargo.toml`, no es toquen) i l'última és nostra
  ([`brands/version.txt`](brands/version.txt)). Puja a cada versió que surt i torna a 1 quan passem a una versió nova de l'autor:
  1.3.5.1, 1.3.5.2, 1.3.6.1. Mai no surten dos instal·ladors diferents amb el mateix número.
- Cada marca té nom, icones, instal·lador, carpetes i claus de registre propis, perquè puguin conviure.
- Totes porten els mateixos crèdits i llicències de l'autor original.
- El nom o el logo d'un tercer només es fa servir amb el seu permís, i no es puja aquí sense acord.

### Abans del primer exe

- [ ] Eines: Rust 1.100 o posterior, Visual Studio Build Tools (C++) i `vpk` (Velopack).
- [x] Nom visible: Xesco Files, separat. Junt (`XescoFiles`) només en noms tècnics: exe, carpetes i registre.
- [x] Icones pròpies de cada marca.
- [x] Script d'Inno Setup 6 per a la modalitat normal: [`docs/fork/installador.md`](docs/fork/installador.md).
- [ ] Desinstal·lar net: en el codi actual, desfer els canvis de Windows depèn de Velopack i només afecta l'usuari que desinstal·la.
- [x] Actualitzador de l'autor apagat. Per tenir-ne un de nostre: clau `updates` de la marca.
- [x] Identitat pròpia: carpetes, configuració i claus de registre, perquè convisqui amb l'original.
- [ ] `packId` de Velopack i carpeta d'instal·lació.
- [x] Metadades de l'exe (`CompanyName`, `ProductName`).
- [ ] Les mateixes metadades a les opcions de `vpk`.
- [x] Enllaços a l'autor: els de suport no surten a les marques; els de crèdit es queden. Falta posar una adreça de suport nostra (`support`).
- [ ] Catàlegs `addons.json` i `themes.json`: es llegeixen del repositori de l'autor. Decidir si ho mantenim.
- [ ] Signatura de codi pròpia, o assumir avisos de SmartScreen.
- [ ] Provar-lo a Windows 11 i a Windows 10.
