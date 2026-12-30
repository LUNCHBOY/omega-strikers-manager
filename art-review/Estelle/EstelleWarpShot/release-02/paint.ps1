param([switch]$Preview)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../../../..").Path
$gate = python "$root/tools/art_stages.py" EstelleWarpShot study
if ($LASTEXITCODE -ne 0 -or ($gate | ConvertFrom-Json).folder -ne $PSScriptRoot) {
    throw 'Color study not authorized for this drawing'
}
$out = Join-Path $root 'target/portrait-art/estelle'
New-Item -ItemType Directory -Path $out -Force | Out-Null
$dir = if ($Preview) { $out } else { $PSScriptRoot }
if (!$Preview) {
    foreach ($name in 'study.svg','study.png','paint-review.json','study-identity-review.json','study-anatomy-review.json') {
        if (Test-Path -LiteralPath "$dir/$name") { throw "Archive the study, layers and reports before replacing $name" }
    }
}

# The model supplies the exact clipping paths and the occlusion order.
[xml]$model = Get-Content "$PSScriptRoot/model.svg" -Raw -Encoding UTF8
$svg = $model.DocumentElement
$defs = $svg.SelectSingleNode("./*[local-name()='defs']")
foreach ($id in 'iris','clasp') {
    $null = $defs.RemoveChild($defs.SelectSingleNode("./*[@id='$id']"))
}
$figure = $svg.SelectSingleNode("./*[@id='estelle']")
$figure.SetAttribute('fill','none')
$figure.SetAttribute('stroke','none')
$figure.SetAttribute('stroke-width','1')
$groups = @{}
foreach ($file in 'portrait','cloth','glove') {
    [xml]$part = Get-Content "$PSScriptRoot/paint/$file.svg" -Raw -Encoding UTF8
    foreach ($node in $part.DocumentElement.SelectNodes('./*')) {
        if ($node.LocalName -eq 'defs') {
            foreach ($element in $node.SelectNodes('./*')) {
                $null = $defs.AppendChild($model.ImportNode($element,$true))
            }
        } elseif ($node.LocalName -eq 'g' -and $node.id -and !$groups.ContainsKey($node.id)) {
            $groups[$node.id] = $model.ImportNode($node,$true)
        } else { throw "Unexpected layer in $file - $($node.id)" }
    }
}
foreach ($node in @($figure.SelectNodes('./*'))) {
    if (!$groups.ContainsKey($node.id)) { throw "Missing layer $($node.id)" }
    $null = $figure.ReplaceChild($groups[$node.id],$node)
    $groups.Remove($node.id)
}
# A loose lock turns across the front of the mantle.
if ($groups.ContainsKey('curl-end')) {
    $null = $figure.AppendChild($groups['curl-end'])
    $groups.Remove('curl-end')
}
if ($groups.Count) { throw "Unused artwork $($groups.Keys)" }
$ids = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($node in $svg.SelectNodes('//*[@id]')) {
    if (!$ids.Add($node.id)) { throw "Duplicate id $($node.id)" }
}
foreach ($ref in [regex]::Matches($svg.OuterXml,'(?:url\(#|href="#)([\w.-]+)')) {
    if (!$ids.Contains($ref.Groups[1].Value)) { throw "Unbound $($ref.Value)" }
}
$model.Save("$dir/study.svg")
$url = ([uri](Resolve-Path "$dir/study.svg").Path).AbsoluteUri
$started = [DateTime]::UtcNow
$chrome = "$env:ProgramFiles/Google/Chrome/Application/chrome.exe"
$dest = Join-Path $dir 'study.png'
$params = @('--headless','--no-first-run','--disable-extensions','--disable-background-networking','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=1','--window-size=1024,1536',('--user-data-dir="'+$out+'\paint-profile"'),('--screenshot="'+$dest+'"'),$url)
$p = Start-Process -FilePath $chrome -ArgumentList $params -WindowStyle Hidden -PassThru -RedirectStandardError "$out/paint.log"
if (!$p.WaitForExit(120000)) { throw 'Export timed out' }
if ($p.ExitCode -or !(Test-Path -LiteralPath $dest) -or (Get-Item $dest).LastWriteTimeUtc -lt $started) { throw (Get-Content "$out/paint.log" -Raw) }
Get-FileHash $dest | Format-List Hash,Path
