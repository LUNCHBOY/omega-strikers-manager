# Synthetic gate tests. No renderer, build, distribution, or real evidence is used.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$reviewScript = Join-Path $PSScriptRoot 'review.ps1'
$token = 'club-review-test-' + [guid]::NewGuid().ToString('N')
$root = Join-Path ([IO.Path]::GetTempPath()) $token
$fixture = (New-Item -ItemType Directory -Path $root).FullName
$gameDir = Join-Path $fixture 'game'
$evidenceDir = Join-Path $fixture 'evidence'
$script:checks = 0

function Assert-ReviewResult([string]$Label, [string]$Expected, [scriptblock]$Change) {
    $doc = $baseline | ConvertFrom-Json
    if ($Change) { & $Change $doc }
    $doc | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $manifest -Encoding UTF8
    $messages = [Collections.Generic.List[string]]::new()
    $failure = $null
    try {
        & $reviewScript -Check -GameDir $gameDir -Evidence $evidenceDir |
            ForEach-Object { $messages.Add([string]$_) }
    } catch {
        $failure = $_.Exception.Message
        $messages.Add($failure)
    }
    $output = $messages -join "`n"
    if ($Expected -eq 'Accepted') {
        if ($failure -or $output -ne "Accepted $buildHash") { throw "$Label failed. $output" }
    } elseif (!$failure -or !$output.Contains($Expected)) {
        throw "$Label expected rejection containing '$Expected'. Got '$output'"
    }
    $script:checks++
    Write-Output "PASS $Label"
}

