# Builds the release exe and puts together the folder people get:
#   dist\ttukttak-clip-<version>-windows-x64\, a .zip of it, and the
#   installer when Inno Setup is there.
# Run from anywhere:  powershell -ExecutionPolicy Bypass -File scripts\package.ps1
#   -SkipBuild      use the exe already in the workspace's target\release
#   -SkipInstaller  stop after the folder and zip
param([switch]$SkipBuild, [switch]$SkipInstaller)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
# The workspace (two folders up) builds every app into one target folder.
$target = Join-Path (Split-Path -Parent (Split-Path -Parent $root)) 'target'

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$name = "ttukttak-clip-$version-windows-x64"
$out = Join-Path $root "dist\$name"

if (-not (Test-Path 'third_party\ffmpeg\ffmpeg.exe')) {
    & (Join-Path $PSScriptRoot 'fetch_ffmpeg.ps1')
}
if (-not $SkipBuild) {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
}

if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force (Join-Path $out 'ffmpeg') | Out-Null
Copy-Item (Join-Path $target "release\ttukttak-clip.exe") $out
Copy-Item LICENSE, README.md, THIRD_PARTY_NOTICES.md $out
foreach ($f in 'ffmpeg.exe', 'ffprobe.exe', 'LICENSE.txt', 'README.md') {
    Copy-Item (Join-Path 'third_party\ffmpeg' $f) (Join-Path $out 'ffmpeg')
}
# The fonts every 뚝딱 program ships (crates/fonts).
& (Join-Path $root '..\..\crates\fonts\scripts\ship_fonts.ps1') -Dest (Join-Path $out 'fonts')

$zip = Join-Path $root "dist\$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
& (Join-Path $env:SystemRoot "System32\tar.exe") -a -c -f $zip -C (Join-Path $root 'dist') $name
if ($LASTEXITCODE -ne 0) { throw 'zip failed' }
Write-Host "folder: $out"
Write-Host "zip:    $zip"

# The installer, when Inno Setup is there (per-user or for all users).
$iscc = @(
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 7\ISCC.exe'),
    (Join-Path ${env:ProgramFiles} 'Inno Setup 7\ISCC.exe'),
    (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 7\ISCC.exe'),
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
    (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe')
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if ($SkipInstaller) {
    # nothing more
} elseif ($iscc) {
    & $iscc /Q "/DAppVersion=$version" "/DSrcDir=$out" (Join-Path $root 'installer\ttukttak-clip.iss')
    if ($LASTEXITCODE -ne 0) { throw 'installer build failed' }
    Write-Host "setup:  $(Join-Path $root "dist\ttukttak-clip-$version-setup.exe")"
} else {
    Write-Host 'Inno Setup이 없어 설치 파일은 건너뜁니다 (https://jrsoftware.org/isdl.php).'
}
