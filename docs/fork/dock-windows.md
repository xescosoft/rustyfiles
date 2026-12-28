# El Dock a Windows 11 i Windows 10

Revisió feta llegint el codi (`2a06bdb34`). «Funciona» vol dir «segons el codi hauria de funcionar».

**Provat després** (28-12-2026, Windows 11 build 26300, una pantalla): el Dock s'encén i amaga la barra en menys de 2 s; en apagar-lo
torna en 1-5 s, i en matar-ne el procés, de seguida. L'ocultació automàtica i l'àrea de treball queden com abans. Inici, calendari i
centre de control s'obren.
**Cap prova a Windows 10.** Els problemes 1 i 5 ja estan arreglats al codi, sense veure-ho a Windows 10.

- **Windows 11 24H2 o posterior:** és on l'autor l'ha provat més. Cap obstacle vist al codi.
- **Windows 10 22H2 (19045):** hi ha camí per a tot i l'autor hi ha arreglat errors d'usuaris. Cal provar-lo abans d'oferir-lo.
- **Windows 10 1809 (17763, LTSC 2019):** arrenca segons el codi, però el vidre del Dock hi hauria de sortir malament. Amb el **Dock sòlid** no passa.

El Dock ve apagat (`crates/rf-settings/src/lib.rs:3387`). En encendre'l engega totes les seves parts: amaga la barra de Windows i pren la
tecla Windows, Alt+Tab i les icones de la safata.

## 1. Què funciona a cada Windows

✅ funciona segons el codi · 🟡 alternativa · ❌ no hi és · ❓ no se sap sense provar-ho

