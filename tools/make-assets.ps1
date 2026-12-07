<#
.SYNOPSIS
  Draws the package logos (a simple clock face) into package\Assets.
  Only needed if the logo design changes; the PNG files are kept in the repository.
#>
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$assets = Join-Path $PSScriptRoot '..\package\Assets'
New-Item -ItemType Directory -Force $assets | Out-Null

function New-Logo([int]$size, [string]$name) {
  $bitmap = New-Object System.Drawing.Bitmap $size, $size
  $g = [System.Drawing.Graphics]::FromImage($bitmap)
  $g.SmoothingMode = 'AntiAlias'
  $g.Clear([System.Drawing.Color]::Transparent)

  $pad = $size * 0.08
  $box = New-Object System.Drawing.RectangleF $pad, $pad, ($size - 2 * $pad), ($size - 2 * $pad)
  $back = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 32, 36, 48))
  $g.FillEllipse($back, $box)

  $stroke = [Math]::Max(1.5, $size * 0.07)
  $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), $stroke
  $pen.StartCap = 'Round'; $pen.EndCap = 'Round'
  $inset = $size * 0.2
  $g.DrawEllipse($pen, $inset, $inset, ($size - 2 * $inset), ($size - 2 * $inset))

  # Hands at about ten past ten.
  $c = $size / 2
  $g.DrawLine($pen, $c, $c, ($c - $size * 0.13), ($c - $size * 0.10))
  $g.DrawLine($pen, $c, $c, ($c + $size * 0.16), ($c - $size * 0.13))

  $g.Dispose()
  $bitmap.Save((Join-Path $assets $name), [System.Drawing.Imaging.ImageFormat]::Png)
  $bitmap.Dispose()
}

New-Logo 50 'StoreLogo.png'
New-Logo 44 'Square44x44Logo.png'
New-Logo 150 'Square150x150Logo.png'
Write-Host "Logos written to $assets"
