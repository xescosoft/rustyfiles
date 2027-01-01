# Xesco Files: manual del Dock

El Dock de Xesco Files és una barra que substitueix la barra de tasques de Windows.
En aquest manual, de Xesco Files en diem «el programa».

Basat en [rustyfiles](https://github.com/gelenmedya/rustyfiles), d'Özer Güzel.

Als noms de menús i opcions, els tres punts (…) són el nom del programa.

## 1. Què és i què canvia a la pantalla

El Dock ve **apagat**. Quan l'engegueu, veureu aquests canvis:

- La barra de tasques de Windows s'amaga.
- A baix apareixen tres «illes» flotants, és a dir, tres barretes separades:
  - **Esquerra:** el botó d'Inici, la cerca i, si el configureu, el temps.
  - **Centre:** les aplicacions, la Paperera de reciclatge i les Baixades.
  - **Dreta:** les icones de la safata, la xarxa, el volum, l'hora i les notificacions.
- L'escriptori el dibuixa el programa, amb el vostre fons i les vostres icones.
- La tecla Windows obre l'Inici del programa, i Alt+Tab, el seu selector de finestres.

Els vostres fitxers no es mouen. No es canvia cap opció de la barra de tasques de Windows: en apagar el Dock, torna tal com era.

Si teniu més d'una pantalla, hi ha un Dock a cadascuna. El temps, la safata, la xarxa i el volum només surten a la principal.

> Captura pendent: l'escriptori sencer amb el Dock, amb les tres illes assenyalades.

## 2. Engegar-lo i apagar-lo

### Engegar

1. Obriu el programa.
2. Aneu a la configuració, a **Dock i escriptori → Dock**.
3. Activeu **Usa el Dock de …**.

### Tenir-lo sempre, en lloc de l'Explorador

A la configuració, a la pàgina on el programa ocupa el lloc de l'Explorador, hi ha **Activa permanentment**. També surt com a casella
la primera vegada que s'obre el programa.

| | Activat | Desactivat |
|---|---|---|
| En iniciar Windows | El programa arrenca sol, sense obrir cap finestra | No arrenca |
| Carpetes i Win+E | S'obren amb el programa | S'obren amb l'Explorador |
| Dock | Hi és sempre | Si està engegat, només mentre hi ha una finestra del programa oberta |

L'Explorador de Windows continua per sota, sense que el vegeu: Windows el necessita per a la seva configuració i algunes aplicacions.

### Apagar

La manera més ràpida:

1. Feu clic dret en un espai buit del Dock.
2. Trieu **Configuració del dock**.
3. Desactiveu **Usa el Dock de …**.

També podeu fer clic dret al botó d'Inici del Dock i triar **Configuració de …**.

Amb **Activa permanentment** activat, tancar la finestra del programa **no** apaga el Dock: és la vostra barra de tasques.

> Captura pendent: la pàgina «Dock» de la configuració, amb l'interruptor principal.

### Recuperar la barra de tasques si alguna cosa falla

Proveu-ho en aquest ordre:

1. **Apagueu el Dock** com s'explica més amunt.
2. **Si el Dock s'ha tancat sol**, espereu uns segons. Un petit programa vigilant torna a mostrar la barra de tasques.
3. **Si el Dock s'ha quedat encallat:**
   1. Premeu **Ctrl+Maj+Esc** per obrir l'Administrador de tasques.
   2. Finalitzeu els processos amb el nom del programa. **No** finalitzeu el que acaba en `-shellguard`: és el vigilant.
   3. La barra de tasques torna en un o dos segons.
   4. Obriu el programa i apagueu el Dock. Si no ho feu, el Dock tornarà.
4. **Si res no funciona**, deseu la feina, reinicieu l'ordinador i aviseu el vostre suport informàtic.

#### Cas especial: el Dock en lloc de l'Explorador

Hi ha un mode experimental, **Com a intèrpret de shell de Windows**, en què Windows ja no engega la seva barra ni el seu escriptori. No ve activat. Si el teniu i alguna cosa falla:

- Premeu **Ctrl+Alt+Maj+E**.
- O bé manteniu premuda **Maj** mentre inicieu la sessió. Així Windows arrenca normal només aquella vegada.

## 3. Un passeig per les parts

### Botó d'Inici

El logotip de l'illa esquerra obre el menú Inici. Hi trobareu (a dalt o a baix, segons com s'obri):

