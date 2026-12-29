# Marques

Un sol codi, diverses marques. La marca es tria en compilar, amb la variable `RF_BRAND`.

## On és cada cosa

| Què | On |
|---|---|
| Dades d'una marca pública | `brands/<marca>/` |
| Dades d'una marca que no s'ha de publicar | `brands/private/<marca>/` (git no la puja) |
| Noms de fitxers, carpetes i registre | `crates/rf-brand` |
| Crèdits i textos nostres dins del programa | `crates/rf-app/src/fork_about.rs` |

Cada carpeta de marca té `brand.txt`, `icon.ico`, `look.ico` (vista prèvia), `logo.svg` i `wordmark.svg`.

| Clau de `brand.txt` | Què és |
|---|---|
| `name` | Nom visible. |
| `id` | Nom tècnic, només lletres i xifres. **No canviar-lo un cop publicat**: anomena les carpetes i el registre de l'usuari. |
| `publisher` | Editor. |
| `support` | Adreça https d'ajuda. Buida: no es mostra. |
| `updates` | Repositori de GitHub nostre d'on s'actualitza. Buida: no s'actualitza. |

`name` i `id` no poden contenir el nom de l'original: la compilació falla.

## Versió

`brands/version.txt` porta el número sencer, el mateix per a totes les marques (norma a [`FORK.md`](../../FORK.md)). Surt al programa, a les
propietats dels exe, a l'instal·lador i a la llista de programes de Windows. «Quant a» diu també la versió de l'autor.

En portar una versió nova de l'autor, la compilació de les marques s'atura fins que es canvia aquest fitxer. Els avisos de novetats i el
magatzem de complements continuen comparant amb la versió de l'autor. Velopack només admet tres números: caldrà donar-li'l d'una altra manera.

## Compilar

```powershell
powershell -ExecutionPolicy Bypass -File brands\build.ps1 xesco-files
```

Es poden posar diverses marques seguides. El resultat queda a `target\brands\<id>\`.

**Només es distribueix el que surt d'aquest script.** Un `cargo build` normal, sense `RF_BRAND`, conserva els noms de l'original perquè
els seus tests continuïn servint: és només per desenvolupar.

## Què canvia amb la marca

- Nom, icones, editor i nom dels exe. El copyright de l'exe continua citant Özer Güzel.
- Carpetes de configuració i de dades, claus de registre, tasques programades, inici amb Windows i connexions internes.
- «Quant a»: «Basat en rustyfiles», amb enllaç a l'autor i al seu cafè. No hi ha els seus enllaços de suport.
- No surten els avisos que demanen estrelles, donacions o ressenyes en nom de l'autor, ni compartir el test de velocitat a la seva web.

## Què no canvia, expressament

- **Actualitzador:** apagat sempre, també sense marca. Mai no baixa versions de l'autor.
- Els catàlegs de complements i temes encara es llegeixen del repositori de l'autor. Pendent de decidir.
- El protocol per enviar fitxers a prop és el mateix, i es pot parlar amb l'original.
- Els senyals del vigilant de la barra de tasques són compartits. El Dock i el mode «Windows shell» són per a un sol programa alhora.
- Alguns noms interns (temporals, registre d'errors `rustyfiles.log`) es queden, per tenir menys conflictes amb l'autor.

## Icones

Les fa `brands\make-assets.ps1`: una carpeta amb el símbol de l'empresa en blanc (`mark.svg` a la carpeta de la marca) o, si no
n'hi ha, la inicial. No fan servir res del logo original; el nom està escrit en Bricolage Grotesque (OFL 1.1), que ja ve amb el
programa. La vista prèvia porta una lupa.

Els símbols són marques de cada empresa: la llicència MIT del codi **no** els cobreix.

Cada marca porta el color de la seva empresa. Xesco Files: el blau de Xescosoft, `#003366`, amb `#5c7c9d` al darrere de la carpeta.

## Després de portar canvis de l'autor

Buscar noms nous de l'original que hagin d'anar per marca: rutes, claus de registre, `rustyfiles.exe` i enllaços de suport.
