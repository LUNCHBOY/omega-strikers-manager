param([string]$View="preview",[switch]$Submit)
$ErrorActionPreference='Stop'
$d = Split-Path -Parent $PSScriptRoot
$root=(Resolve-Path "$d/../../../..").Path
$gate=python "$root/tools/art_stages.py" EstelleWarpShot study
if ($LASTEXITCODE -ne 0 -or ($gate | ConvertFrom-Json).folder -ne $d){ throw 'Study gate unavailable' }
if ($View -notmatch '^[a-z,-]+$'){throw 'Expected layer list'}
$out=Join-Path $root 'target/portrait-art/estelle'
$dir=Join-Path $out "brush-$View"
New-Item -ItemType Directory -Force -Path $dir|Out-Null
if($Submit){
    foreach($item in 'study.png','study-anatomy-review.json','study-identity-review.json','paint-review.json'){
        if(Test-Path -LiteralPath "$d/$item"){throw "Archive $item with its reports first"}
    }
    $View='all'
}
$model=Get-Content -Raw -Encoding UTF8 "$d/model.svg"
$page = @"
<!doctype html><meta charset="utf-8"><body>
<script>onerror=(message,file,row,col,e)=>{let el=document.createElement('pre');el.id='failed';el.textContent=message+' at '+row+' '+e?.stack;document.body.appendChild(el)}</script>
<script type="text/plain" id="paths">$model</script>
"@
foreach($file in 'paper','face','cast','cloth'){
    $src="$PSScriptRoot/$file.js"
    if((Test-Path -LiteralPath $src) -and (Get-Item $src).Length){
        $page+="<script>$(Get-Content -Raw -Encoding UTF8 $src)</script>"
    }
}
$page+="<script>develop('$View')</script>"
[IO.File]::WriteAllText("$dir/index.html",$page)
$url=([uri](Resolve-Path "$dir/index.html").Path).AbsoluteUri
$chrome="$env:ProgramFiles/Google/Chrome/Application/chrome.exe"
$params=@('--headless','--no-first-run','--disable-extensions','--disable-background-networking','--disable-gpu','--dump-dom',('--user-data-dir="'+$dir+'\profile"'),$url)
$p=Start-Process -FilePath $chrome -ArgumentList $params -WindowStyle Hidden -PassThru -RedirectStandardError "$dir/develop.log" -RedirectStandardOutput "$dir/output.txt"
if (!$p.WaitForExit(120000)) { throw 'Canvas export timed out' }
$p.WaitForExit()
for($try=0;$try -lt 100;$try++){
    try {$dump=[IO.File]::ReadAllText("$dir/output.txt");break}
    catch [IO.IOException] {Start-Sleep -Milliseconds 100}
}
if ($dump -match '(?s)<pre id="failed">(.+?)</pre>'){throw $matches[1]}
if ($dump -notmatch '<pre id="exported">([a-zA-Z0-9+/=]+)</pre>') {throw "No output. See $dir/develop.log"}
$dest=if($Submit){"$d/study.png"}else{"$dir/proof.png"}
[IO.File]::WriteAllBytes($dest,[Convert]::FromBase64String($matches[1]))
Get-FileHash -LiteralPath $dest|Format-List Hash,Path
