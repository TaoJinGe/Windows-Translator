function Read-UpdateSigningPassword {
    param([Parameter(Mandatory = $true)][string]$PasswordFile)

    if (-not (Test-Path -LiteralPath $PasswordFile)) {
        throw "Update signing password file is missing: $PasswordFile"
    }

    try {
        $encrypted = (Get-Content -Raw -Encoding ASCII -LiteralPath $PasswordFile).Trim()
        $secure = ConvertTo-SecureString -String $encrypted
        $bstr = [System.Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
        try {
            return [System.Runtime.InteropServices.Marshal]::PtrToStringAuto($bstr)
        }
        finally {
            [System.Runtime.InteropServices.Marshal]::ZeroFreeBSTR($bstr)
        }
    }
    catch {
        throw "Unable to read the update signing password from $PasswordFile. Set TAURI_SIGNING_PRIVATE_KEY_PASSWORD. $($_.Exception.Message)"
    }
}

function Initialize-UpdateSigning {
    param([string]$ProjectRoot = "")

    $candidateKeyFile = $null

    if ([string]::IsNullOrWhiteSpace($env:TAURI_SIGNING_PRIVATE_KEY)) {
        $defaultKey = Join-Path $env:USERPROFILE ".tauri\windows-translator.key"
        if (-not (Test-Path -LiteralPath $defaultKey)) {
            throw "Update signing key not found. Set TAURI_SIGNING_PRIVATE_KEY to the private key path or content, or place it at $defaultKey."
        }

        $env:TAURI_SIGNING_PRIVATE_KEY = $defaultKey
        $candidateKeyFile = $defaultKey
    }
    else {
        try {
            if (Test-Path -LiteralPath $env:TAURI_SIGNING_PRIVATE_KEY -ErrorAction Stop) {
                $candidateKeyFile = $env:TAURI_SIGNING_PRIVATE_KEY
            }
        }
        catch {
            $candidateKeyFile = $null
        }
    }

    if ([string]::IsNullOrEmpty($env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD)) {
        $passwordFile = $null

        if ($candidateKeyFile) {
            $candidatePasswordFile = "$candidateKeyFile.pass"
            if (Test-Path -LiteralPath $candidatePasswordFile) {
                $passwordFile = $candidatePasswordFile
            }
        }

        if (-not $passwordFile) {
            throw "Update signing password is not configured. Set TAURI_SIGNING_PRIVATE_KEY_PASSWORD to the private key password."
        }

        $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = Read-UpdateSigningPassword -PasswordFile $passwordFile
    }

    if ($candidateKeyFile -and $ProjectRoot) {
        $pubPath = "$candidateKeyFile.pub"
        if (Test-Path -LiteralPath $pubPath) {
            $configPath = Join-Path $ProjectRoot "src-tauri\tauri.conf.json"
            if (Test-Path -LiteralPath $configPath) {
                $config = Get-Content -Raw -Encoding UTF8 -LiteralPath $configPath | ConvertFrom-Json
                $configured = $config.plugins.updater.pubkey
                $generated = (Get-Content -Raw -Encoding UTF8 -LiteralPath $pubPath).Trim()

                if ($configured -ne $generated) {
                    throw "Update signing key does not match src-tauri/tauri.conf.json plugins.updater.pubkey."
                }
            }
        }
    }
}
