# Builds one or more brands and gathers each one's files, with their own names, in target\brands\<id>\.
#   powershell -ExecutionPolicy Bypass -File brands\build.ps1 xesco-files
#   powershell -ExecutionPolicy Bypass -File brands\build.ps1 xesco-files other-brand
# Cargo always names the programs after the original (rustyfiles.exe): only what this script gathers is a brand's program.
param([Parameter(Mandatory, ValueFromRemainingArguments)][string[]]$Brands)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$crates = 'rf-app', 'rf-dialog', 'rf-shellguard', 'rf-elevate', 'rf-launcher' | ForEach-Object { '-p', $_ }
$before = $env:RF_BRAND
Push-Location $root
try {
    foreach ($brand in $Brands) {
        $dir = @($brand, "$PSScriptRoot\$brand", "$PSScriptRoot\private\$brand") | Where-Object { Test-Path "$_\brand.txt" } | Select-Object -First 1
        if (-not $dir) { throw "$brand`: no brand.txt" }
        $dir = (Resolve-Path $dir).Path
        $id = ((Get-Content "$dir\brand.txt" -Encoding UTF8) -match '^id\s*=' -replace '^id\s*=\s*', '').Trim()
        if ($id -notmatch '^[A-Za-z0-9]+$') { throw "$brand`: id '$id' is not valid" }
        $env:RF_BRAND = $dir
        & "$root\scripts\cargo-guard.cmd" build --release --locked @crates
        if ($LASTEXITCODE) { throw "$brand`: the build failed ($LASTEXITCODE)" }
        $out = "$root\target\brands\$id"
        if (Test-Path $out) { Remove-Item $out -Recurse -Force }
        [void](New-Item $out -ItemType Directory)
        $files = [ordered]@{
            'rustyfiles.exe' = "$id.exe"; 'rustyfiles-elevated.exe' = "$id-elevated.exe"; 'rustyfiles-shellguard.exe' = "$id-shellguard.exe"
            'rustyfiles_dialog.dll' = "$($id.ToLower())_dialog.dll"; 'directlook.exe' = 'directlook.exe'
        }
        foreach ($f in $files.Keys) { Copy-Item "$root\target\release\$f" "$out\$($files[$f])" }
        # the licences go with every copy
        Copy-Item "$root\LICENSE", "$root\THIRD-PARTY-NOTICES.md" $out
        & "$root\installers\licences.ps1" -Out "$out\THIRD-PARTY-LICENCES.txt" 6>$null
        Copy-Item "$(& rustc --print sysroot)\share\doc\rust\COPYRIGHT-library.html" "$out\RUST-LIBRARY-LICENCES.html"
        Get-ChildItem $out | ForEach-Object { '{0,14:N0}  {1}' -f $_.Length, $_.Name }
        "$id -> $out"
    }
} finally {
    $env:RF_BRAND = $before
    Pop-Location
}
