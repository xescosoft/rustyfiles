#requires -Version 5.1
# Writes one text file with the licences and copyright notices of the third-party code compiled into our
# Windows programs, so the installer can ship it. Why: LICENSE covers our code and THIRD-PARTY-NOTICES.md
# the fonts and icons; neither carries the notices of the Rust crates inside the exe.
#
#   powershell -File installers\licences.ps1 -Out <file>
param(
    [Parameter(Mandatory = $true)][string]$Out
)

$ErrorActionPreference = 'Stop'
# Keep this file ASCII: PowerShell 5.1 reads a script without a BOM as ANSI.

$programs = 'rf-app', 'rf-dialog', 'rf-shellguard', 'rf-elevate', 'rf-launcher'
$target = 'x86_64-pc-windows-msvc'
$ownRepo = 'https://github.com/xescosoft/rustyfiles'

# resolved now, against the caller's folder, because we change folder below
$Out = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out)
$root = Split-Path -Parent $PSScriptRoot
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$env:PATH = (Join-Path $env:USERPROFILE '.cargo\bin') + ';' + $env:PATH

# ---- which packages ----
# Why `cargo tree` and not `cargo metadata`: metadata --offline stops unless every crate of every workspace
# member is downloaded, dev-dependencies and unused tools included. tree only needs what these programs use,
# and resolves their features alone. -e normal leaves out dev and build dependencies.
$treeArgs = @('tree', '--locked', '--offline', '--target', $target, '-e', 'normal', '--prefix', 'none', '-f', '{p}|{l}|{r}')
foreach ($p in $programs) { $treeArgs += '-p', $p }

