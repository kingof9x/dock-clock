<#
.SYNOPSIS
  Builds Dock Clock and packages it as an installable Command Palette extension (.msix).

.DESCRIPTION
  Works in Windows PowerShell 5.1 and PowerShell 7.

.EXAMPLE
  ./pack.ps1 -SelfSign -Install
    Build, sign with a test certificate and install on this PC. The first run asks for
    administrator approval once, to trust the test certificate.

.EXAMPLE
  ./pack.ps1 -CertSubject 'CN=Example' -Install
    Sign with a certificate that is already in your personal store and already trusted.

.EXAMPLE
  ./pack.ps1 -Version 1.0.0.0 -Unsigned -IdentityName Publisher.DockClock -Publisher 'CN=1234...'
    An unsigned package for the Microsoft Store, using the identity Partner Center gives you.
#>
param(
  [string]$Version = '0.1.0.0',
  [ValidateSet('x64', 'arm64')][string]$Platform = 'x64',
  [string]$IdentityName = 'DockClock',
  [string]$Publisher = 'CN=DockClock',
  [string]$PublisherDisplayName = 'kingof9x',
  # Sign with the certificate in Cert:\CurrentUser\My that has this subject. Sets the publisher too.
  [string]$CertSubject,
  # Create (or reuse) a test certificate for $Publisher and sign with it.
  [switch]$SelfSign,
  [switch]$Unsigned,
  [switch]$Install
)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
if ($CertSubject) { $Publisher = $CertSubject }

$target = if ($Platform -eq 'arm64') { 'aarch64-pc-windows-msvc' } else { 'x86_64-pc-windows-msvc' }
$out = Join-Path $root "out\$Platform"
$layout = Join-Path $out 'layout'
$msix = Join-Path $out "DockClock_${Version}_$Platform.msix"

# 1. Build
Push-Location $root
try {
  cargo build --release --target $target
  if ($LASTEXITCODE) { throw 'cargo build failed' }
} finally { Pop-Location }

# 2. Lay out the package contents
if (Test-Path $layout) { Remove-Item $layout -Recurse -Force }
New-Item -ItemType Directory -Force $layout, (Join-Path $layout 'Public') | Out-Null
Copy-Item (Join-Path $root "target\$target\release\dock-clock.exe") $layout
# Command Palette talks to the extension through the interfaces described in this file.
Copy-Item (Join-Path $root 'package\Microsoft.CommandPalette.Extensions.winmd') $layout
Copy-Item (Join-Path $root 'package\Assets') $layout -Recurse

$manifest = Get-Content (Join-Path $root 'package\AppxManifest.xml') -Raw
$manifest = $manifest `
  -replace '(<Identity\s+Name=")[^"]+"', "`${1}$IdentityName`"" `
  -replace '(\sPublisher=")[^"]+"', "`${1}$Publisher`"" `
  -replace '(<Identity[^>]*?\sVersion=")[^"]+"', "`${1}$Version`"" `
  -replace 'ProcessorArchitecture="[^"]+"', "ProcessorArchitecture=`"$Platform`"" `
  -replace '<PublisherDisplayName>[^<]*</PublisherDisplayName>', "<PublisherDisplayName>$PublisherDisplayName</PublisherDisplayName>"
[IO.File]::WriteAllText((Join-Path $layout 'AppxManifest.xml'), $manifest, (New-Object Text.UTF8Encoding $false))

# 3. Pack
function Find-SdkTool([string]$name) {
  $nuget = if ($env:NUGET_PACKAGES) { $env:NUGET_PACKAGES } else { Join-Path $HOME '.nuget\packages' }
  $places = @(
    (Join-Path $nuget 'microsoft.windows.sdk.buildtools'),
    (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin')
  ) | Where-Object { Test-Path $_ }
  $found = Get-ChildItem $places -Recurse -Filter $name -ErrorAction SilentlyContinue |
    Where-Object { $_.Directory.Name -eq 'x64' } | Sort-Object FullName -Descending | Select-Object -First 1
  if (-not $found) { throw "$name not found. Install the Windows SDK, or restore the Microsoft.Windows.SDK.BuildTools NuGet package." }
  $found.FullName
}
& (Find-SdkTool 'makeappx.exe') pack /o /d $layout /p $msix | Out-Null
if ($LASTEXITCODE) { throw 'makeappx failed' }

# 4. Sign. The certificate's subject must equal the package's publisher or Windows refuses it.
if (-not $Unsigned) {
  $cert = Get-ChildItem Cert:\CurrentUser\My |
    Where-Object { $_.Subject -eq $Publisher -and $_.NotAfter -gt (Get-Date) -and $_.HasPrivateKey } | Select-Object -First 1
  if (-not $cert -and $SelfSign) {
    $cert = New-SelfSignedCertificate -Type Custom -Subject $Publisher -KeyUsage DigitalSignature `
      -FriendlyName 'Dock Clock test signing' -CertStoreLocation Cert:\CurrentUser\My -NotAfter (Get-Date).AddYears(5) `
      -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
  }
  if (-not $cert) { throw "No certificate with subject '$Publisher' in your personal store. Use -SelfSign to create a test one, or -Unsigned." }

  & (Find-SdkTool 'signtool.exe') sign /fd SHA256 /sha1 $cert.Thumbprint /s My $msix | Out-Null
  if ($LASTEXITCODE) { throw 'signtool failed' }

  $cer = Join-Path $out 'DockClock.cer'
  Export-Certificate -Cert $cert -FilePath $cer | Out-Null
  $trusted = Get-ChildItem Cert:\LocalMachine\TrustedPeople | Where-Object Thumbprint -eq $cert.Thumbprint
  if ($Install -and -not $trusted) {
    Write-Host 'Trusting the test certificate for app installs. Approve the administrator prompt.'
    Start-Process powershell -Verb RunAs -Wait -ArgumentList '-NoProfile', '-Command',
      "Import-Certificate -FilePath '$cer' -CertStoreLocation Cert:\LocalMachine\TrustedPeople"
  }
}

if ($Install) {
  if ($Unsigned) { throw 'An unsigned package cannot be installed. Remove -Unsigned.' }
  Add-AppxPackage $msix -ForceApplicationShutdown -ForceUpdateFromAnyVersion
  Write-Host 'Installed. Restart Command Palette (or PowerToys) to load it.'
}
Write-Host "Package: $msix"
