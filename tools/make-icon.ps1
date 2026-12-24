# Generates assets/icon.ico (classic BMP frames, no external tools).
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File tools\make-icon.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$outDir = Join-Path $root 'assets'
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$outFile = Join-Path $outDir 'icon.ico'

function New-RoundRectPath([single]$x, [single]$y, [single]$w, [single]$h, [single]$r) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = $r * 2
    $p.AddArc($x, $y, $d, $d, 180, 90)
    $p.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $p.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90)
    $p.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $p.CloseFigure()
    return $p
}

function New-IconFrame([int]$s) {
    $bmp = New-Object System.Drawing.Bitmap $s, $s, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)
    $k = $s / 256.0

    # Dark rounded tile
    $tile = New-RoundRectPath (10 * $k) (10 * $k) (236 * $k) (236 * $k) (58 * $k)
    $bg = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 14, 17, 23))
    $g.FillPath($bg, $tile)
    $edge = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(255, 44, 54, 72)), ([single](8 * $k))
    $g.DrawPath($edge, $tile)

    # Green ring
    $ring = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(255, 61, 220, 132)), ([single](20 * $k))
    $g.DrawEllipse($ring, [single](62 * $k), [single](62 * $k), [single](132 * $k), [single](132 * $k))

    # Play triangle
    $pts = @(
        (New-Object System.Drawing.PointF ([single](108 * $k)), ([single](88 * $k))),
        (New-Object System.Drawing.PointF ([single](108 * $k)), ([single](168 * $k))),
        (New-Object System.Drawing.PointF ([single](176 * $k)), ([single](128 * $k)))
    )
    $fg = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 242, 245, 247))
    $g.FillPolygon($fg, $pts)

    $g.Dispose()
    $rect = New-Object System.Drawing.Rectangle 0, 0, $s, $s
    $data = $bmp.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $stride = $data.Stride
    $pixels = New-Object byte[] ($stride * $s)
    [System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $pixels, 0, $pixels.Length)
    $bmp.UnlockBits($data)
    $bmp.Dispose()

    $andRow = [int]([Math]::Ceiling($s / 32.0) * 4)
    $andSize = $andRow * $s
    $ms = New-Object System.IO.MemoryStream
    $bw = New-Object System.IO.BinaryWriter($ms)
    # BITMAPINFOHEADER (height doubled for XOR + AND masks)
    $bw.Write([uint32]40)
    $bw.Write([int32]$s)
    $bw.Write([int32]($s * 2))
    $bw.Write([uint16]1)
    $bw.Write([uint16]32)
    $bw.Write([uint32]0) # BI_RGB
    $bw.Write([uint32]($s * $s * 4 + $andSize))
    $bw.Write([int32]0); $bw.Write([int32]0)
    $bw.Write([uint32]0); $bw.Write([uint32]0)
    for ($y = $s - 1; $y -ge 0; $y--) { $bw.Write($pixels, $y * $stride, $s * 4) }
    $bw.Write((New-Object byte[] $andSize))
    $bw.Flush()
    return $ms.ToArray()
}

$sizes = @(16, 20, 24, 32, 40, 48, 64, 128)
$frames = New-Object System.Collections.ArrayList
foreach ($s in $sizes) { [void]$frames.Add([byte[]](New-IconFrame $s)) }

$ms = New-Object System.IO.MemoryStream
$bw = New-Object System.IO.BinaryWriter($ms)
$bw.Write([uint16]0)
$bw.Write([uint16]1)
$bw.Write([uint16]$frames.Count)
$offset = 6 + (16 * $frames.Count)
for ($i = 0; $i -lt $frames.Count; $i++) {
    $s = $sizes[$i]
    $frame = $frames[$i]
    $bw.Write([byte]$(if ($s -ge 256) { 0 } else { $s }))
    $bw.Write([byte]$(if ($s -ge 256) { 0 } else { $s }))
    $bw.Write([byte]0)
    $bw.Write([byte]0)
    $bw.Write([uint16]1)
    $bw.Write([uint16]32)
    $bw.Write([uint32]$frame.Length)
    $bw.Write([uint32]$offset)
    $offset += $frame.Length
}
foreach ($frame in $frames) { $bw.Write($frame) }
$bw.Flush()
[System.IO.File]::WriteAllBytes($outFile, $ms.ToArray())
Write-Output "Wrote $outFile ($((Get-Item $outFile).Length) bytes, $($frames.Count) sizes)"