$oldEncoding = [Console]::OutputEncoding
Push-Location $root
try {
    [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
    $tree = & cargo @treeArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo tree failed ($LASTEXITCODE). If a crate is not downloaded, build the programs once first." }
    $sysroot = (& rustc --print sysroot)
}
finally {
    [Console]::OutputEncoding = $oldEncoding
    Pop-Location
}

# ---- where each package's source is ----
$registries = @(Get-ChildItem (Join-Path $cargoHome 'registry\src') -Directory)
$checkouts = @{}

function Get-CheckoutCrates([string]$url, [string]$commit) {
    # cargo names a checkout <repo>-<hash>\<short commit>; index its crates by name, once
    $repo = ($url.TrimEnd('/') -split '/')[-1] -replace '\.git$', ''
    $key = "$repo|$commit"
    if (-not $checkouts.ContainsKey($key)) {
        $base = Get-ChildItem (Join-Path $cargoHome 'git\checkouts') -Directory |
            Where-Object { $_.Name -like "$repo-*" } |
            ForEach-Object { Get-ChildItem $_.FullName -Directory } |
            Where-Object { $commit.StartsWith($_.Name) } |
            Select-Object -First 1
        if (-not $base) { throw "no checkout of $url at $commit" }
        $index = @{}
        foreach ($m in Get-ChildItem $base.FullName -Recurse -Filter Cargo.toml) {
            $text = [IO.File]::ReadAllText($m.FullName)
            if ($text -match '(?ms)^\[package\].*?^name\s*=\s*"([^"]+)"') { $index[$matches[1]] = $m.DirectoryName }
        }
        $checkouts[$key] = @{ Root = $base.FullName; Crates = $index }
    }
    $checkouts[$key]
}

function Get-ManifestAuthors([string]$dir, [string]$repoRoot) {
    $text = [IO.File]::ReadAllText((Join-Path $dir 'Cargo.toml'))
    $section = [regex]::Match($text, '(?ms)^\[package\]\s*?$(.*?)(?=^\[|\z)').Groups[1].Value
    # a git crate may take its authors from the workspace it sits in
    if ($repoRoot -and $section -match '(?m)^authors(\.workspace\s*=\s*true|\s*=\s*\{\s*workspace\s*=\s*true)') {
        $text = [IO.File]::ReadAllText((Join-Path $repoRoot 'Cargo.toml'))
        $section = [regex]::Match($text, '(?ms)^\[workspace\.package\]\s*?$(.*?)(?=^\[|\z)').Groups[1].Value
    }
    $list = [regex]::Match($section, '(?ms)^authors\s*=\s*\[((?:\s|,|"(?:\\.|[^"\\])*"|''[^'']*'')*)\]').Groups[1].Value
    @([regex]::Matches($list, '"((?:\\.|[^"\\])*)"|''([^'']*)''') |
        ForEach-Object { ($_.Groups[1].Value + $_.Groups[2].Value) -replace '\\"', '"' })
}

function Get-ManifestLicenseFile([string]$dir) {
    $text = [IO.File]::ReadAllText((Join-Path $dir 'Cargo.toml'))
    $m = [regex]::Match($text, '(?m)^license-file\s*=\s*"([^"]+)"')
    if ($m.Success) { Join-Path $dir $m.Groups[1].Value }
}

# ---- licence files ----
$namePattern = '^(LICEN[CS]E|COPYING|COPYRIGHT|NOTICE|UNLICENSE)'
$codeExtensions = '.rs', '.c', '.h', '.cpp', '.py', '.sh', '.toml', '.json', '.yml', '.yaml'

function Test-NoticeFile($file) {
    ($file.Name -match $namePattern) -and ($codeExtensions -notcontains $file.Extension.ToLower())
}

function Get-CrateFiles([string]$dir) {
    # Sub-folders too: C or assembly bundled in a crate (ring, zstd) has its own licence further down.
    # tests\ and resources\ hold sample data that is not compiled into anything.
    foreach ($f in Get-ChildItem $dir -Recurse -File) {
        if (-not (Test-NoticeFile $f)) { continue }
        $relative = $f.FullName.Substring($dir.Length + 1)
        if ($relative -match '(^|\\)(tests|resources|target)\\') { continue }
        # zstd's C sources are "BSD or GPLv2, your choice": we take BSD (its LICENSE), so the GPL text is left out
        if ((Split-Path -Leaf $dir) -like 'zstd-sys-*' -and $relative -eq 'zstd\COPYING') { continue }
        @{ Path = $f.FullName; Label = $relative }
    }
}

function Read-Notice([string]$path) {
    $text = [IO.File]::ReadAllText($path)
    # a few old files are Latin-1; read as UTF-8 their names would lose letters
    if ($text.Contains([string][char]0xFFFD)) { $text = [IO.File]::ReadAllText($path, [Text.Encoding]::GetEncoding(1252)) }
    # line ends and trailing blanks only: texts that differ in any word or copyright line stay apart
    (($text -replace "`r`n?", "`n") -replace '(?m)[ \t]+$', '').Trim("`n")
}

$packages = @()
foreach ($line in ($tree | Where-Object { $_ } | ForEach-Object { $_ -replace ' \(\*\)$', '' } | Sort-Object -Unique)) {
    $spec, $licence, $repository = $line -split '\|'
    # proc-macro crates run inside the compiler, they are not in the programs
    if ($spec -match ' \(proc-macro\)') { continue }
    if ($spec -notmatch '^(\S+) v(\S+)(?: \((.+)\))?$') { throw "unexpected line from cargo tree: $line" }
    $name, $version, $source = $matches[1], $matches[2], $matches[3]

    $repoRoot = $null
    $vendored = $false
    if (-not $source) {
        $dir = $registries | ForEach-Object { Join-Path $_.FullName "$name-$version" } | Where-Object { Test-Path $_ } | Select-Object -First 1
    }
    elseif ($source -match '^(https?|ssh)://([^?#]+)[^#]*#([0-9a-f]+)$') {
        $checkout = Get-CheckoutCrates "$($matches[1])://$($matches[2])" $matches[3]
        $repoRoot = $checkout.Root
        $dir = $checkout.Crates[$name]
    }
    elseif ($source.StartsWith((Join-Path $root 'vendor') + '\', [StringComparison]::OrdinalIgnoreCase)) {
        $vendored = $true
        $dir = $source
    }
    elseif ($source.StartsWith($root + '\', [StringComparison]::OrdinalIgnoreCase)) {
        continue   # our own workspace crates: LICENSE covers them
    }
    else { throw "unknown source for $name $version : $source" }
    if (-not $dir) { throw "source of $name $version not found" }

    $files = @(Get-CrateFiles $dir)
    $licenseFile = Get-ManifestLicenseFile $dir
    if ($licenseFile -and (Test-Path $licenseFile) -and -not ($files | Where-Object { $_.Path -eq (Resolve-Path $licenseFile).Path })) {
        $files += @{ Path = (Resolve-Path $licenseFile).Path; Label = Split-Path -Leaf $licenseFile }
    }
    # a NOTICE alone is not a licence text
    $hasText = [bool]($files | Where-Object { (Split-Path -Leaf $_.Path) -match '^(LICEN[CS]E|COPYING|UNLICENSE)' -or $_.Path -eq $licenseFile })

    # rf-gpui's compat\ holds patched copies of other projects' crates: the licence file at the top of that
    # repository carries somebody else's copyright line, so it is not given to them
    if ($repoRoot -and -not $dir.StartsWith((Join-Path $repoRoot 'compat') + '\', [StringComparison]::OrdinalIgnoreCase)) {
        # a repository of many crates keeps its licence at the top, and its NOTICE applies to all of them
        $up = $dir
        while ($up -ne $repoRoot) {
            $up = Split-Path -Parent $up
            foreach ($f in Get-ChildItem $up -File | Where-Object { Test-NoticeFile $_ }) {
                $isLicence = $f.Name -match '^(LICEN[CS]E|COPYING|UNLICENSE)'
                if ($isLicence -and $hasText) { continue }
                if ($up -ne $repoRoot -and -not $isLicence) { continue }
                $files += @{ Path = $f.FullName; Label = 'repository ' + $f.Name }
            }
            if (-not $hasText) { $hasText = [bool]($files | Where-Object { (Split-Path -Leaf $_.Path) -match '^(LICEN[CS]E|COPYING|UNLICENSE)' }) }
        }
    }

    $link = if ($repository) { $repository }
        elseif ($repoRoot) { ($source -split '[?#]')[0] }
        else { "https://crates.io/crates/$name/$version" }

    $sourceOfCode = if ($vendored) { "$ownRepo/tree/master/vendor/$(Split-Path -Leaf $dir) (our modified copy, see VENDORED.md there)" }
        elseif ($repoRoot) { $source }
        else { "https://static.crates.io/crates/$name/$name-$version.crate (unmodified)" }

    $packages += [pscustomobject]@{
        Id       = "$name $version"
        Licence  = if ($licence) { $licence } else { 'not stated' }
        Authors  = @(Get-ManifestAuthors $dir $repoRoot)
        Link     = $link
        Source   = $sourceOfCode
        Files    = $files
        HasText  = $hasText
        FromGit  = [bool]$repoRoot
    }
}

# ---- identical texts once ----
$texts = [ordered]@{}
foreach ($pkg in $packages) {
    foreach ($f in $pkg.Files) {
        $text = Read-Notice $f.Path
        if (-not $text) { continue }
        # an ordinal key: a PowerShell hashtable would merge texts that differ only in capitals
        $key = [Convert]::ToBase64String([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($text)))
        if (-not $texts.Contains($key)) { $texts[$key] = @{ Text = $text; Used = New-Object System.Collections.Generic.List[string] } }
        $use = "$($pkg.Id) ($($f.Label))"
        if (-not $texts[$key].Used.Contains($use)) { $texts[$key].Used.Add($use) }
    }
}

# ---- write ----
$rule = '=' * 100
$b = New-Object System.Text.StringBuilder
function Add-Line([string]$s = '') { [void]$b.Append($s).Append("`r`n") }

Add-Line 'THIRD-PARTY SOFTWARE LICENCES'
Add-Line $rule
Add-Line 'The Windows programs in this installation contain code written by other people. This file lists those'
Add-Line "packages (Rust crates, built for $target) with their licences, authors and copyright notices."
Add-Line 'Our own code is covered by the file LICENSE; fonts and icons by THIRD-PARTY-NOTICES.md.'
Add-Line
Add-Line '  1. Packages'
Add-Line '  2. Source code of the MPL-2.0 packages'
Add-Line '  3. Packages that ship no licence text'
Add-Line '  4. Licence texts and notices'
Add-Line
Add-Line $rule
Add-Line "1. PACKAGES ($($packages.Count))"
Add-Line $rule
Add-Line 'Rust standard library (compiled into every program)'
Add-Line '  Licence: MIT OR Apache-2.0'
Add-Line '  Copyright: The Rust Project Developers (see https://thanks.rust-lang.org)'
Add-Line '  Link: https://github.com/rust-lang/rust'
Add-Line '  Its own third-party notices are in RUST-LIBRARY-LICENCES.html, beside this file.'
Add-Line
foreach ($pkg in $packages) {
    Add-Line $pkg.Id
    Add-Line "  Licence: $($pkg.Licence)"
    if ($pkg.Authors.Count) { Add-Line "  Authors: $($pkg.Authors -join ', ')" }
    Add-Line "  Link: $($pkg.Link)"
    # a git dependency is not the published crate but a modified copy (GPUI's is rf-gpui): its licence asks to say so
    if ($pkg.FromGit) { Add-Line "  Used here: a modified copy, $($pkg.Source)" }
}

Add-Line
Add-Line $rule
Add-Line '2. SOURCE CODE OF THE MPL-2.0 PACKAGES'
Add-Line $rule
Add-Line 'These packages are under the Mozilla Public License 2.0 (https://mozilla.org/MPL/2.0/).'
Add-Line 'Their source code, in Source Code Form, is available at the addresses below.'
Add-Line
foreach ($pkg in $packages | Where-Object { $_.Licence -match 'MPL' }) {
    Add-Line "$($pkg.Id): source code at $($pkg.Source)"
}

$without = @($packages | Where-Object { -not $_.HasText })
Add-Line
Add-Line $rule
Add-Line "3. PACKAGES THAT SHIP NO LICENCE TEXT ($($without.Count))"
Add-Line $rule
Add-Line 'The source of these packages holds no licence file. What their authors declare is given here.'
Add-Line
foreach ($pkg in $without) {
    Add-Line $pkg.Id
    Add-Line "  Licence: $($pkg.Licence)"
    if ($pkg.Authors.Count) { Add-Line "  Authors: $($pkg.Authors -join ', ')" }
    Add-Line "  Link: $($pkg.Link)"
}

Add-Line
Add-Line $rule
Add-Line "4. LICENCE TEXTS AND NOTICES ($($texts.Count))"
Add-Line $rule
$n = 0
foreach ($t in $texts.Values) {
    $n++
    Add-Line
    Add-Line $rule
    Add-Line "Text $n. Applies to:"
    foreach ($u in $t.Used) { Add-Line "  $u" }
    Add-Line ('-' * 100)
    Add-Line ($t.Text -replace "`n", "`r`n")
}

[IO.Directory]::CreateDirectory((Split-Path -Parent $Out)) | Out-Null
# with a BOM, so Notepad and the installer read it as UTF-8
[IO.File]::WriteAllText($Out, $b.ToString(), (New-Object System.Text.UTF8Encoding($true)))

Write-Host "$($packages.Count) packages, $($texts.Count) distinct texts, $([math]::Round((Get-Item $Out).Length / 1KB)) KB: $Out"
if ($without.Count) {
    Write-Host "WARNING: $($without.Count) packages ship no licence text:"
    foreach ($pkg in $without) { Write-Host "  $($pkg.Id)  [$($pkg.Licence)]  $($pkg.Link)" }
}
