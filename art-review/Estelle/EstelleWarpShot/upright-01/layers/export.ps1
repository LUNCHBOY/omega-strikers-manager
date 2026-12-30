[CmdletBinding()]
param(
  [ValidateSet('study','render')][string]$Stage='study',
  [ValidateSet(1,2,3)][int]$Scale=2,
  [switch]$Preview
)
$ErrorActionPreference='Stop'
$root=(Resolve-Path "$PSScriptRoot/../../../../..").Path
$job=(Resolve-Path "$PSScriptRoot/..").Path
$check=python "$root/tools/art_stages.py" EstelleWarpShot $Stage
if ($LASTEXITCODE -ne 0){throw $check}
if (($check | ConvertFrom-Json).folder -ne $job){throw 'Different active assignment'}
$out=Join-Path $root 'target/portrait-art/estelle'
New-Item -ItemType Directory -Path $out -Force | Out-Null
$name="upright-$Stage-layers"
if ($Preview){$name+='-preview'}
$defs=''
$parts=@{}
$files='legs','arms','portrait','garment'
if ($Stage -eq 'render'){$files+='court'}
foreach($file in $files){
  $path=Join-Path $PSScriptRoot "$file.svg"
  if ($Preview -and !(Test-Path -LiteralPath $path)){continue}
  [xml]$src=Get-Content -LiteralPath $path -Raw -Encoding UTF8
  foreach($el in $src.DocumentElement.ChildNodes){
    if ($el.LocalName -eq 'defs' -or $el.LocalName -eq 'style'){$defs+=$el.OuterXml}
    if ($el.LocalName -eq 'g'){$parts[$el.GetAttribute('id')]=$el.OuterXml}
  }
}
$body=''
foreach($part in 'p-back','g-cape','l-legs','a-arms','g-body','g-roses','p-front'){
  if (!$Preview -and !$parts[$part]){throw "Missing $part"}
  $body+=$parts[$part]
}
$paper='<rect width="1024" height="1536" fill="white"/>'
if($Stage -eq 'render'){
  $paper=$parts['court-back']
  $body='<g transform="translate(38 -45)">'+$body+'</g>'+$parts['court-front']
}
$w=1024*$Scale
$h=1536*$Scale
$svg='<svg xmlns="http://www.w3.org/2000/svg" width="'+$w+'" height="'+$h+'" viewBox="0 0 1024 1536">'+$defs+$paper+$body+'</svg>'
[xml]$test=$svg
[IO.File]::WriteAllText("$out/$name.svg",$svg)
$dest=Join-Path $out "$name-$([guid]::NewGuid().ToString('N').Substring(0,8)).png"
$url=([uri](Resolve-Path "$out/$name.svg").Path).AbsoluteUri
$chrome="$env:ProgramFiles/Google/Chrome/Application/chrome.exe"
$argsList=@('--headless','--no-first-run','--disable-extensions','--disable-background-networking','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=1',"--window-size=$w,$h",('--user-data-dir="'+$out+'\export-profile"'),('--screenshot="'+$dest+'"'),$url)
$p=Start-Process -FilePath $chrome -ArgumentList $argsList -WindowStyle Hidden -PassThru -RedirectStandardError "$out/$name.log"
if(!$p.WaitForExit(60000)){throw 'Export timed out'}
if(!(Test-Path -LiteralPath $dest)){throw (Get-Content "$out/$name.log" -Raw)}
Get-FileHash $dest | Format-List
Write-Output $dest
