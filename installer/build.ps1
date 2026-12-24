# Builds the release exe and packs it into dist\Scorch-<version>.msi.
# Needs WiX 5 (v7 requires accepting a separate EULA) and Util extension:
#   dotnet tool install --global wix --version 5.0.2
#   wix extension add -g WixToolset.Util.wixext/5.0.2
# Native tools write progress to stderr, so check exit codes instead of using Stop.
$root = Split-Path $PSScriptRoot -Parent
Set-Location $root

cargo build --release
if ($LASTEXITCODE) { throw 'cargo build failed' }

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"(.+)"').Matches[0].Groups[1].Value
New-Item -ItemType Directory -Force dist | Out-Null
$msi = "dist\Scorch-$version.msi"
wix build installer\scorch.wxs -ext WixToolset.Util.wixext -arch x64 -d "Version=$version" -d "Root=$root" -o $msi
if ($LASTEXITCODE) { throw 'wix build failed' }
Remove-Item "dist\Scorch-$version.wixpdb" -ErrorAction SilentlyContinue
Write-Host "Built $msi"
