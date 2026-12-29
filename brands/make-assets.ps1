# Draws a brand's icons: a folder with the company's symbol (mark.svg in the brand's folder) or, without one, a letter, and the name beside it. Nothing of the original's logo is used.
#   powershell -File brands\make-assets.ps1 -Dir brands\xesco-files -Name "Xesco Files" -Letter X -Top "#003366" -Back "#5c7c9d"
# Top is the brand's own colour; Bottom, for a gradient, and Back, the folder's back, may be left out, and
# Word, the colour of the name's second word, which is read on dark and on light.
# The letters are outlines of Bricolage Grotesque (SIL OFL 1.1, crates/rf-app/assets/fonts/OFL.txt), which rustyfiles ships.
param(
    [Parameter(Mandatory)][string]$Dir,
    [Parameter(Mandatory)][string]$Name,
    [string]$Letter = $Name.Substring(0, 1),
    [Parameter(Mandatory)][string]$Top,
    [string]$Bottom = $Top,
    [string]$Back = $Bottom,
    [string]$Word = $Back
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationCore, PresentationFramework, WindowsBase
$inv = [Globalization.CultureInfo]::InvariantCulture
$fonts = Resolve-Path (Join-Path $PSScriptRoot '..\crates\rf-app\assets\fonts')
$family = [Windows.Media.Fonts]::GetFontFamilies([Uri]("file:///" + $fonts.Path.Replace('\', '/') + '/')) |
    Where-Object { $_.Source -match 'Bricolage Grotesque 96pt' } | Select-Object -First 1
if (-not $family) { throw 'Bricolage Grotesque was not found' }
$face = New-Object Windows.Media.Typeface($family, [Windows.FontStyles]::Normal, [Windows.FontWeights]::SemiBold, [Windows.FontStretches]::Normal)

function Get-Outline([string]$text, [double]$size) {
    $f = New-Object Windows.Media.FormattedText($text, $inv, 'LeftToRight', $face, $size, [Windows.Media.Brushes]::Black, 1.0)
    $f.BuildGeometry((New-Object Windows.Point(0, 0)))
}
# The outline moved so that its box is centred on ($cx, $cy), or starts at $cx when $left is set.
function Move-Outline($g, [double]$cx, [double]$cy, [switch]$Left) {
    $b = $g.Bounds
    $x = if ($Left) { $cx - $b.X } else { $cx - $b.X - $b.Width / 2 }
    $c = $g.Clone(); $c.Transform = New-Object Windows.Media.TranslateTransform($x, ($cy - $b.Y - $b.Height / 2))
    [Windows.Media.PathGeometry]::CreateFromGeometry($c)
}
function Get-PathText($g) { ($g.ToString($inv)) -replace '^F[01]', '' }

$folder = 'M92,232 C92,187 128,151 173,151 L375,151 C400,151 424,162 440,181 L489,238 L851,238 C896,238 932,274 932,319 L932,792 C932,837 896,873 851,873 L173,873 C128,873 92,837 92,792 Z'
$front = 'M92,392 C92,347 128,311 173,311 L851,311 C896,311 932,347 932,392 L932,792 C932,837 896,873 851,873 L173,873 C128,873 92,837 92,792 Z'
$ring = 'M512,400 A170,170 0 1 0 512.01,400 Z M512,462 A108,108 0 1 1 511.99,462 Z M632,650 L742,760 L700,802 L590,692 Z'
# What is drawn on the front, in white: { Data, Opacity }. mark.svg holds only a viewBox at 0 0 and paths.
$ringMark = @{ Data = $ring; Opacity = 1.0 }
$markFile = Join-Path (Resolve-Path $Dir) 'mark.svg'
if (Test-Path $markFile) {
    $svg = [xml](Get-Content $markFile -Raw -Encoding UTF8)
    $w, $h = $svg.svg.viewBox -split ' ' | Select-Object -Last 2 | ForEach-Object { [double]::Parse($_, $inv) }
    $scale = [math]::Min(700 / $w, 405 / $h)
    $move = New-Object Windows.Media.MatrixTransform($scale, 0, 0, $scale, (512 - $w * $scale / 2), (592 - $h * $scale / 2))
    $mark = foreach ($path in $svg.svg.path) {
        $g = [Windows.Media.Geometry]::Parse($path.d).Clone(); $g.Transform = $move
        $o = if ($path.'fill-opacity') { [double]::Parse($path.'fill-opacity', $inv) } else { 1.0 }
        # (in a group: only a child's transform goes into the points)
        $group = New-Object Windows.Media.GeometryGroup; $group.Children.Add($g)
        @{ Data = Get-PathText ([Windows.Media.PathGeometry]::CreateFromGeometry($group)); Opacity = $o }
    }
} else {
    $mark = @{ Data = Get-PathText (Move-Outline (Get-Outline $Letter 520) 512 592); Opacity = 1.0 }
}

function New-Body($marks) {
    $drawn = ($marks | ForEach-Object { "<path fill=`"#ffffff`" fill-opacity=`"$($_.Opacity.ToString($inv))`" fill-rule=`"evenodd`" d=`"$($_.Data)`"/>" }) -join "`n"
    @"
<defs>
<linearGradient id="back" gradientUnits="userSpaceOnUse" x1="0" y1="151" x2="0" y2="873"><stop offset="0" stop-color="$Back"/><stop offset="1" stop-color="$Back"/></linearGradient>
<linearGradient id="front" gradientUnits="userSpaceOnUse" x1="0" y1="311" x2="0" y2="873"><stop offset="0" stop-color="$Top"/><stop offset="1" stop-color="$Bottom"/></linearGradient>
</defs>
<path fill="url(#back)" d="$folder"/>
<path fill="url(#front)" d="$front"/>
$drawn
"@
}

function Write-Icon([string]$path, $marks, [bool]$Symbol) {
    $solid = { param($c) New-Object Windows.Media.SolidColorBrush([Windows.Media.ColorConverter]::ConvertFromString($c)) }
    $grad = New-Object Windows.Media.LinearGradientBrush([Windows.Media.ColorConverter]::ConvertFromString($Top), [Windows.Media.ColorConverter]::ConvertFromString($Bottom), 90)
    $pngs = foreach ($n in 16, 20, 24, 32, 40, 48, 64, 128, 256) {
        $v = New-Object Windows.Media.DrawingVisual
        $d = $v.RenderOpen()
        $d.PushTransform((New-Object Windows.Media.ScaleTransform(($n / 1024), ($n / 1024))))
        $d.DrawGeometry((& $solid $Back), $null, [Windows.Media.Geometry]::Parse($folder))
        $d.DrawGeometry($grad, $null, [Windows.Media.Geometry]::Parse($front))
        # (a symbol on the folder of a small icon would be a few pixels: there it is drawn larger, over the folder's whole front)
        $grow = if ($n -le 32 -and $Symbol) { 1.18 } else { 1 }
        $d.PushTransform((New-Object Windows.Media.ScaleTransform($grow, $grow, 512, 592)))
        foreach ($m in $marks) {
            $white = New-Object Windows.Media.SolidColorBrush([Windows.Media.Colors]::White); $white.Opacity = $m.Opacity
            $d.DrawGeometry($white, $null, [Windows.Media.Geometry]::Parse($m.Data))
        }
        $d.Pop(); $d.Pop(); $d.Close()
        $bmp = New-Object Windows.Media.Imaging.RenderTargetBitmap($n, $n, 96, 96, [Windows.Media.PixelFormats]::Pbgra32)
        $bmp.Render($v)
        $enc = New-Object Windows.Media.Imaging.PngBitmapEncoder
        $enc.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($bmp))
        $ms = New-Object IO.MemoryStream; $enc.Save($ms)
        [pscustomobject]@{ Size = $n; Bytes = $ms.ToArray() }
    }
    $out = New-Object IO.MemoryStream; $w = New-Object IO.BinaryWriter($out)
    $w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$pngs.Count)
    $at = 6 + 16 * $pngs.Count
    foreach ($p in $pngs) {
        $w.Write([byte]($p.Size % 256)); $w.Write([byte]($p.Size % 256)); $w.Write([byte]0); $w.Write([byte]0)
        $w.Write([uint16]1); $w.Write([uint16]32); $w.Write([uint32]$p.Bytes.Length); $w.Write([uint32]$at)
        $at += $p.Bytes.Length
    }
    foreach ($p in $pngs) { $w.Write($p.Bytes) }
    [IO.File]::WriteAllBytes($path, $out.ToArray())
}

$Dir = (Resolve-Path $Dir).Path
$utf8 = New-Object Text.UTF8Encoding($false)
$note = '<!-- Made by brands/make-assets.ps1; letters: Bricolage Grotesque, SIL OFL 1.1. -->'
$body = New-Body $mark
[IO.File]::WriteAllText("$Dir\logo.svg", ("$note`n<svg xmlns=`"http://www.w3.org/2000/svg`" viewBox=`"0 0 1024 1024`">`n$body`n</svg>`n" -replace "`r`n", "`n"), $utf8)

# the name beside the logo: the first word in ink (the program swaps #f2f0ec for a dark one on a light theme), the rest in colour
$first, $rest = $Name -split ' ', 2
$whole = Move-Outline (Get-Outline $first 640) 1120 592 -Left
$x = $whole.Bounds.Right + 170
$second = if ($rest) { Move-Outline (Get-Outline $rest 640) $x 592 -Left }
$width = [math]::Ceiling($(if ($second) { $second.Bounds.Right } else { $whole.Bounds.Right }) + 20)
$words = "<path fill=`"#f2f0ec`" d=`"$(Get-PathText $whole)`"/>"
if ($second) { $words += "`n<path fill=`"$Word`" d=`"$(Get-PathText $second)`"/>" }
[IO.File]::WriteAllText("$Dir\wordmark.svg", ("$note`n<svg xmlns=`"http://www.w3.org/2000/svg`" viewBox=`"0 0 $width 1024`">`n$body`n$words`n</svg>`n" -replace "`r`n", "`n"), $utf8)

Write-Icon "$Dir\icon.ico" $mark (Test-Path $markFile)
Write-Icon "$Dir\look.ico" $ringMark
Get-ChildItem $Dir | Select-Object Name, Length | Format-Table -AutoSize
