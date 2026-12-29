# Provar a Windows 10

No tenim cap Windows 10. Un PC real és el millor; una màquina virtual serveix per a gairebé tot.

**Què no resol una màquina virtual:** no té la targeta gràfica de debò, i per tant el vidre del Dock (HyperGlass), la brillantor, la
bateria, el Wi-Fi i el Bluetooth no s'hi poden donar per provats.

## Crear-la amb Hyper-V (Windows 11 Pro)

1. **Activar Hyper-V.** PowerShell com a administrador. Demana reiniciar.

   ```powershell
   Enable-WindowsOptionalFeature -Online -FeatureName Microsoft-Hyper-V-All
   ```

2. **Baixar Windows 10** de la [pàgina oficial de Microsoft](https://www.microsoft.com/software-download/windows10). L'eina de
   creació de mitjans pot desar un fitxer ISO (uns 5-6 GB). No baixar-lo de cap altre lloc.
3. **Crear la màquina:** Administrador de Hyper-V › Nova › Màquina virtual. Generació 2, 4 GB de memòria, 2 processadors, disc de 64 GB,
   xarxa «Default Switch» i l'ISO baixat.
4. **Instal·lar Windows 10 Pro** amb un compte local de proves. Cal una llicència de Windows per a la màquina virtual.
5. **Fer un punt de control** («net») abans d'instal·lar res nostre, per poder-hi tornar.

Amb 16 GB de memòria, tancar els programes grossos abans d'engegar-la. Hyper-V pot xocar amb altres programes de màquines virtuals.

## Què provar-hi

1. L'instal·lador de cada marca: per a tots els usuaris i només per a mi.
2. Amb **dos comptes** a la màquina: desinstal·lar «per a tots» ha de desfer també els canvis de l'usuari que no ha entrat.
   **Encara no s'ha pogut comprovar enlloc.** A l'ordinador on ho vam provar (Windows 11 preliminar, 26300) Windows no deixa muntar el
   registre d'un altre usuari a cap programa: `reg load` també falla (codi 87), fins i tot amb el fitxer del mateix Windows. La prova
   és `a_signed_out_users_choices_are_undone` (`crates/rf-win/src/fork_setup.rs`), com a administrador.
3. La llista de [dock-windows.md](dock-windows.md#3-prova-manual-uns-30-minuts-per-pc), començant per com recuperar la barra.
4. «Activa permanentment»: tancar la sessió, tornar a entrar i mirar que el Dock hi és sense obrir res.
