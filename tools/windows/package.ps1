# Packs the release build for Windows into one .zip with a folder in it.
# Run from the repository's root: tools\windows\package.ps1 -Version <version> -Out <out dir>
param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Out
)
$ErrorActionPreference = 'Stop'

$name = "VietWord-v$Version-windows-x64"
$folder = Join-Path $Out $name
New-Item -ItemType Directory -Force $folder | Out-Null

foreach ($exe in 'vietword.exe', 'vietsoft-mcp.exe', 'vietword-cli.exe') {
    Copy-Item (Join-Path 'target/release' $exe) $folder
}
Copy-Item 'crates/vw-layout/assets/fonts/OFL.txt' $folder
$guide = [IO.File]::ReadAllText((Resolve-Path 'tools/windows/HUONG-DAN.txt'))
$guide = $guide.Replace('@VERSION@', $Version).Replace("`r`n", "`n").Replace("`n", "`r`n")
[IO.File]::WriteAllText((Join-Path (Resolve-Path $folder) 'HUONG-DAN.txt'), $guide)

Compress-Archive -Path $folder -DestinationPath (Join-Path $Out "$name.zip") -Force
Remove-Item -Recurse $folder
