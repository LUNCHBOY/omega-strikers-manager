[CmdletBinding(DefaultParameterSetName="Check")]
param(
    [Parameter(ParameterSetName="Capture",Mandatory)][switch]$Capture,
    [Parameter(ParameterSetName="Check")][switch]$Check,
    [string]$GameDir = "$PSScriptRoot/../target/release",
    [string]$Evidence = "$PSScriptRoot/../target/review",
    [string[]]$Screen = @()
)
$ErrorActionPreference = 'Stop'
$GameDir = (Resolve-Path -LiteralPath $GameDir).Path
$game = (Resolve-Path -LiteralPath "$GameDir/os_client.exe").Path
if ((Get-Item -LiteralPath $game).Length -eq 0) { throw 'Empty executable' }
$assetPath = "$GameDir/assets"
if(!(Test-Path -LiteralPath $assetPath)){ $assetPath = "$PSScriptRoot/../assets" }
$assetPath = (Resolve-Path -LiteralPath $assetPath).Path
$required = 'title_menu','title_continue','career','career_returning','squad_draft','squad_draft_full',
    'season_hub','season_hub_duo','season_hub_result','season_hub_pending','season_hub_done',
    'season_decks','season_decks_full','season_shop','season_shop_unavailable',
    'season_bracket','season_playoffs','season_vs','season_rewards','season_loss','season_summary',
    'breakwater','summit','afterdark'
