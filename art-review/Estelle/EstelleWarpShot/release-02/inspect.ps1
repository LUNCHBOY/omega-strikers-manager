$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../../../..").Path
$job = Get-Content "$root/art-review/current-card.json" -Raw | ConvertFrom-Json
if ($job.subject -ne 'EstelleWarpShot' -or (Resolve-Path "$root/art-review/$($job.folder)").Path -ne $PSScriptRoot) { throw 'Wrong assignment' }
$out = Join-Path $root 'target/portrait-art/estelle'
$sha = (Get-FileHash -LiteralPath "$PSScriptRoot/study.png").Hash.ToLowerInvariant()
$board = "$out/$sha.png"
$started = [DateTime]::UtcNow
$chrome = "$env:ProgramFiles/Google/Chrome/Application/chrome.exe"
$url = ([uri](Resolve-Path "$PSScriptRoot/comparison.html").Path).AbsoluteUri
$params = @('--headless','--no-first-run','--disable-extensions','--disable-background-networking','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=1','--window-size=1200,1620',('--user-data-dir="'+$out+'\review-profile"'),('--screenshot="'+$board+'"'),$url)
$p = Start-Process -FilePath $chrome -ArgumentList $params -WindowStyle Hidden -PassThru -RedirectStandardError "$out/review.log"
if (!$p.WaitForExit(120000)) { throw 'Comparison timed out' }
if ($p.ExitCode -or !(Test-Path -LiteralPath $board) -or (Get-Item $board).LastWriteTimeUtc -lt $started) { throw (Get-Content "$out/review.log" -Raw) }
foreach ($key in 'style','study-anatomy','study-identity') {
    $folder = Join-Path $root "target/inspection/$($job.$key)"
    New-Item -ItemType Directory -Path $folder | Out-Null
    foreach ($file in 'brief.md','study.png','model.png','window.png','pose.md','construction.png') {
        Copy-Item -LiteralPath "$PSScriptRoot/$file" -Destination $folder
    }
    if ((Get-FileHash "$folder/study.png").Hash -ne $sha) { throw 'Study changed while distributing' }
    Copy-Item -LiteralPath $board -Destination "$folder/comparison.png"
    $folder
}
$sha
