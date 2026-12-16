$ErrorActionPreference = "Stop"

$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

. (Join-Path $PSScriptRoot "signing.ps1")
Initialize-UpdateSigning -ProjectRoot $root

$targetDir = Join-Path $root "src-tauri\target-package"
$releaseDir = Join-Path $root "release"
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"

$tauriConfig = Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $root "src-tauri\tauri.conf.json") | ConvertFrom-Json
$version = $tauriConfig.version
if ($version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') {
  throw "Packaged version must be a stable SemVer value: $version"
}

if (Test-Path $cargoBin) {
  $env:PATH = "$cargoBin;$env:PATH"
}

$env:CARGO_TARGET_DIR = $targetDir

Push-Location $root
try {
  npm.cmd run tauri -- build
  if ($LASTEXITCODE -ne 0) {
    throw "Tauri build failed with exit code $LASTEXITCODE"
  }

  New-Item -ItemType Directory -Force -Path $releaseDir | Out-Null

  $nsisDir = Join-Path $targetDir "release\bundle\nsis"
  $installer = Get-ChildItem -Path $nsisDir -Filter "*-setup.exe" |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1

  if (-not $installer) {
    throw "Packaged NSIS installer is missing under $nsisDir"
  }
  if ($installer.Name -notmatch [regex]::Escape($version)) {
    throw "Packaged NSIS installer version does not match $version`: $($installer.Name)"
  }

  $signature = Join-Path $installer.DirectoryName ($installer.Name + ".sig")
  if (-not (Test-Path -LiteralPath $signature)) {
    throw "Updater signature is missing: $signature"
  }

  $installerAssetName = "windows-translator-setup-$version-x64.exe"
  $installerAsset = Join-Path $releaseDir $installerAssetName
  $signatureAsset = "$installerAsset.sig"

  Copy-Item -LiteralPath $installer.FullName -Destination $installerAsset -Force
  Copy-Item -LiteralPath $signature -Destination $signatureAsset -Force

  Write-Host "Release artifacts:"
  Write-Host " - release\$installerAssetName"
  Write-Host " - release\$installerAssetName.sig"

  if (Test-Path $targetDir) {
    $resolvedTargetDir = Resolve-Path $targetDir
    $expectedTargetDir = Join-Path $root "src-tauri\target-package"

    if ($resolvedTargetDir.Path -ne $expectedTargetDir) {
      throw "Refusing to clean unexpected build cache path: $($resolvedTargetDir.Path)"
    }

    Remove-Item -LiteralPath $resolvedTargetDir.Path -Recurse -Force
    Write-Host "Cleaned build cache:"
    Write-Host " - src-tauri\target-package"
  }
}
finally {
  Pop-Location
}