$sizes = '1280x720','1600x900'
# Windows PowerShell -File accepts a single string for an array parameter.
# Let the proof renderer submit one comma-delimited batch for the same build.
if ($Capture -and $Screen.Count -eq 1) { $Screen = @($Screen[0] -split ',') }
if(!$Screen){$Screen=$required}
foreach($name in $Screen){
    if($Capture -and $name -cmatch '\Aproof_(reward|forge|deck|starter)_[A-Za-z0-9]+\z'){continue}
    if($required -cnotcontains $name){throw "Unknown screen $name"}
}
Add-Type -AssemblyName System.Drawing
function Test-ReviewPng([string]$Path, [string]$Size) {
    if (!(Test-Path -LiteralPath $Path -PathType Leaf)) { return $false }
    try {
        $img = [Drawing.Bitmap]::FromFile($Path)
        try {
            return ($img.RawFormat.Guid -eq [Drawing.Imaging.ImageFormat]::Png.Guid -and
                "$($img.Width)x$($img.Height)" -eq $Size)
        } finally { $img.Dispose() }
    } catch { return $false }
}
function Get-ReviewAssetStamp {
    $assets = (Get-ChildItem -LiteralPath $assetPath -Recurse -File | Sort-Object FullName | ForEach-Object {
        $_.FullName.Substring($assetPath.Length) + ' ' + (Get-FileHash -LiteralPath $_.FullName).Hash
    }) -join "`n"
    if (!$assets) { throw "Empty assets directory $assetPath" }
    $stream = [IO.MemoryStream]::new([Text.Encoding]::UTF8.GetBytes($assets))
    try { return (Get-FileHash -InputStream $stream).Hash } finally { $stream.Dispose() }
}
$stamp = (Get-FileHash -LiteralPath $game).Hash
$assetStamp = Get-ReviewAssetStamp
$run = Join-Path $Evidence ($stamp.Substring(0,12)+'-'+$assetStamp.Substring(0,12))
$issues = [Collections.Generic.List[string]]::new()
if($Capture){
    New-Item -Force -ItemType Directory -Path $run |Out-Null
    $run=(Resolve-Path -LiteralPath $run).Path
    $savedEnv = @{}
    foreach ($key in 'OS_SAVE_DIR','WGPU_BACKEND','OS_UI_SHOWCASE','OS_SCREENSHOT_PATH','OS_WINDOW_SIZE',
             'OS_OPEN_EDITOR_TEST','OS_AUTOCOMMIT_TEST','OS_CEREMONY_TEST','OS_OPEN_CLUB_HUB_TEST') {
        $savedEnv[$key] = [Environment]::GetEnvironmentVariable($key)
    }
    try {
    foreach ($key in $savedEnv.Keys) { Remove-Item -LiteralPath "Env:$key" -ErrorAction SilentlyContinue }
    $env:OS_SAVE_DIR = Join-Path $run "scratch"
    $env:WGPU_BACKEND='vulkan'
    foreach($size in $sizes){
        foreach($name in $Screen){
            $stem=Join-Path $run "$name-$size"
            if(Test-Path -LiteralPath "$stem.png"){
                if (!(Test-ReviewPng "$stem.png" $size)) { throw "Invalid existing capture $stem.png" }
                continue
            }
            $env:OS_UI_SHOWCASE=$name
            $pending = "$stem.$([guid]::NewGuid().ToString('N')).pending.png"
            $env:OS_SCREENSHOT_PATH=$pending
            $env:OS_WINDOW_SIZE=$size
            $proc=Start-Process -FilePath $game -WorkingDirectory $GameDir -PassThru -WindowStyle Hidden -RedirectStandardError "$stem.err" -RedirectStandardOutput "$stem.out"
            try {
            $null = $proc.Handle
            if(!$proc.WaitForExit(180000)){
                if(!$proc.HasExited){$proc.Kill()}
                throw "Timed out $name at $size"
            }
            $proc.WaitForExit()
            if($proc.ExitCode -ne 0 -or (Select-String -Quiet -LiteralPath "$stem.err","$stem.out" -Pattern '\bERROR\b|panicked|Failed to load assets/data JSON') -or !(Test-ReviewPng $pending $size)){throw "Render failed. See $stem.err and $stem.out"}
            } finally { $proc.Dispose() }
            Move-Item -LiteralPath $pending -Destination "$stem.png"
            Write-Output "$name $size"
        }
    }
    } finally {
        foreach ($key in $savedEnv.Keys) {
            if ($null -eq $savedEnv[$key]) { Remove-Item -LiteralPath "Env:$key" -ErrorAction SilentlyContinue }
            else { [Environment]::SetEnvironmentVariable($key, $savedEnv[$key]) }
        }
    }
    if ((Get-FileHash -LiteralPath $game).Hash -ne $stamp -or (Get-ReviewAssetStamp) -ne $assetStamp) {
        throw 'Game or assets changed during capture. Repeat capture against the updated build.'
    }
    $manifest = Join-Path $run 'review.json'
    if(!(Test-Path -LiteralPath $manifest)){
        $entries=foreach($name in $required){
            [ordered]@{ screen=$name; proof=@(); reviews=@(
                [ordered]@{role='director';name='';execution=@();style=@();observation='';reference='';blocking=@()},
                [ordered]@{role='independent';name='';execution=@();style=@();observation='';reference='';blocking=@()})}
        }
        [ordered]@{build=$stamp;assets=$assetStamp;screens=$entries;gameplayReport='';blocking=@('External character animation review pending')} |ConvertTo-Json -Depth 10|Set-Content -LiteralPath $manifest -Encoding utf8
    }
    Write-Output $run
    return
}
if(!(Test-Path -LiteralPath "$run/review.json" -PathType Leaf)){throw "Release held. Capture and review this build first. Expected $run/review.json"}
$run = (Resolve-Path -LiteralPath $run).Path
$report=Get-Content -LiteralPath "$run/review.json" -Raw -Encoding UTF8 |ConvertFrom-Json
if($report.build -isnot [string] -or $report.assets -isnot [string] -or $report.build -ne $stamp -or $report.assets -ne $assetStamp){throw 'Review is stale'}
function Test-ReviewText($Value) {
    return ($Value -is [string] -and ![string]::IsNullOrWhiteSpace($Value))
}
function Test-GameplayReport($RelativePath) {
    if (!(Test-ReviewText $RelativePath) -or [IO.Path]::IsPathRooted($RelativePath)) { return $false }
    $path = [IO.Path]::GetFullPath((Join-Path $run $RelativePath))
    if (!$path.StartsWith($run + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase) -or
        !(Test-Path -LiteralPath $path -PathType Leaf) -or
        [IO.Path]::GetFileName($path) -eq 'review.json' -or
        [IO.Path]::GetExtension($path) -in '.png','.err','.out') { return $false }
    return (Test-ReviewText (Get-Content -LiteralPath $path -Raw -Encoding UTF8))
}
if(!(Test-GameplayReport $report.gameplayReport)){ $issues.Add('Missing or empty gameplay report') }
if($report.blocking -isnot [array]){ $issues.Add('Missing release blocker list') }
foreach($item in $report.blocking){$issues.Add($item)}
if($report.screens -isnot [array] -or $report.screens.Count -ne $required.Count){$issues.Add('Unexpected screen count')}
$seenCaptures = @{}
foreach($name in $required){
    $row=@($report.screens |Where-Object screen -eq $name)
    if($row.Count -ne 1){$issues.Add("$name missing or duplicated");continue}
    $row=$row[0]
    if ($row.proof -isnot [array] -or $row.proof.Count -ne 2) { $issues.Add("$name needs two proofs") }
    foreach($size in $sizes){
        $file = "$run/$name-$size.png"
        if(!(Test-ReviewPng $file $size)){$issues.Add("$name $size missing or invalid capture");continue}
        $hash = (Get-FileHash -LiteralPath $file).Hash
        if ($row.proof -notcontains $hash) { $issues.Add("$name $size has no reviewed capture") }
        if ($seenCaptures.ContainsKey($hash)) { $issues.Add("$name $size duplicates another capture") }
        $seenCaptures[$hash] = $true
    }
    if($row.reviews -isnot [array] -or $row.reviews.Count -ne 2 -or
       @($row.reviews | ForEach-Object { ([string]$_.name).Trim() -replace '\s+', ' ' } | Sort-Object -Unique).Count -ne 2){
        $issues.Add("$name needs different reviewers")
    }
    foreach($role in 'director','independent'){
        $r=@($row.reviews|Where-Object role -eq $role)
        if($r.Count -ne 1 -or !(Test-ReviewText $r[0].name) -or !(Test-ReviewText $r[0].observation) -or !(Test-ReviewText $r[0].reference)){$issues.Add("$name needs a documented $role assessment");continue}
        $r=$r[0]
        if($r.blocking -isnot [array]) { $issues.Add("$name missing $role blocker list") }
        foreach($defect in $r.blocking){$issues.Add("$name $defect")}
        foreach($axis in 'execution','style'){
            $marks=@($r.$axis)
            if($marks.Count -ne 5 -or @($marks|Where-Object {($_ -isnot [int] -and $_ -isnot [long]) -or $_ -notin 0,1,2}).Count -or ($marks|Measure-Object -Sum).Sum -lt 9){$issues.Add("$name $role $axis below acceptance")}
        }
    }
}
if($issues.Count){$issues|Write-Output;throw 'Release held for review'}
Write-Output "Accepted $stamp"

