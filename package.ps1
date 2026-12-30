# Run from the workspace with PowerShell. Keep assets beside os_client.exe.
param([switch]$Preview)
$ErrorActionPreference = "Stop"
Push-Location -LiteralPath $PSScriptRoot
try {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
    if ($Preview) {
        python tools/build-playbook.py
        if ($LASTEXITCODE -ne 0) { throw "Card art inventory is inconsistent" }
    } else {
        python tools/build-playbook.py --check-release
        if ($LASTEXITCODE -ne 0) { throw "Card art review incomplete" }
    }
    cargo build --release --locked --config 'profile.release.package.os_client.opt-level=1' -p os_client --bin os_client
    if ($LASTEXITCODE -ne 0) { throw "Release build failed" }

    $name = "ClubManager"
    if ($Preview) {
        $name = "ClubManager-Preview"
        Write-Warning "Review preview only. This is not a signed-off release."
    } else {
        & "$PSScriptRoot/tools/review.ps1" -Check
    }
    $dist = New-Item -ItemType Directory -Force -Path "dist"
    $folder = Join-Path $dist.FullName $name
    if (Test-Path -LiteralPath $folder) {
        # Preserve existing packaged copies, which may include Move Lab edits.
        $folder = Join-Path $dist.FullName ($name + "-" + (Get-Date -Format "yyyyMMdd-HHmmss"))
    }
    New-Item -ItemType Directory -Path $folder | Out-Null
    Copy-Item -LiteralPath "target/release/os_client.exe","README.md" -Destination $folder
    Copy-Item -LiteralPath "assets" -Destination $folder -Recurse
    $docs = New-Item -ItemType Directory -Path (Join-Path $folder "docs")
    Copy-Item -LiteralPath "docs/DIRECTOR.md","docs/BUILDS.md","docs/PLAYBOOK.html","docs/ART-SOURCES.json","docs/ART-REVIEW.md","docs/ART-REVIEWS.json","docs/ACTING.md","docs/ART-NOTES.json" -Destination $docs.FullName
    Copy-Item -LiteralPath "docs/FIGURE-DECISIONS.json","docs/FIGURE-DRAWING.md","docs/INDEPENDENT-FIGURE-AUDIT.md","docs/INDEPENDENT-VISUAL-EXAMINATION.md","docs/SPLASH-EDGE-REVIEW.md","docs/WITHDRAWN-ART.json" -Destination $docs.FullName
    Copy-Item -LiteralPath "docs/references" -Destination $docs.FullName -Recurse
    # Retain review decisions without shipping rejected art or work in progress.
    $records = (Resolve-Path -LiteralPath "art-review").Path
    foreach ($record in Get-ChildItem -LiteralPath $records -Recurse -File) {
        if ($record.Extension -notin ".json", ".md") { continue }
        $relative = $record.FullName.Substring($records.Length + 1)
        $to = Join-Path (Join-Path $folder "art-review") $relative
        $null = New-Item -ItemType Directory -Force -Path (Split-Path -Parent $to)
        Copy-Item -LiteralPath $record.FullName -Destination $to
    }
    $studyTools = New-Item -ItemType Directory -Path (Join-Path $folder "tools")
    Copy-Item -LiteralPath "tools/pose-study.html","tools/figure_review.py","tools/art_stages.py" -Destination $studyTools.FullName
    if (!$Preview) {
        # Confirm the exact staged files match the reviewed game, including when
        # target/release has an alternate assets directory beside the executable.
        & "$PSScriptRoot/tools/review.ps1" -Check -GameDir $folder
    }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory($folder, "$folder.zip")
    $archive = [System.IO.Compression.ZipFile]::OpenRead("$folder.zip")
    try {
        $expected = @(Get-ChildItem -LiteralPath $folder -File -Recurse)
        if ($archive.Entries.Count -ne $expected.Count) { throw "Incomplete release package" }
        foreach ($file in $expected) {
            $entry = $archive.GetEntry($file.FullName.Substring($folder.Length + 1).Replace('\', '/'))
            if (!$entry -or $entry.Length -ne $file.Length) { throw "Invalid archive entry for $file" }
        }
    } finally {
        $archive.Dispose()
    }
    Write-Output "Verified $folder.zip"
} finally {
    Pop-Location
}
