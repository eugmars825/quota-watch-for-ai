param(
    [string]$Version,
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
$AppRoot = Split-Path -Parent $PSScriptRoot

if (-not $Version) {
    $cargoToml = Get-Content (Join-Path $AppRoot 'Cargo.toml') -Raw
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        throw 'Could not determine version from Cargo.toml'
    }
}

$exePath = Join-Path $AppRoot 'Quota Watch for AI.exe'
if (-not $SkipBuild) {
    $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    if (Test-Path $cargoBin) {
        $env:PATH = "$cargoBin;$env:PATH"
    }
    Push-Location $AppRoot
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --release failed with exit code $LASTEXITCODE"
        }
        Copy-Item (Join-Path $AppRoot 'target\release\quota_watch.exe') $exePath -Force
    } finally {
        Pop-Location
    }
}

if (-not (Test-Path $exePath)) {
    throw "Missing standalone executable at $exePath"
}

$readmePath = Join-Path $AppRoot 'README.md'
if (-not (Test-Path $readmePath)) {
    throw "Missing README.md at $readmePath"
}

$distDir = Join-Path $AppRoot 'dist'
if (Test-Path $distDir) {
    Remove-Item $distDir -Recurse -Force
}
New-Item -ItemType Directory -Path $distDir -Force | Out-Null

# 1. Build Portable ZIP
Add-Type -AssemblyName System.IO.Compression.FileSystem
$stageRoot = Join-Path $distDir '_stage'
$bundleName = "Quota-Watch-for-AI-v$Version-win-x64"
$bundleDir = Join-Path $stageRoot $bundleName
New-Item -ItemType Directory -Path $bundleDir -Force | Out-Null
Copy-Item $exePath (Join-Path $bundleDir 'Quota Watch for AI.exe') -Force
Copy-Item $readmePath (Join-Path $bundleDir 'README.md') -Force

$zipName = "$bundleName-portable.zip"
$zipPath = Join-Path $distDir $zipName
[System.IO.Compression.ZipFile]::CreateFromDirectory(
    $stageRoot,
    $zipPath,
    [System.IO.Compression.CompressionLevel]::Optimal,
    $false
)
Remove-Item $stageRoot -Recurse -Force

# 2. Build Windows Installer via Inno Setup 6
$isccCandidates = @()
$cmd = Get-Command iscc -ErrorAction SilentlyContinue
if ($cmd) { $isccCandidates += $cmd.Source }
$isccCandidates += @(
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
    'C:\Program Files (x86)\Inno Setup 6\ISCC.exe',
    'C:\Program Files\Inno Setup 6\ISCC.exe'
)
$iscc = $isccCandidates | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $iscc) {
    throw 'Inno Setup 6 compiler (ISCC.exe) not found. Install JRSoftware.InnoSetup first.'
}

$issPath = Join-Path $AppRoot 'installer\quota-watch-for-ai.iss'
& $iscc "/DAppVersion=$Version" "/DSourceExe=$exePath" "/DOutputDir=$distDir" $issPath
if ($LASTEXITCODE -ne 0) {
    throw "ISCC.exe failed with exit code $LASTEXITCODE"
}

$setupName = "$bundleName-Setup.exe"
$setupPath = Join-Path $distDir $setupName
if (-not (Test-Path $setupPath)) {
    throw "Expected installer was not created at $setupPath"
}

# 3. Write SHA256SUMS.txt (UTF-8 without BOM)
$entries = @(
    @{ Path = $setupPath; Label = $setupName },
    @{ Path = $zipPath; Label = $zipName },
    @{ Path = $exePath; Label = 'Quota.Watch.for.AI.exe' }
)

$sumLines = New-Object System.Collections.Generic.List[string]
$summary = New-Object System.Collections.Generic.List[psobject]
foreach ($entry in $entries) {
    $hash = (Get-FileHash $entry.Path -Algorithm SHA256).Hash.ToLowerInvariant()
    $size = (Get-Item $entry.Path).Length
    $sumLines.Add("$hash  $($entry.Label)")
    $summary.Add([pscustomobject]@{
        Artifact = $entry.Label
        SizeBytes = $size
        SHA256 = $hash
    })
}

$sumsPath = Join-Path $distDir 'SHA256SUMS.txt'
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllLines($sumsPath, $sumLines, $utf8NoBom)

Write-Output '=== PACKAGED RELEASE ARTIFACTS ==='
$summary | Format-Table -AutoSize
