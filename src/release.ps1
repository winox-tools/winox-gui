$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

$archive = Join-Path $env:WINOX_RELEASE_DIR 'release.zip'
$checksum = Join-Path $env:WINOX_RELEASE_DIR 'release.zip.sha256'

foreach ($download in @(
    @{ Uri = $env:WINOX_RELEASE_URL; Path = $archive },
    @{ Uri = "$($env:WINOX_RELEASE_URL).sha256"; Path = $checksum }
)) {
    & $env:WINOX_RELEASE_CURL --fail --location --silent --show-error --proto '=https' --proto-redir '=https' --connect-timeout 15 --max-time 120 --output $download.Path $download.Uri
    if ($LASTEXITCODE -ne 0) { throw "Download failed with curl exit code $LASTEXITCODE." }
}

$expected = ((Get-Content -LiteralPath $checksum -Raw).Trim() -split '\s+')[0]
$actual = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
if ($actual -ine $expected) { throw 'The downloaded release archive failed SHA-256 verification.' }

Expand-Archive -LiteralPath $archive -DestinationPath (Join-Path $env:WINOX_RELEASE_DIR 'bin')