try {
    $assetsDir = (New-Item -ItemType Directory -Path "$gameDir/assets" -Force).FullName
    $binary = Join-Path $gameDir 'os_client.exe'
    $asset = Join-Path $assetsDir 'dummy.txt'
    Set-Content -LiteralPath $binary -Value 'Synthetic file, never executed'
    Set-Content -LiteralPath $asset -Value 'Synthetic asset'
    $buildHash = (Get-FileHash -LiteralPath $binary).Hash
    $assetRecord = [IO.Path]::DirectorySeparatorChar.ToString() + 'dummy.txt ' + (Get-FileHash -LiteralPath $asset).Hash
    $stream = [IO.MemoryStream]::new([Text.Encoding]::UTF8.GetBytes($assetRecord))
    try { $assetHash = (Get-FileHash -InputStream $stream).Hash } finally { $stream.Dispose() }
    $runPath = Join-Path $evidenceDir ($buildHash.Substring(0,12) + '-' + $assetHash.Substring(0,12))
    New-Item -ItemType Directory -Path $runPath -Force | Out-Null
    $manifest = Join-Path $runPath 'review.json'
    $gameplay = Join-Path $runPath 'gameplay.md'
    Set-Content -LiteralPath $gameplay -Value 'Synthetic session report for gate testing.'
    $screens = 'title_menu','title_continue','career','career_returning','squad_draft','squad_draft_full',
        'season_hub','season_hub_duo','season_hub_result','season_hub_pending','season_hub_done',
        'season_decks','season_decks_full','season_shop','season_shop_unavailable',
        'season_bracket','season_playoffs','season_vs','season_rewards','season_loss','season_summary',
        'breakwater','summit','afterdark'
    $index = 0
    $entries = foreach ($screenName in $screens) {
        $proof = foreach ($size in '1280x720','1600x900') {
            $index++
            $file = Join-Path $runPath "$screenName-$size.png"
            $width, $height = $size.Split('x')
            $bitmap = [Drawing.Bitmap]::new([int]$width, [int]$height)
            try {
                $bitmap.SetPixel(0, 0, [Drawing.Color]::FromArgb(255, $index, 100, 160))
                $bitmap.Save($file, [Drawing.Imaging.ImageFormat]::Png)
            } finally { $bitmap.Dispose() }
            (Get-FileHash -LiteralPath $file).Hash
        }
        $assessments = foreach ($role in 'director','independent') {
            @{
                role=$role; name="Fixture $role"; execution=@(2,2,2,2,1); style=@(2,2,2,2,2)
                observation="Synthetic $screenName assessment"; reference='Fixture'; blocking=@()
            }
        }
        @{ screen=$screenName; proof=$proof; reviews=$assessments }
    }
    $baseline = @{
        build=$buildHash; assets=$assetHash; screens=$entries; gameplayReport='gameplay.md'; blocking=@()
    } | ConvertTo-Json -Depth 10

    Assert-ReviewResult 'complete assessment at threshold' 'Accepted'
    Assert-ReviewResult 'missing loss review' 'season_loss missing or duplicated' {
        param($d) $d.screens = @($d.screens | Where-Object screen -ne 'season_loss')
    }
    Assert-ReviewResult 'independent score of eight' 'independent execution below acceptance' {
        param($d) $d.screens[0].reviews[1].execution = @(2,2,2,1,1)
    }
    Assert-ReviewResult 'director style score of eight' 'director style below acceptance' {
        param($d) $d.screens[1].reviews[0].style = @(2,2,2,2,0)
    }
    Assert-ReviewResult 'invalid mark despite high total' 'director style below acceptance' {
        param($d) $d.screens[2].reviews[0].style = @(3,2,2,2,2)
    }
    Assert-ReviewResult 'release blocker' 'Animation handoff pending' {
        param($d) $d.blocking = @('Animation handoff pending')
    }
    Assert-ReviewResult 'individual blocker' 'Cropped price' {
        param($d) $d.screens[8].reviews[1].blocking = @('Cropped price')
    }
    Assert-ReviewResult 'same reviewer' 'needs different reviewers' {
        param($d) $d.screens[1].reviews[1].name = '  FIXTURE   DIRECTOR '
    }
    Assert-ReviewResult 'empty assessment' 'needs a documented independent' {
        param($d) $d.screens[1].reviews[1].observation = '  '
    }
    Assert-ReviewResult 'stale proof' 'has no reviewed capture' {
        param($d) $d.screens[2].proof[0] = $d.screens[1].proof[0]
    }
    Assert-ReviewResult 'empty proof' 'needs two proofs' { param($d) $d.screens[0].proof = @() }
    Assert-ReviewResult 'stale build' 'Review is stale' { param($d) $d.build = 'old' }
    Assert-ReviewResult 'stale assets' 'Review is stale' { param($d) $d.assets = 'old' }
    Assert-ReviewResult 'missing gameplay report' 'Missing or empty gameplay report' {
        param($d) $d.gameplayReport = 'missing.md'
    }
    Assert-ReviewResult 'manifest as gameplay report' 'Missing or empty gameplay report' {
        param($d) $d.gameplayReport = 'review.json'
    }
    Set-Content -LiteralPath $gameplay -Value '   '
    Assert-ReviewResult 'empty gameplay report' 'Missing or empty gameplay report'
    Set-Content -LiteralPath $gameplay -Value 'Synthetic session report restored.'
    Assert-ReviewResult 'clean pass after rejections' 'Accepted'
    $badPng = Join-Path $runPath 'title_menu-1280x720.png'
    Copy-Item -LiteralPath "$runPath/title_continue-1280x720.png" -Destination $badPng -Force
    Assert-ReviewResult 'reused screenshot' 'duplicates another capture' {
        param($d) $d.screens[0].proof[0] = $d.screens[1].proof[0]
    }
    Set-Content -LiteralPath $badPng -Value 'Invalid PNG'
    Assert-ReviewResult 'corrupt screenshot with matching hash' 'missing or invalid capture' {
        param($d) $d.screens[0].proof[0] = (Get-FileHash -LiteralPath $badPng).Hash
    }
    Remove-Item -LiteralPath $badPng
    Assert-ReviewResult 'missing screenshot' 'missing or invalid capture'
    Write-Output "$script:checks synthetic review tests passed"
} finally {
    $resolved = (Resolve-Path -LiteralPath $fixture).Path
    $expected = [IO.Path]::GetFullPath((Join-Path ([IO.Path]::GetTempPath()) $token))
    if ($resolved -ne $expected) { throw "Unexpected temporary directory $resolved" }
    Remove-Item -LiteralPath $resolved -Recurse -Force
}