- Un camp de cerca. Només cal començar a escriure.
- **Fixat:** les aplicacions que hi heu fixat.
- **Recomanat:** els documents que heu obert fa poc.
- **Tot:** la llista de totes les aplicacions.
- El vostre usuari, l'engranatge (configuració **de Windows**) i el botó d'energia.

Amb el **clic dret** al botó d'Inici surt una llista d'eines de Windows, com ara Aplicacions instal·lades, Executa, Terminal o Administrador de tasques.

> Captura pendent: el menú Inici obert.

### Cerca

Feu clic al quadre **Cerca** i escriviu. Troba aplicacions i fitxers. Premeu **Retorn** per obrir el resultat marcat.

### Aplicacions

A l'illa del centre hi ha les aplicacions fixades i les obertes. Al principi, les fixades són les mateixes que teníeu a la barra de Windows.

- **Un clic** obre l'aplicació o la porta al davant.
- **Un altre clic** la minimitza.
- **Un clic amb la roda** del ratolí n'obre una altra finestra.
- **El ratolí a sobre** mostra les finestres en petit.
- **La roda** sobre la icona apuja o abaixa el volum d'aquella aplicació.

Les icones creixen quan hi passeu el ratolí. Es pot desactivar (apartat 6).

Al final hi ha la **Paperera de reciclatge** i les **Baixades**.

> Captura pendent: l'illa del centre amb la vista en petit d'una finestra.

### Safata

Són les icones petites dels programes que treballen en segon pla. Les que no hi caben són darrere la fletxa **^**.

- El clic i el clic dret fan el mateix que a Windows: els decideix cada programa.
- Podeu arrossegar una icona cap a la fletxa per amagar-la, o treure-la'n per tornar-la a veure.

### Rellotge i calendari

Mostra l'hora i la data. Si hi feu clic, s'obre el calendari. Amb **Dock com el de Windows 11**, s'obren les notificacions amb el calendari a sota.

### Configuració ràpida (centre de control)

Feu clic al símbol de **xarxa** o de **volum**. S'obre un tauler amb:

