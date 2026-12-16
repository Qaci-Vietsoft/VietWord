# Renders the VietWord logo (crates/vw-app/assets/brand/VietWord.svg, from the VietSoft design
# system) to the 256 px PNG the window uses as its icon. Needs Microsoft Edge (headless).
$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..\..')
$svg = Join-Path $root 'crates\vw-app\assets\brand\VietWord.svg'
$png = Join-Path $root 'crates\vw-app\assets\brand\vietword-256.png'
$tmp = Join-Path $env:TEMP ('vw-icon-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    $page = Join-Path $tmp 'icon.html'
    $uri = ([Uri]$svg).AbsoluteUri
    Set-Content -Path $page -Encoding utf8 -Value "<html><body style='margin:0;background:transparent'><img src='$uri' width='256' height='256'></body></html>"
    $edge = @(
        "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe",
        "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe"
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1
    & $edge --headless --disable-gpu --hide-scrollbars --default-background-color=00000000 `
        --window-size=256,256 "--user-data-dir=$tmp\profile" "--screenshot=$png" ([Uri]$page).AbsoluteUri | Out-Null
    Start-Sleep -Milliseconds 500
    Write-Output "Đã tạo $png"
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
