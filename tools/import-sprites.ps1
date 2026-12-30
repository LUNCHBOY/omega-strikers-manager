# Run from Windows PowerShell 5.1 or PowerShell 7 on Windows.
# .\tools\import-sprites.ps1 -Slug juno
# Without -Slug, import every available new roster sheet from target/art.
# Source indices 0..3 idle/ready/hit/KO, 4..7 run, 8..11 strike,
# 12 dash, 13..15 primary/secondary/ultimate. Optional <slug>_casts.png
# supplies rows 6..9 directly. -Airborne uses OUTPUT indices 0..39.
[CmdletBinding()]
param(
    [string[]]$Slug,
    [string]$InputDir = "$PSScriptRoot/../target/art",
    [string]$OutputDir = "$PSScriptRoot/../assets/sprites",
    [ValidateRange(50,110)][int]$StandingHeight = 96,
    [ValidateRange(0,39)][int[]]$Airborne = @(),
    [switch]$CheckOnly
)
$ErrorActionPreference = 'Stop'
$roster = 'juno','asher','atlas','luna','drekar','aimi','rune','zentaro','rasmus'
if (!$Slug) {
    $Slug = @($roster | Where-Object { Test-Path -LiteralPath "$InputDir/$_.png" })
    if (!$Slug) { throw "No new roster 4x4 sheets found in $InputDir" }
}
foreach ($id in $Slug) {
    if ($roster -notcontains $id) { throw "Unsupported or protected striker: $id" }
}
Add-Type -AssemblyName System.Drawing
if (!('StrikerGrid' -as [type])) {
    Add-Type -Path "$PSScriptRoot/StrikerGrid.cs"
}

function Read-StrikerGrid([string]$Path) {
    $bitmap = [Drawing.Bitmap]::new((Resolve-Path -LiteralPath $Path).Path)
    try {
        $rect = [Drawing.Rectangle]::new(0,0,$bitmap.Width,$bitmap.Height)
        $data = $bitmap.LockBits($rect, [Drawing.Imaging.ImageLockMode]::ReadOnly,
            [Drawing.Imaging.PixelFormat]::Format32bppArgb)
        try {
            $pixels = [int[]]::new($rect.Width * $rect.Height)
            [Runtime.InteropServices.Marshal]::Copy($data.Scan0,$pixels,0,$pixels.Length)
            return [StrikerGrid]::new($pixels,$rect.Width,$rect.Height)
        } finally { $bitmap.UnlockBits($data) }
    } finally { $bitmap.Dispose() }
}

foreach ($slugName in $Slug) {
    $id = $slugName.ToLowerInvariant()
    $core = Read-StrikerGrid "$InputDir/$id.png"
    $casts = $null
    if (Test-Path -LiteralPath "$InputDir/${id}_casts.png") {
        $casts = Read-StrikerGrid "$InputDir/${id}_casts.png"
    }
    $atlas = $core.Bake($casts,$StandingHeight,$Airborne)
    if ($core.Report) { Write-Warning "$id $($core.Report)" }
    if ($casts -and $casts.Report) { Write-Warning "$id casts $($casts.Report)" }
    Write-Output "$id 512x1280, idle $($core.IdleHeight)px, expanded casts $($null -ne $casts)"
    if ($CheckOnly) { continue }
    $dest = [IO.Directory]::CreateDirectory($OutputDir).FullName
    $bitmap = [Drawing.Bitmap]::new(512,1280)
    try {
        $rect = [Drawing.Rectangle]::new(0,0,512,1280)
        $data = $bitmap.LockBits($rect,[Drawing.Imaging.ImageLockMode]::WriteOnly,
            [Drawing.Imaging.PixelFormat]::Format32bppArgb)
        try {
            [Runtime.InteropServices.Marshal]::Copy($atlas,0,$data.Scan0,$atlas.Length)
        } finally { $bitmap.UnlockBits($data) }
        $bitmap.Save("$dest/${id}_sheet.png",[Drawing.Imaging.ImageFormat]::Png)
    } finally { $bitmap.Dispose() }
}
