# Instal·ladors

| Carpeta | Què hi va |
|---|---|
| `original/<versió>/` | Instal·ladors oficials de l'autor, sense tocar. Només per estudiar-los i comparar. |
| `propis/<versió>/` | Els nostres, fets des de `master`. |

**Els binaris no es pugen a git.** El repositori és públic: pujar-hi l'original seria redistribuir-lo des d'un altre
compte, i l'autor demana baixar-lo només dels seus canals. A més, cada versió hi afegiria uns 50 MB per sempre.

## Originals

Programa d'Özer Güzel (gelenmedya), llicència MIT. Baixada oficial: <https://github.com/gelenmedya/rustyfiles/releases>

| Versió | Fitxer | SHA-256 |
|---|---|---|
| 1.3.4 (24/12/2026) | `rustyfiles-win-Setup.exe` (x64) | `7b60e9d93cbb65c26e411093ea98f3334214f4dd8e1dba09cc8efd677b7600e9` |

El fitxer no porta signatura digital. Per comprovar-lo, el hash ha de coincidir amb el que GitHub mostra a la Release:

```powershell
Get-FileHash installers\original\1.3.4\rustyfiles-win-Setup.exe
```
