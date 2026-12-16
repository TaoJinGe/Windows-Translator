$ErrorActionPreference = "Stop"

$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

. (Join-Path $PSScriptRoot "signing.ps1")
Initialize-UpdateSigning -ProjectRoot $root

$repo = "TaoJinGe/Windows-Translator"
$releaseDir = Join-Path $root "release"

function Invoke-GhWithRetry {
    param(
        [Parameter(Mandatory = $true)][string[]]$Arguments,
        [int]$Attempts = 3
    )

    for ($attempt = 1; $attempt -le $Attempts; $attempt++) {
        $previousErrorAction = $ErrorActionPreference
        $ErrorActionPreference = "Continue"
        $output = & gh @Arguments 2>&1
        $exitCode = $LASTEXITCODE
        $ErrorActionPreference = $previousErrorAction

        if ($exitCode -eq 0) {
            return [pscustomobject]@{ ExitCode = 0; Output = $output }
        }

        if ($attempt -lt $Attempts) {
            Start-Sleep -Seconds (2 * $attempt)
        }
    }

    return [pscustomobject]@{ ExitCode = $exitCode; Output = $output }
}

Push-Location $root
try {
    $package = Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $root "package.json") | ConvertFrom-Json
    $version = $package.version
    if ($version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') {
        throw "Release version must be a stable SemVer value: $version"
    }

    $tag = "v$version"
    Write-Host "[release] Preparing $tag"

    $tauriConfig = Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $root "src-tauri\tauri.conf.json") | ConvertFrom-Json
    if ($tauriConfig.version -ne $version) {
        throw "tauri.conf.json version does not match package.json ($version)"
    }

    $cargoText = Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $root "src-tauri\Cargo.toml")
    $cargoVersion = [regex]::Match($cargoText, '(?m)^version\s*=\s*"([^"]+)"\s*$')
    if (-not $cargoVersion.Success -or $cargoVersion.Groups[1].Value -ne $version) {
        throw "Cargo.toml version does not match package.json ($version)"
    }

    $notesPath = Join-Path $root "docs\releases\$tag.md"
    if (-not (Test-Path -LiteralPath $notesPath)) {
        throw "Release notes are missing: docs\releases\$tag.md"
    }

    if (-not (Get-Command gh -ErrorAction SilentlyContinue)) {
        throw "GitHub CLI (gh) is required"
    }

    if (git status --porcelain) {
        throw "Working tree is not clean; commit all release changes before publishing"
    }
    if ((git rev-parse --abbrev-ref HEAD) -ne "main") {
        throw "Releases must be created from main"
    }

    git fetch origin main
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to fetch origin/main"
    }

    $head = git rev-parse HEAD
    $remoteMain = git rev-parse origin/main
    if ($head -ne $remoteMain) {
        throw "Local main is not synced with origin/main; push the release commit first"
    }

    $auth = Invoke-GhWithRetry -Arguments @("api", "user", "--jq", ".login")
    if ($auth.ExitCode -ne 0) {
        $detail = ($auth.Output | Out-String).Trim()
        throw "GitHub CLI is not authenticated; set GH_TOKEN or run gh auth login. $detail"
    }

    $releaseList = Invoke-GhWithRetry -Arguments @(
        "release", "list", "--repo", $repo, "--json", "tagName", "--limit", "100"
    )
    if ($releaseList.ExitCode -ne 0) {
        $detail = ($releaseList.Output | Out-String).Trim()
        throw "Unable to check existing GitHub Releases. $detail"
    }

    $releases = (($releaseList.Output | Out-String) | ConvertFrom-Json)
    if (@($releases | ForEach-Object { $_.tagName }) -contains $tag) {
        throw "GitHub Release $tag already exists"
    }

    $localTag = git tag --list $tag
    $remoteTagRef = git ls-remote --tags origin "refs/tags/$tag"
    $hasLocalTag = [bool]$localTag
    $hasRemoteTag = [bool]$remoteTagRef

    if ($hasLocalTag) {
        $tagCommit = git rev-list -n 1 $tag
        if ($tagCommit -ne $head) {
            throw "Existing tag $tag does not point to HEAD"
        }
    }
    elseif ($hasRemoteTag) {
        throw "Remote tag $tag exists without a matching local tag"
    }

    Write-Host "[release] Running local CI for $head"
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "ci.ps1")
    if ($LASTEXITCODE -ne 0) {
        throw "Local CI failed with exit code $LASTEXITCODE"
    }

    if (git status --porcelain) {
        throw "Working tree changed during local CI; inspect before publishing"
    }

    git fetch origin main
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to re-check origin/main before publishing"
    }
    if ((git rev-parse HEAD) -ne (git rev-parse origin/main)) {
        throw "origin/main changed during local CI; stop and reconcile before publishing"
    }

    $installerName = "windows-translator-setup-$version-x64.exe"
    $installerPath = Join-Path $releaseDir $installerName
    $signaturePath = "$installerPath.sig"

    if (-not (Test-Path -LiteralPath $installerPath)) {
        throw "Packaged installer is missing: $installerPath"
    }
    if (-not (Test-Path -LiteralPath $signaturePath)) {
        throw "Updater signature is missing: $signaturePath"
    }

    $signatureContent = (Get-Content -Raw -Encoding UTF8 -LiteralPath $signaturePath).Trim()
    if (-not $signatureContent) {
        throw "Updater signature is empty: $signaturePath"
    }

    # .NET file reads avoid Windows PowerShell provider properties being serialized into the manifest.
    $notesText = [System.IO.File]::ReadAllText($notesPath, [System.Text.Encoding]::UTF8)
    $downloadUrl = "https://github.com/$repo/releases/download/$tag/$installerName"
    $manifest = [ordered]@{
        version = $version
        notes = $notesText
        pub_date = [DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ")
        platforms = [ordered]@{
            "windows-x86_64" = [ordered]@{
                signature = $signatureContent
                url = $downloadUrl
            }
        }
    }
    $latestJson = Join-Path $releaseDir "latest.json"
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    $manifestJson = $manifest | ConvertTo-Json -Depth 6
    $parsedManifest = $manifestJson | ConvertFrom-Json
    if ($parsedManifest.notes -isnot [string]) {
        throw "Update manifest notes must serialize as a string"
    }
    if ($parsedManifest.version -ne $version) {
        throw "Update manifest version does not match $version"
    }
    if ($parsedManifest.platforms.'windows-x86_64'.signature -ne $signatureContent) {
        throw "Update manifest signature does not match $signaturePath"
    }
    if ($parsedManifest.platforms.'windows-x86_64'.url -ne $downloadUrl) {
        throw "Update manifest URL does not match $downloadUrl"
    }
    if ($manifestJson.Length -gt 1048576) {
        throw "Update manifest is unexpectedly large: $($manifestJson.Length) characters"
    }
    [System.IO.File]::WriteAllText($latestJson, $manifestJson, $utf8NoBom)

    $releaseAssetEntries = @(
        [pscustomobject]@{ Path = $installerPath; Name = $installerName },
        [pscustomobject]@{ Path = $signaturePath; Name = "$installerName.sig" },
        [pscustomobject]@{ Path = $latestJson; Name = "latest.json" }
    )
    $checksumLines = foreach ($entry in $releaseAssetEntries) {
        $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $entry.Path).Hash.ToLowerInvariant()
        "{0}  {1}" -f $hash, $entry.Name
    }
    $checksums = Join-Path $releaseDir "SHA256SUMS.txt"
    Set-Content -LiteralPath $checksums -Value $checksumLines -Encoding Ascii

    $signature = Get-AuthenticodeSignature -LiteralPath $installerPath
    Write-Host "[release] Windows signature status for ${installerName}: $($signature.Status)"

    if (-not $hasLocalTag) {
        git tag -a $tag -m "Windows Translator $tag"
        if ($LASTEXITCODE -ne 0) {
            throw "Failed to create tag $tag"
        }
    }

    if (-not $hasRemoteTag) {
        git push origin "refs/tags/$tag"
        if ($LASTEXITCODE -ne 0) {
            throw "Failed to push tag $tag"
        }
    }

    $peeledTag = git ls-remote origin "refs/tags/$tag^{}"
    if (-not $peeledTag) {
        $peeledTag = git ls-remote origin "refs/tags/$tag"
    }
    if (-not $peeledTag) {
        throw "Unable to verify remote tag $tag"
    }
    $remoteTagCommit = ($peeledTag -split "\s+")[0]
    if ($remoteTagCommit -ne $head) {
        throw "Remote tag $tag does not point to $head"
    }

    $assets = @($installerPath, $signaturePath, $latestJson, $checksums)
    & gh release create $tag @assets `
        --repo $repo `
        --verify-tag `
        --title "Windows Translator $tag" `
        --notes-file $notesPath `
        --latest
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to create GitHub Release $tag"
    }

    $releaseView = Invoke-GhWithRetry -Arguments @(
        "release", "view", $tag, "--repo", $repo, "--json", "url,tagName,assets"
    )
    if ($releaseView.ExitCode -ne 0) {
        $detail = ($releaseView.Output | Out-String).Trim()
        throw "Unable to verify GitHub Release $tag. $detail"
    }

    $release = (($releaseView.Output | Out-String) | ConvertFrom-Json)
    if ($release.tagName -ne $tag) {
        throw "GitHub Release tag does not match $tag"
    }

    $uploadedAssetNames = @($release.assets | ForEach-Object { $_.name })
    foreach ($name in @($installerName, "$installerName.sig", "latest.json", "SHA256SUMS.txt")) {
        if (-not ($uploadedAssetNames -contains $name)) {
            throw "Release asset is missing after upload: $name"
        }
    }

    $latest = Invoke-GhWithRetry -Arguments @(
        "api", "repos/$repo/releases/latest", "--jq", ".tag_name"
    )
    if ($latest.ExitCode -ne 0 -or (($latest.Output | Out-String).Trim() -ne $tag)) {
        throw "GitHub Release $tag was not marked as the latest release"
    }

    Write-Host "[release] Published $($release.url)"
    Write-Host "[release] Tag $tag -> $head"
    Write-Host "[release] Assets: $installerName, $installerName.sig, latest.json, SHA256SUMS.txt"
}
finally {
    Pop-Location
}
