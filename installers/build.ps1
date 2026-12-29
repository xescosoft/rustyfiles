# Makes the normal installer (Inno Setup 6) of one or more brands from what brands\build.ps1 gathered, in installers\propis\<version>\.
#   powershell -ExecutionPolicy Bypass -File installers\build.ps1 xesco-files
param([Parameter(Mandatory, ValueFromRemainingArguments)][string[]]$Brands)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$iscc = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe" |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 was not found (winget install JRSoftware.InnoSetup)' }
# ours: the author's three numbers and our fourth
$version = [regex]::Match((Get-Content "$root\brands\version.txt" -Raw -Encoding UTF8), '(?m)^\d+\.\d+\.\d+\.\d+').Value
if (-not $version) { throw 'brands\version.txt has no version like 1.3.5.1' }
$out = "$PSScriptRoot\propis\$version"
[void](New-Item $out -ItemType Directory -Force)
foreach ($brand in $Brands) {
    $dir = @($brand, "$root\brands\$brand", "$root\brands\private\$brand") | Where-Object { Test-Path "$_\brand.txt" } | Select-Object -First 1
    if (-not $dir) { throw "$brand`: no brand.txt" }
    $dir = (Resolve-Path $dir).Path
    $b = @{}
    foreach ($line in Get-Content "$dir\brand.txt" -Encoding UTF8) { if ($line -match '^(\w+)\s*=\s*(.*?)\s*$') { $b[$matches[1]] = $matches[2] } }
    $stage = "$root\target\brands\$($b.id)"
    if (-not (Test-Path "$stage\$($b.id).exe")) { throw "$brand`: build it first (brands\build.ps1 $brand)" }
    $built = (Get-Item "$stage\$($b.id).exe").VersionInfo.FileVersion
    if ($built -ne $version) { throw "$brand`: the program is $built and brands\version.txt says $version; build it again" }
    # the texts, with this brand's name, in UTF-8 with the mark Inno Setup tells it by
    $texts = "$root\target\brands\$($b.id)-setup"
    [void](New-Item $texts -ItemType Directory -Force)
    $utf8 = New-Object Text.UTF8Encoding($true)
    [IO.File]::WriteAllText("$texts\LICENSE.txt", [IO.File]::ReadAllText("$root\LICENSE"), $utf8)
    foreach ($f in Get-ChildItem "$PSScriptRoot\text\credits.*.txt") {
        [IO.File]::WriteAllText("$texts\$($f.Name)", [IO.File]::ReadAllText($f.FullName).Replace('{NAME}', $b.name).Replace('{PUBLISHER}', $b.publisher), $utf8)
    }
    & $iscc /Qp "/DName=$($b.name)" "/DId=$($b.id)" "/DPublisher=$($b.publisher)" "/DSupport=$($b.support)" "/DVersion=$version" "/DStage=$stage" "/DTexts=$texts" "/DBrand=$dir" "/DOut=$out" "$PSScriptRoot\setup.iss"
    if ($LASTEXITCODE) { throw "$brand`: Inno Setup failed ($LASTEXITCODE)" }
    $setup = Get-Item "$out\$($b.id)-$version-Setup.exe"
    '{0}  {1:N1} MB  SHA-256 {2}' -f $setup.Name, ($setup.Length / 1MB), (Get-FileHash $setup).Hash.ToLower()
}
