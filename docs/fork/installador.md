# Instal·lador normal

Fet amb Inno Setup 6. Un instal·lador x64 per marca, a `installers/propis/<versió>/` (git no el puja).

```powershell
powershell -ExecutionPolicy Bypass -File brands\build.ps1 xesco-files
powershell -ExecutionPolicy Bypass -File installers\build.ps1 xesco-files
```

| Peça | On |
|---|---|
| Script d'Inno Setup | `installers/setup.iss` |
| Crèdits en català, castellà i anglès | `installers/text/` |
| Tancar, seguir una actualització i desfer canvis | `crates/rf-app/src/fork_setup.rs`, `crates/rf-win/src/fork_setup.rs` |

## Què fa

- Pregunta per a qui, mostra la llicència MIT i els crèdits, i pregunta carpeta i icona a l'escriptori (sense marcar).
- No canvia el gestor de fitxers de Windows.
- Si ja hi és, pregunta si es vol actualitzar i diu les dues versions. Avisa si l'instal·lada és la mateixa o més nova. Amb el sí, va directe
  a la mateixa carpeta i modalitat, i tanca el programa si està obert.
- Actualitzar no canvia mai l'aspecte ni els ajustos. En una instal·lació nova es veu l'aspecte del programa original.
- No deixa tenir-lo dues vegades: avisa si ja hi és per a tots, només per a l'usuari o amb Velopack.
- Vol Windows 10 1809 o posterior.

## El mateix tema i ajustos per a tots els usuaris

Només en una instal·lació per a tots els usuaris: **Configuració → Sistema → Còpia de seguretat i restabliment** → **Aplica a tothom…**.
Windows demana permís d'administrador.

- Desa el tema i els ajustos de qui ho prem a `all-users.zip`, a la carpeta del programa, on només escriu un administrador.
- Cada usuari els rep un sol cop, la propera vegada que obre el programa. Després pot canviar el que vulgui.
- Si l'administrador ho torna a aplicar, tothom ho torna a rebre.
- No es comparteixen: carpetes fixades, historial, sessions, paquets d'icones, programes o imatges de la carpeta personal, ni l'ajust de
  gestor de fitxers.
- Els ajustos que tenia cada usuari queden a `settings-before-all-users.toml`, a la seva carpeta de configuració.
- **Deixa de fer-ho** treu el fitxer. Qui ja ho havia rebut es queda com està. Actualitzar el conserva i desinstal·lar l'esborra.

Codi: `crates/rf-app/src/fork_all_users.rs`.

## Desinstal·lar

Abans d'esborrar res, l'exe s'executa amb `--setup-undo` i desfà el que ha canviat a Windows. És el pas important: si una carpeta
queda apuntant a un programa esborrat, Windows no obre cap carpeta.

- **Només per a mi:** desfà els canvis de l'usuari.
- **Per a tots** (`--all-users`, amb administrador): els de tots els usuaris del PC. Si un usuari no té la sessió oberta, n'obre el
  registre un moment. També treu les tasques programades i l'ajudant d'administrador.
- Si alguna cosa no s'ha pogut desfer, ho diu i pregunta si es continua.
- La configuració de cada usuari es queda, com a l'original. Els complements només s'esborren per a l'usuari que desinstal·la.

## Llicències

`brands\build.ps1` hi posa `LICENSE`, `THIRD-PARTY-NOTICES.md` (tipografies i icones), `THIRD-PARTY-LICENCES.txt` (tot el codi de
tercers, fet per `installers\licences.ps1`) i `RUST-LIBRARY-LICENCES.html`. Qui rep el programa els ha de rebre.

## Regles

- **No canviar mai `AppId`** (`Xescosoft.<id>`) un cop publicat: és com una actualització troba la instal·lació.
- Sense signatura de codi, SmartScreen avisarà.