| Funció | Windows 11 | Windows 10 22H2 | Windows 10 1809 |
|---|---|---|---|
| Arrencar el programa | ✅ | ✅ | ❓ Les DLL i funcions que demana en arrencar semblen totes anteriors a 1809 (mirat a l'exe compilat) |
| Vidre del Dock (HyperGlass) | ✅ | ✅ Amb captura de pantalla, `rf-app/src/dock/backdrop.rs:312` | ❌ Problema 1. Alternativa: Dock sòlid |
| Dock visible en captures i pantalla compartida | ✅ des de 24H2; abans, com a Windows 10 | ❌ amb vidre, ✅ sòlid. `rf-glass/src/lib.rs:12-18` | ❌ amb vidre, ✅ sòlid |
| Mica i acrílic de Windows | ✅ des de 22H2 | 🟡 Colors plans, `rf-win/src/osver.rs:16`, `rf-settings/src/lib.rs:3744` | 🟡 Igual |
| Amagar la barra de Windows i tornar-la | ✅ | 🟡 Es rendeix si Windows la torna a mostrar massa, problema 2 | ❓ Mateix codi |
| Icones de la safata | ❓ Format «no mesurat», `rf-win/src/trayhost/mod.rs:11` | ❓ Igual; potser duplicats, problema 6 | ❓ Igual |
| Rellotge i calendari propis | ✅ | ✅ | ✅ |
| Notificacions al Dock | ✅ si es dona permís a Windows | ❓ Només comprovat a Windows 11, `rf-win/src/toasts/mod.rs:3` | ❓ Igual |
| No molestar | ✅ | ❓ Interfície no documentada, `rf-win/src/toasts/mute.rs:3-4` | ❓ Igual |
| Centre de control propi | ✅ | 🟡 El botó Focus obre una altra pàgina, problema 5 | 🟡 Igual |
| Notificacions de Windows (si no es fan servir les pròpies) | ✅ Win+N | 🟡 Win+A, el Centre d'activitats, `rf-win/src/dock/triggers.rs:61-75` | 🟡 Igual |
| Inici i cerca propis, tecla Windows | ✅ | ✅ | ✅ |
| Alt+Tab propi | ✅ | ✅ | ✅ |
| Números a les icones (missatges pendents) | ✅ | ✅ Provat per l'autor, `rf-win/src/dock/badges.rs:9` | ❓ |
| Aplicacions fixades de la barra | ✅ | ❓ Format «vist a Windows 11», `rf-win/src/dock/pins.rs:5` | ❓ Igual |
| Restaurar una finestra minimitzada | ✅ | 🟡 Sense animació, `rf-win/src/dock/launch.rs:263-274` | 🟡 Igual |
| Pantalla completa | ✅ | 🟡 El Dock surt de la pantalla en comptes d'amagar-se, `rf-app/src/dock/host.rs:1647-1658` | 🟡 Igual |
| Diversos monitors i escales | ✅ Llegeix l'escala de cada un, `rf-win/src/dock/monitors.rs:51` | ✅ | ✅ |
| Icones del sistema | ✅ Fluent | 🟡 MDL2, `rf-app/src/icons.rs:105-115` | 🟡 Igual |
| Menús natius foscos | ✅ | ✅ | 🟡 Clars, `rf-win/src/menu_theme.rs:47` |

Totes les rutes comencen a `crates/`.

## 2. Problemes, del pitjor al més lleu

### 1. A 1809, el vidre del Dock probablement sortirà negre

- **Es veuria:** les illes i els panells del Dock negres, en lloc de vidre.
- **Causa:** el vidre captura la pantalla i demana a Windows que no hi surti el mateix Dock (`WDA_EXCLUDEFROMCAPTURE`). Això existeix des de
  Windows 10 2004. Abans, segons
  [Microsoft](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity), actua com `WDA_MONITOR`: la
  finestra surt a la captura, però buida. No es descriu cap error, i el codi només abandona el vidre si n'hi ha.
- **Demostrat:** `glass_available()` no mira la versió (`crates/rf-settings/src/lib.rs:3753`) i només un error fa plegar
  (`crates/rf-glass/src/engine.rs:1841`, `use_affinity`).
- **Sospita:** que es vegi exactament negre. No s'ha vist.
- **Arranjament:** que `glass_available()` digui que no per a les versions de la 1 a la 19040. El Dock ja sap pintar-se opac llavors
  (`crates/rf-app/src/dock/look.rs:206`). Deixar la 0 («no s'ha pogut llegir») com fins ara.
- **Risc:** baix. No canvia res a 22H2 ni a Windows 11. La finestra principal decideix a part, amb `backdrop_in_use()` (`lib.rs:4060`): si
  s'hi tria HyperGlass, caldria la mateixa comprovació.
- **Mentrestant:** Configuració › Dock › «Dock sòlid (sense vidre)».

### 2. A Windows 10, la barra de Windows pot tornar i quedar-se

- **Es veuria:** la barra de Windows i el Dock alhora. Pot ser que la barra només surti en acostar el ratolí a la vora, perquè el Dock també
  n'activa l'ocultació automàtica.
- **Causa:** si l'Explorador torna a mostrar la barra i el Dock l'ha d'amagar més de 12 vegades en 30 segons, el Dock es rendeix. No ho torna
  a provar fins que canvien les pantalles o es reinicia l'Explorador.
- **Demostrat:** `FIGHT_MOST` i `cap_fights` a `crates/rf-shellguard/src/tbctl.rs:47-58` i `:696`. El comentari diu que ja va passar a 22H2.
- **Sospita:** cada quant passa i què ho provoca (Inici, notificacions, programes que parpellegen).
- **Arranjament:** tornar-ho a provar al cap d'uns 5 minuts, buidant `given_up`, amb el mateix límit de 12.
- **Risc:** mitjà. On la baralla no s'acabi mai, hi haurà un parpelleig breu cada 5 minuts. Fer-ho només si la prova real ho mostra.

### 3. Es pot quedar sense Dock i sense barra

- **Es veuria:** la part de baix buida. Els programes continuen oberts.
- **Causa:** un guardià (`XescoFiles-shellguard.exe`) torna la barra quan el Dock mor. No ho pot fer si:
  - algú tria «Finalitza l'arbre de processos», que també mata el guardià;
  - el Dock es penja però no mor: el guardià només mira si el procés és viu.
- **Demostrat:** `docs/design/taskbar-hide.md:149-150` ho dona per no resolt.
- **També:** si el guardià falla 5 vegades en mostrar la barra, plega sense restaurar tampoc l'ocultació automàtica
  (`crates/rf-shellguard/src/beside.rs:83`).
- **Arranjament:** una drecera «Recupera la barra de tasques» al menú Inici, que executi l'ordre de l'apartat 3. L'ordre ja existeix.
- **Risc:** baix. Amb el Dock viu no serveix, perquè la torna a amagar: la drecera l'hauria de tancar abans.

### 4. El Dock no surt a les captures ni a la pantalla compartida

- **Es veuria:** a Windows 10, i a Windows 11 anterior a 24H2, el Dock falta a les captures, gravacions i videotrucades. Molest per donar suport.
- **Causa i prova:** és el mateix mecanisme del vidre; el codi ho avisa al registre (`crates/rf-glass/src/engine.rs:1841-1849`).
- **Arranjament:** cap de petit que mantingui el vidre. Es pot explicar al text de l'ajust i recomanar el Dock sòlid.
- **Risc:** cap.

### 5. A Windows 10, el botó Focus obre Notificacions

- **Causa i prova:** `crates/rf-app/src/dock/cc_model.rs:608` obre sempre `ms-settings:notifications`. A Windows 10 l'assistent de concentració té
  pàgina pròpia, `ms-settings:quiethours`, que el programa ja coneix (`crates/rf-win/src/settingscat.rs:459`).
- **Arranjament:** obrir `quiethours` per sota de la versió 22000. **Risc:** gairebé cap.

### 6. Sospites, sense prova

- **Icones repetides** de volum, xarxa o bateria a la safata. Només es descarten per un identificador tret d'un altre projecte, no mesurat
  (`crates/rf-win/src/trayhost/own_icons.rs:87-90`).
- **Notificacions buides** o No molestar que no fa res a Windows 10.
- **Win+A a Windows 10** obre el centre de control del Dock, no el Centre d'activitats. És volgut (`crates/rf-app/src/shell/keylayer.rs:958`), però pot
  sorprendre. S'evita apagant «Fes servir el centre de control».
- **Aplicacions fixades** que falten o surten desordenades a 1809.

### Ordre proposat

Primer l'1 i el 5, petits i segurs. Després la drecera del 3. El 2, només si la prova real el mostra.

A tenir en compte: Windows 10 22H2 ja no té suport general de Microsoft des del 14 d'octubre de 2025. LTSC 2019 en té fins al 9 de gener de 2029.

## 3. Prova manual (uns 30 minuts per PC)

### Abans de res: com recuperar la barra de Windows

Tenir aquesta pàgina oberta en un altre aparell. Provar els passos en ordre i parar quan la barra torni.

1. **Apagar el Dock:** Xesco Files › Configuració › Dock › «Usa el Dock». Triga pocs segons.
2. **Tancar només el Dock:** `Ctrl+Maj+Esc` › Detalls. Clic dret a les capçaleres › Selecciona columnes › Línia d'ordres. Triar el `XescoFiles.exe`
   que hi té `--dock` › **Finalitza la tasca**. **Mai «Finalitza l'arbre de processos».** El guardià torna la barra en uns segons.
3. **Ordre de rescat**, amb el Dock ja tancat. Al Gestor de tasques › Executa una tasca nova, escriure `powershell` i enganxar-hi:

   ```powershell
   & "$env:ProgramFiles\Xesco Files\XescoFiles-shellguard.exe" --beside-guard 999999
   ```

   Si es va instal·lar només per a l'usuari, la carpeta és `$env:LOCALAPPDATA\Programs\Xesco Files`. El número és un procés que no existeix:
   el guardià entén que el Dock ha mort i torna la barra.
4. **Reiniciar l'Explorador:** Gestor de tasques › Explorador de Windows › Reinicia. Tanca les finestres de carpetes.

Si la barra torna però s'amaga sola: Configuració de Windows › Personalització › Barra de tasques › desmarcar l'ocultació automàtica.

Si el Dock torna a sortir en obrir el programa: tancar Xesco Files i posar `dock_enabled = false` a `%APPDATA%\XescoFiles\settings.toml`.

**No fer servir mai `--panic`:** és per a un altre mode i toca l'arrencada de Windows.

Comprovat al codi, no executat: `crates/rf-app/src/dock/host.rs:3454` (pas 1), `crates/rf-shellguard/src/beside.rs:77` (pas 2),
`crates/rf-shellguard/src/win/procs.rs:400` i `paths.rs:12` (pas 3), `docs/design/taskbar-hide.md:114`.

### Preparació (3 min)

- [ ] Desar la feina. Fer-ho en un PC de proves, no en el d'un client.
- [ ] Apuntar la versió: `Win+R`, `winver`. Apuntar si la barra ja s'amagava sola.
- [ ] Tenir oberts un navegador, el Bloc de notes i un programa amb icona a la safata.

### Encendre i recuperar (7 min)

- [ ] Encendre el Dock. La barra de Windows desapareix i surt el Dock.
- [ ] El vidre es veu bé, no negre. A 1809 s'espera negre: apuntar-ho, fer una foto amb el mòbil i passar a Dock sòlid.
- [ ] Apagar-lo: la barra torna i s'amaga sola o no, com abans.
- [ ] Encendre'l i fer el pas 2 de recuperació. La barra torna en menys de 10 segons.
- [ ] Amb el Dock tancat, obrir Xesco Files: el Dock torna.

### Ús normal (10 min)

- [ ] Tecla Windows: s'obre un sol Inici. Buscar i obrir un programa.
- [ ] Alt+Tab unes quantes vegades: només surt un selector.
- [ ] Minimitzar el Bloc de notes i tornar-lo amb el Dock: es veu de seguida.
- [ ] Safata: hi són totes les icones, cap repetida. El clic dret obre el menú.
- [ ] Rellotge: hora correcta i calendari.
- [ ] Provocar una notificació: el bàner no queda sota el Dock i surt a la campana.
- [ ] Centre de control: volum, brillantor, Wi-Fi i Bluetooth. Provar No molestar i el botó Focus.
- [ ] Win+A i Win+N: apuntar què s'obre.
- [ ] Captura amb `Win+Maj+S`: apuntar si hi surt el Dock.

### Casos difícils (10 min)

- [ ] Vídeo a pantalla completa (F11) dues vegades: el Dock marxa i torna, sense quedar negre.
- [ ] Obrir i tancar Inici i el centre de control 15 vegades seguides. Mirar si torna la barra de Windows (problema 2).
- [ ] Segon monitor amb una altra escala: mida correcta, i res no salta en endollar-lo i desendollar-lo.
- [ ] Maximitzar una finestra: no queda sota el Dock.
- [ ] Bloquejar i desbloquejar. Tancar sessió i tornar a entrar.
- [ ] Suspendre i reprendre.

### En acabar

- [ ] Apagar el Dock i comprovar que la barra és com al principi.
- [ ] Guardar `rustyfiles.log` i `shell-guard.log` de `%APPDATA%\XescoFiles`. Buscar-hi `keeps coming back` (problema 2) i
  `hidden from screenshots` (problema 4).

## 4. Què només pot respondre un Windows 10 real

- 1809: si el programa arrenca i si el vidre surt negre.
- Si l'Explorador torna a mostrar la barra fins que el Dock es rendeix.
- Si la safata surt completa i sense repetits.
- Si es llegeixen les notificacions i si No molestar funciona.
- Si el vidre torna bé després de la pantalla completa.