- **Wi-Fi**, **Bluetooth**, cable de xarxa i bateria (segons l'ordinador).
- El que s'està reproduint (música o vídeo).
- El **volum**, la sortida de so i el micròfon.
- La **brillantor**, si la pantalla ho permet.
- Uns botons ràpids, com **Mantén despert** o **Mode d'energia**.

Amb el tema W11, el cable de xarxa (Ethernet) surt l'últim i no s'apaga des d'aquí: si el cliqueu, en veieu l'estat. Amb el **botó dret** sobre un
botó, el volum, la brillantor o la bateria surt **Configuració de…**, que porta a la pàgina de Windows que hi correspon.

**Triar i ordenar els botons.** Premeu **Edita el tauler** al mateix centre de control, o obriu **Configuració → Dock i escriptori → Safata, rellotge i centre de control**. Arrossegueu
una fila o feu servir les fletxes per canviar-ne l'ordre; l'interruptor mostra o amaga el botó. **Torna a l'ordre habitual** desfà l'ordre.

**Llum nocturna.** Un clic l'encén o l'apaga. Si Windows desa aquest ajust d'una manera que el programa no coneix, el clic obre la pàgina de
Windows, com abans.

> Captura pendent: el centre de control obert.

### Notificacions

La **campana** obre la llista d'avisos, agrupats per aplicació. Un número a la campana indica quants n'hi ha. Amb **Dock com el de Windows 11** no
hi ha campana: s'obren des del rellotge o amb Windows+N. Si el tauler demana permís, el botó us porta a la pàgina de privadesa de Windows.

### Escriptori

Té les vostres icones i el vostre fons de pantalla. Per veure'l:

- Feu **doble clic** en un espai buit del Dock, o
- premeu **Windows+D**.

Si arrossegueu una icona amb el **botó dret**, en deixar-la anar surt un menú: **Copia aquí**, **Mou aquí**, **Crea dreceres aquí** o
**Cancel·la**. A les carpetes del programa funciona igual. La paperera i les altres icones de Windows només es
poden moure de lloc. En deixar una icona, va al lloc lliure més proper.

Les opcions són a **Dock i escriptori → Escriptori**. Si les icones us surten desordenades, allà hi ha **Copia la disposició de l'escriptori de Windows**.

## 4. Tasques de cada dia

### Fixar una aplicació al Dock

1. Obriu l'aplicació.
2. Feu clic dret a la seva icona.
3. Trieu **Fixa al Dock**.

Des de l'Inici també es pot: clic dret a l'aplicació i **Fixa al Dock**. Per posar-la al menú Inici, trieu **Fixa a Inici**.

### Treure-la

Clic dret a la icona i **Treu del Dock**. A l'Inici, **Desfixa d'Inici**.

### Canviar l'ordre

Arrossegueu la icona cap a un costat i deixeu-la anar. Si no es mou, desactiveu **Bloqueja les icones** (clic dret en un espai buit del Dock).

### Canviar de finestra

- Amb el ratolí: poseu-vos sobre la icona i feu clic a la finestra petita que voleu.
- Amb el teclat: mantingueu **Alt** i premeu **Tab** fins a la finestra. Deixeu anar Alt.

### Tancar

- Una finestra: poseu el ratolí sobre la icona i feu clic a la **x** de la finestra petita.
- Totes: clic dret a la icona i **Tanca totes les finestres**.
- Si una aplicació no respon: clic dret i **Finalitza la tasca**. Perdreu el que no hàgiu desat.

### Volum

1. Feu clic al símbol de volum.
2. Moveu el control lliscant. L'altaveu del costat silencia el so.
3. Per canviar d'altaveus o auriculars, feu clic a la fletxeta.

Truc: gireu la roda del ratolí sobre el símbol de volum.

### Wi-Fi

1. Feu clic al símbol de xarxa.
2. Feu clic a la targeta **Wi-Fi** (el botó rodó l'engega i l'apaga).
3. Trieu la xarxa. Si és nova i demana contrasenya, s'obre la pàgina de Windows.

### Calendari

Feu clic al rellotge. Podeu passar al mes anterior o següent, i tornar amb **Ves a avui**.

### Esborrar notificacions

Feu clic a la campana (o al rellotge, amb **Dock com el de Windows 11**). Feu servir la **x** d'un avís o **Esborra-ho tot**.

### Reiniciar o apagar

1. Obriu l'Inici.
2. Feu clic al botó d'energia.
3. Trieu **Bloqueja**, **Suspèn**, **Tanca la sessió**, **Reinicia** o **Apaga**.
4. Per reiniciar o apagar, confirmeu a **Esteu segur?**.

## 5. Dreceres de teclat

| Drecera | Què fa |
|---|---|
| Tecla Windows | Obre o tanca l'Inici |
| Windows+1 … Windows+9, Windows+0 | Obre l'aplicació 1a … 10a del Dock |
| Windows+A | Centre de control |
| Windows+N | Notificacions |
| Windows+D | Mostra l'escriptori |
| Alt+Tab | Passa a la finestra següent |
| Alt+Maj+Tab | Passa a la finestra anterior |
| Alt + la tecla de sobre de Tab | Passa entre finestres de la mateixa aplicació |
| Al selector: fletxes, Retorn, Esc | Moure's, triar, sortir |
| Al selector, amb Alt: W o Supr | Tanca la finestra marcada |
| A l'Inici: fletxes i Retorn | Triar i obrir |
| A l'Inici: Ctrl+Retorn | Mostra l'element a la seva carpeta |
| A l'Inici: Esc | Enrere o tancar |
| Ctrl+Maj+Esc | Administrador de tasques |

Si teniu al davant un programa obert com a administrador, algunes dreceres poden fer el que fan normalment a Windows.

**Windows+S** i **Windows+Q** obren la cerca del Dock només si activeu **Win+S i Win+Q obren la cerca del Dock**.

## 6. Fer que s'assembli a Windows 11

La manera ràpida: premeu el botó de dalt a l'esquerra de la finestra i trieu el que vulgueu. En desactivar cada cosa, tornen
els vostres ajustos:

- **Dock com el de Windows 11**: barra plana, icones centrades, costat dret com el de Windows, notificacions i calendari en una sola columna
  i quatre quadrats blaus a l'Inici. L'escut de Seguretat de Windows queda amagat: es torna a mostrar amb un clic dret a la dreta del Dock.
  No engega el Dock. Si ja el teníeu activat, desactiveu-lo i torneu-lo a activar perquè amagui l'escut.
- **Estil original**: l'aspecte i la distribució de rustyfiles, amb els vostres ajustos. És el que hi ha en una instal·lació nova.
- **Estil Xescosoft**: l'original amb les nostres millores. Progrés en finestra a part, preguntes més clares, botó d'Inici blanc i panells del
  Dock amb les vores arrodonides.
- **Estil W11**: activa també **Dock com el de Windows 11**, que es pot desactivar a part. En sortir de l'estil, el Dock torna a com el teníeu.
  La finestra, amb les icones de Windows també a Xarxa. La pregunta de «ja hi ha un fitxer amb aquest nom» i el centre de control
  es veuen com els de Windows 11, amb les llistes de Wi-Fi i de Bluetooth.
- **Estil Familiar**: els mateixos colors i mides, amb les icones pròpies del programa.

Amb l'Estil W11:

- El centre de control ensenya sis botons. Per veure'n més, gireu la roda del ratolí a sobre o premeu els punts de la dreta. **Edita el tauler** i la
  captura de pantalla són a l'última pàgina.
- El clic dret a la barra buida o a un símbol obre el menú curt de Windows. Amb **Maj + clic dret** surt el menú complet del Dock.
- La finestra d'obrir i desar dels altres programes és com la de Windows 11: títol, **Organitza**, **Carpeta nova**, i a baix el nom, el tipus i els
  botons. L'Estil Xescosoft en manté la part de dalt i posa el peu ordenat igual.

A **Aquest ordinador**, cada disc ensenya l'espai lliure i com està de ple. Amb l'Estil W11, amb la barra de Windows (vermella quan queda menys
d'una desena part). Amb la resta, amb deu blocs i el percentatge: taronja a partir del 75 % i vermell a partir del 90 %.

Amb tots els estils, les icones ocultes surten centrades sobre la fletxa, cinc per fila, i la fletxa gira.

**Botó de Windows i Cerca junts amb les aplicacions** els posa a la mateixa fila que les aplicacions i amb la mateixa animació. Es mouen amb elles, al centre
o a l'esquerra. Funciona amb tots els estils. És a **Inici i cerca**, a la configuració del Dock, i al botó de dalt a l'esquerra. Desactivat, queden separats.

Només hi ha un estil actiu alhora. En actualitzar el programa, l'estil que tingueu activat rep les novetats tot sol. El que hàgiu canviat a mà es queda com el teniu.

També són a **Aparença** (els estils), a **Aspecte del Dock** (el Dock) i a sota d'**Activa permanentment** (tots).

El **color de la barra** es tria a **Aspecte del Dock**. Perquè s'hi vegi a través, trieu allà mateix **Aspecte de la barra única** › **Difuminat (acrílic)**.

També ho podeu fer a mà. A la configuració, dins de **Dock i escriptori**:

| Pàgina | Opció | Trieu |
|---|---|---|
| Aspecte del Dock | Estil del Dock | **Sempre una sola barra** |
| Aspecte del Dock | Mida del Dock | Cap al 65 % |
| Aspecte del Dock | Encongeix el Dock quan una finestra està maximitzada | Desactivat |
| Aspecte del Dock | Distància de la vora de la pantalla | 0 |
| Inici i cerca | Disposició de la barra de tasques | **Inici i cerca al mig (com a Windows 11)** |
| Inici i cerca | Cerca al Dock | **Només la icona** |
| Aspecte del Dock | Ampliació de les icones | **Desactivat** |
| Aspecte del Dock | El Dock fa servir el tipus de lletra de Windows | Activat |
| Aspecte del Dock | Color d'accent a la marca de l'aplicació activa | Activat |

Si Inici es queda a l'esquerra, les aplicacions ocupen massa: feu el Dock més petit o traieu-ne alguna.

Si us agrada tenir l'Inici a l'esquerra, com a Windows 10, trieu **Tot a l'esquerra (com a Windows 10)**.

> Captura pendent: el Dock amb aquests ajustos.

**Finestra de progrés.** En copiar o moure, el progrés pot sortir en una finestra a part, amb el gràfic de velocitat a «Més detalls».
Al cercador de la configuració escriviu *progrés* i, a **On es mostra el progrés**, trieu **Finestra a part, com Windows 11**. Els estils
Xescosoft i W11 ja la posen. Tancar-la no atura la còpia: per aturar-la, premeu la X del costat de la pausa.
Si un fitxer ja existeix, la pregunta (substituir, ometre, comparar) surt a la mateixa finestra, sota la còpia que s'espera. Si n'hi ha
més d'una, surten una sota l'altra. Tancar la finestra amb una pregunta pendent cancel·la aquella còpia.
Per treure la finestra, trieu **Barra d'estat**, **Targeta flotant** o **Només al Centre d'estat** a la mateixa opció.

**Paperera al lateral.** Un clic l'obre; amb el botó dret es restaura l'últim element eliminat o es buida, amb confirmació. També s'hi
poden arrossegar fitxers. A **Aparença → Seccions de la barra lateral** es mostra o s'amaga, i se'n tria el lloc: al final, a la llista o
entre les carpetes fixades. L'Estil W11 la posa entre les fixades.

## 7. Opcions que val la pena conèixer

| Opció | Per a què serveix |
|---|---|
| Mida del Dock | Fa tot el Dock més gran o més petit. |
| Posició del Dock | A baix, a dalt o en un costat. |
| Amaga automàticament el Dock | S'amaga i surt quan acosteu el ratolí a la vora. |
| Mostra el Dock a tots els monitors | Desactiveu-ho si només el voleu a la pantalla principal. |
| Noms sota les icones | Escriu el nom sota cada aplicació. |
| Ciutat del temps | Mostra el temps a l'illa esquerra. |
| Franja de Mostra l'escriptori | Afegeix el botó del racó, com a Windows. |
| Mostra els segons al rellotge | Afegeix els segons. |
| Mostra el nivell de la bateria | Per a portàtils. Amb l'estil W11: verda, groga per sota del 40 %, taronja per sota del 25 % i vermella per sota del 15 %. |
| Mostra les finestres de tots els escriptoris | Inclou els altres escriptoris virtuals. |
| Fes servir el centre de control de … | Si la desactiveu, s'obre la configuració ràpida de Windows. |
| Fes servir el calendari de … | Si la desactiveu, s'obre el calendari de Windows. |
| Alt+Tab obre el selector de … | Si la desactiveu, torna l'Alt+Tab de Windows. |

## 8. Problemes habituals

**Veig dues barres.**
Activeu **Amaga la barra de tasques de Windows mentre s'executa el Dock**.

**No s'amaga la barra de tasques i hi ha un missatge sobre «shellguard».**
El programa vigilant no s'ha pogut engegar. Sense ell, la barra no s'amaga, per seguretat. Aviseu el suport informàtic.

**La tecla Windows obre l'Inici de Windows.**
Activeu **La tecla Windows obre l'Inici de …** i **Fes servir el menú Inici de …**.

**Falta la icona d'un programa a la safata.**
Mireu darrere la fletxa **^**. Comproveu que **Les icones de la safata dels programes al Dock** està activat. Potser cal tancar i tornar a obrir aquell programa.

**He amagat la xarxa o el volum i no sé com recuperar-los.**
Clic dret en un espai buit de l'illa dreta, obriu **Icones mostrades** i marqueu el símbol.

**No puc arrossegar les icones.**
Desactiveu **Bloqueja les icones**.

**El Dock ha desaparegut.**
Si teniu un programa o un joc a pantalla completa, és normal. Si no, mireu si teniu activat **Amaga automàticament el Dock**. Si tampoc, obriu el programa.

**He triat «Surt» al programa i el Dock se n'ha anat.**
És normal: **Surt** ho tanca tot. Al menú del Dock només surt amb **Maj + clic dret**. El Dock torna quan obriu el programa.

**La pantalla externa es posa negra en obrir el centre de control.**
Desactiveu **Brillantor dels monitors externs**.

## 9. Diferències a Windows 10

- Les finestres minimitzades tornen sense animació.
- Si desactiveu el centre de control, el calendari o les notificacions del programa, s'obre el **Centre d'activitats** de Windows 10, i no els taulers de Windows 11.
- El mode **intèrpret de shell** (apartat 2) no és recomanable: sense l'Explorador, la configuració de Windows, les aplicacions de la Botiga i algunes finestres d'obrir i desar poden no funcionar.

El Dock està menys provat a Windows 10 que a Windows 11.
