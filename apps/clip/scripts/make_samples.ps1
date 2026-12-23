# Makes the clips the tests read (samples\testsrc.mp4, mandelbrot.mp4,
# tone.wav) with FFmpeg's own test pictures and tones: they are not kept in
# the repository. Needs third_party\ffmpeg (scripts\fetch_ffmpeg.ps1).
# Run from anywhere:  powershell -ExecutionPolicy Bypass -File scripts\make_samples.ps1
#   -Dest <folder>  somewhere else than samples\ (to compare with the old ones)
param([string]$Dest)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $Dest) { $Dest = Join-Path $root 'samples' }
$ffmpeg = Join-Path $root 'third_party\ffmpeg\ffmpeg.exe'
if (-not (Test-Path $ffmpeg)) { & (Join-Path $PSScriptRoot 'fetch_ffmpeg.ps1') }
New-Item -ItemType Directory -Force $Dest | Out-Null

function Invoke-FFmpeg([string[]]$a) {
    & $ffmpeg -v error -y @a
    if ($LASTEXITCODE -ne 0) { throw "ffmpeg failed: $a" }
}

# 1280x720 30fps H.264 + 48kHz mono AAC, 6 s.
Invoke-FFmpeg @('-f', 'lavfi', '-i', 'testsrc=size=1280x720:rate=30:duration=6', '-f', 'lavfi', '-i', 'sine=frequency=440:sample_rate=48000:duration=6',
    '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-ac', '1', '-shortest', (Join-Path $Dest 'testsrc.mp4'))
# 1920x1080 30fps H.264 + 48kHz mono AAC, 5 s.
Invoke-FFmpeg @('-f', 'lavfi', '-i', 'mandelbrot=size=1920x1080:rate=30', '-f', 'lavfi', '-i', 'sine=frequency=660:sample_rate=48000:duration=5',
    '-t', '5', '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-ac', '1', (Join-Path $Dest 'mandelbrot.mp4'))
# 44.1kHz mono 16-bit WAV, 8 s.
Invoke-FFmpeg @('-f', 'lavfi', '-i', 'sine=frequency=440:sample_rate=44100:duration=8', '-c:a', 'pcm_s16le', '-ac', '1', (Join-Path $Dest 'tone.wav'))
Write-Host "samples: $Dest"
