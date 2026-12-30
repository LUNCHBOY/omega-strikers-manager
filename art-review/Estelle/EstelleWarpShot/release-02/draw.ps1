$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../../../..").Path
$check=python "$root/tools/art_stages.py" EstelleWarpShot draw
if ($LASTEXITCODE -ne 0){throw $check}
if (($check | ConvertFrom-Json).folder -ne $PSScriptRoot){throw 'Different assignment'}
if ((Test-Path "$PSScriptRoot/drawing-review.json") -or (Test-Path "$PSScriptRoot/silhouette-review.json")){throw 'Archive the previous study and decisions together first'}
$output=Join-Path $root 'target/portrait-art/estelle'
$chrome="$env:ProgramFiles/Google/Chrome/Application/chrome.exe"
foreach($name in 'construction','window'){
   $width=1792
   $height=3020
   $dest=Join-Path $PSScriptRoot "$name.png"
   if($name -eq 'window'){
       $width=1024
       $height=1536
       [xml]$xml=Get-Content "$PSScriptRoot/construction.svg" -Raw
       $xml.DocumentElement.SetAttribute('viewBox','0 0 1024 1536')
       $xml.DocumentElement.SetAttribute('width','1024')
       $xml.DocumentElement.SetAttribute('height','1536')
       $xml.Save("$PSScriptRoot/window.svg")
   }
   $url=([uri](Resolve-Path "$PSScriptRoot/$name.svg").Path).AbsoluteUri
   $params=@('--headless','--no-first-run','--disable-extensions','--disable-background-networking','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=1',"--window-size=$width,$height",('--user-data-dir="'+$output+'\export-profile"'),('--screenshot="'+$dest+'"'),$url)
   $p=Start-Process -FilePath $chrome -ArgumentList $params -WindowStyle Hidden -PassThru -RedirectStandardError "$output/$name.log"
   if(!$p.WaitForExit(120000)){throw 'Export timed out'}
   if(!(Test-Path -LiteralPath $dest)){throw (Get-Content "$output/$name.log" -Raw)}
   Get-FileHash $dest | Format-List Hash
}
