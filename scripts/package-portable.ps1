param(
    [Parameter(Mandatory)][ValidateSet('mftree', 'uninst')][string] $Utility,
    [Parameter(Mandatory)][string] $GuiExe,
    [Parameter(Mandatory)][string] $CliExe,
    [Parameter(Mandatory)][string] $OutputDirectory
)

$ErrorActionPreference = 'Stop'
$app = @{ mftree = 'winox-tree'; uninst = 'winox-cleaner' }[$Utility]
$cli = "$Utility.exe"
$assetDirectory = New-Item -ItemType Directory -Path $OutputDirectory -Force
$assetDirectory = $assetDirectory.FullName
$guiAsset = Join-Path $assetDirectory "$app.exe"
Copy-Item -LiteralPath $GuiExe -Destination $guiAsset
$process = Start-Process -FilePath $guiAsset -ArgumentList '--check-launch' -WindowStyle Hidden -PassThru -Wait
if ($process.ExitCode -ne 0) { throw "$app startup check failed: $($process.ExitCode)" }

$offline = New-Item -ItemType Directory -Path (Join-Path $assetDirectory 'offline') -Force
$offline = $offline.FullName
Copy-Item -LiteralPath $guiAsset -Destination $offline
$cliAsset = Join-Path $offline $cli
Copy-Item -LiteralPath $CliExe -Destination $cliAsset
& $cliAsset --help | Out-Null
if ($LASTEXITCODE -ne 0) { throw "$cli startup check failed: $LASTEXITCODE" }

$cliZip = Join-Path $assetDirectory "$Utility-x86_64-pc-windows.zip"
$guiZip = Join-Path $assetDirectory "$app-windows-x64.zip"
Compress-Archive -LiteralPath $cliAsset -DestinationPath $cliZip -Force
Compress-Archive -Path (Join-Path $offline '*') -DestinationPath $guiZip -Force
foreach ($asset in @($guiAsset, $cliZip, $guiZip)) {
    $hash = (Get-FileHash -LiteralPath $asset -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $(Split-Path -Leaf $asset)" | Set-Content -LiteralPath "$asset.sha256" -Encoding ascii
}
