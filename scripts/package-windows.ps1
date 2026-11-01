# Package a portable Windows build (requires Rust + cargo on PATH)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $Root

cargo build --release -p battlemap-studio

$Out = Join-Path $Root "dist\battlemap-studio"
if (Test-Path $Out) { Remove-Item -Recurse -Force $Out }
New-Item -ItemType Directory -Force -Path (Join-Path $Out "assets") | Out-Null
Copy-Item -Recurse (Join-Path $Root "assets\placeholders") (Join-Path $Out "assets\placeholders")
Copy-Item -Recurse (Join-Path $Root "assets\test-pack") (Join-Path $Out "assets\test-pack")
Copy-Item -Recurse (Join-Path $Root "assets\third-party") (Join-Path $Out "assets\third-party")
Copy-Item (Join-Path $Root "target\release\battlemap-studio.exe") $Out

$Zip = Join-Path $Root "dist\battlemap-studio-portable.zip"
if (Test-Path $Zip) { Remove-Item $Zip }
Compress-Archive -Path $Out -DestinationPath $Zip

Write-Host "Portable build: $Out"
Write-Host "Zip: $Zip"
Write-Host "Run: dist\battlemap-studio\battlemap-studio.exe"
