$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../../../..").Path
$gate=python "$root/tools/art_stages.py" EstelleWarpShot dress
if ($LASTEXITCODE -ne 0){throw $gate}
if (($gate | ConvertFrom-Json).folder -ne $PSScriptRoot){throw 'Different assignment'}
if((Test-Path "$PSScriptRoot/model.png") -or (Test-Path "$PSScriptRoot/design-review.json") -or (Test-Path "$PSScriptRoot/alignment-review.json")){throw 'Archive the existing model and review records together first'}
$out=Join-Path $root 'target/portrait-art/estelle'
$chrome="$env:ProgramFiles/Google/Chrome/Application/chrome.exe"
$dest=Join-Path $PSScriptRoot 'model.png'
[xml]$xml=Get-Content "$PSScriptRoot/model.svg" -Raw
if ($xml.DocumentElement.GetAttribute('viewBox') -ne '0 0 1024 1536'){throw 'Different coordinate space'}
$url=([uri](Resolve-Path "$PSScriptRoot/model.svg").Path).AbsoluteUri
$params=@('--headless','--no-first-run','--disable-extensions','--disable-background-networking','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=1','--window-size=1024,1536',('--user-data-dir="'+$out+'\export-profile"'),('--screenshot="'+$dest+'"'),$url)
$p=Start-Process -FilePath $chrome -ArgumentList $params -WindowStyle Hidden -PassThru -RedirectStandardError "$out/ink.log"
if(!$p.WaitForExit(120000)){throw 'Export timed out'}
if(!(Test-Path -LiteralPath $dest)){throw (Get-Content "$out/ink.log" -Raw)}
Get-FileHash $dest | Format-List Hash
