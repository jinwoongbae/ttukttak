# Puts the fonts every 뚝딱 program ships into a program's package folder:
# the free ones (fetched and checked by hash) and 뚝딱체, with their licenses.
#   & ship_fonts.ps1 -Dest <package folder>\fonts
param([Parameter(Mandatory)][string]$Dest)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
& (Join-Path $PSScriptRoot 'fetch_fonts.ps1')
New-Item -ItemType Directory -Force $Dest | Out-Null
Copy-Item (Join-Path $root 'third_party\fonts\*') $Dest -Recurse -Force
Copy-Item (Join-Path $root 'assets\fonts\*') $Dest -Recurse -Force
