# SPDX-License-Identifier: GPL-3.0-or-later
# Reproducible Windows x64 Installer Builder for Flash
# Uses only built-in Windows tools (makecab.exe + .NET Framework 64-bit csc.exe).

param(
    [string]$BundleDir = '',
    [string]$OutputExe = '',
    [switch]$Restage
)

$ErrorActionPreference = 'Stop'
$RepoRoot = Split-Path -Parent $PSScriptRoot

if ([string]::IsNullOrWhiteSpace($BundleDir)) {
    $BundleDir = Join-Path $RepoRoot 'build\flash-windows'
}
if ([string]::IsNullOrWhiteSpace($OutputExe)) {
    $OutputExe = Join-Path $RepoRoot 'dist\Flash-Setup.exe'
}

$BundleDir = [System.IO.Path]::GetFullPath($BundleDir)
$OutputExe = [System.IO.Path]::GetFullPath($OutputExe)
$OutputDir = Split-Path -Parent $OutputExe

$AppExe = Join-Path $BundleDir 'bin\flash.exe'
if ($Restage -or -not (Test-Path -LiteralPath $AppExe)) {
    & (Join-Path $PSScriptRoot 'stage-bundle.ps1') -BundleDir $BundleDir
}

$IconIco  = Join-Path $RepoRoot  'build-aux\win32\org.flash.Editor.ico'
$IconPng  = Join-Path $PSScriptRoot 'flash.png'
$License  = Join-Path $RepoRoot  'LICENSE'
$SetupCs  = Join-Path $PSScriptRoot 'Setup.cs'
$UninstCs = Join-Path $PSScriptRoot 'Uninstaller.cs'
$CscExe   = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$MakeCab  = 'C:\Windows\System32\makecab.exe'

foreach ($req in @($AppExe, $IconIco, $IconPng, $License, $SetupCs, $UninstCs, $CscExe, $MakeCab)) {
    if (-not (Test-Path -LiteralPath $req)) {
        throw "Required build input or tool not found: $req"
    }
}

$WorkDir = Join-Path $RepoRoot 'build\installer-work'
if (Test-Path -LiteralPath $WorkDir) {
    Remove-Item -LiteralPath $WorkDir -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $WorkDir | Out-Null
New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null

try {
    $Files = @(Get-ChildItem -LiteralPath $BundleDir -Recurse -File | Where-Object { $_.Name -notlike '*.dll.a' })
    $TotalBytes = ($Files | Measure-Object -Property Length -Sum).Sum
    Write-Host ("==> Compressing {0} files ({1:N2} MB) into solid LZX:21 cabinet..." -f $Files.Count, ($TotalBytes / 1MB))

    $DdfPath = Join-Path $WorkDir 'payload.ddf'
    $CabPath = Join-Path $WorkDir 'payload.cab'
    $DdfLines = New-Object System.Collections.Generic.List[string]
    $DdfLines.Add('.OPTION EXPLICIT')
    $DdfLines.Add('.Set CabinetNameTemplate=payload.cab')
    $DdfLines.Add(".Set DiskDirectoryTemplate=$WorkDir")
    $DdfLines.Add('.Set InfFileName=NUL')
    $DdfLines.Add('.Set RptFileName=NUL')
    $DdfLines.Add('.Set MaxDiskSize=0')
    $DdfLines.Add('.Set CabinetFileCountThreshold=0')
    $DdfLines.Add('.Set FolderFileCountThreshold=0')
    $DdfLines.Add('.Set FolderSizeThreshold=0')
    $DdfLines.Add('.Set UniqueFiles=OFF')
    $DdfLines.Add('.Set Cabinet=ON')
    $DdfLines.Add('.Set Compress=ON')
    $DdfLines.Add('.Set CompressionType=LZX')
    $DdfLines.Add('.Set CompressionMemory=21')

    $Grouped = $Files | Group-Object DirectoryName
    foreach ($grp in $Grouped) {
        $relDir = if ($grp.Name.Length -gt $BundleDir.Length) { $grp.Name.Substring($BundleDir.Length + 1) } else { '' }
        $DdfLines.Add(".Set DestinationDir=`"$relDir`"")
        foreach ($f in $grp.Group) {
            $DdfLines.Add("`"$($f.FullName)`" `"$($f.Name)`"")
        }
    }
    [System.IO.File]::WriteAllLines($DdfPath, $DdfLines, [System.Text.Encoding]::Default)

    & $MakeCab /V1 /F $DdfPath | Out-Null
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $CabPath)) {
        throw "makecab.exe failed with exit code $LASTEXITCODE"
    }
    Write-Host ("    Cabinet created: {0:N2} MB" -f ((Get-Item -LiteralPath $CabPath).Length / 1MB))

    $WpfDir = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\WPF'
    $WpfRefs = @(
        '/r:System.dll',
        '/r:System.Core.dll',
        '/r:System.Xaml.dll',
        '/r:System.Windows.Forms.dll',
        "/r:$WpfDir\WindowsBase.dll",
        "/r:$WpfDir\PresentationCore.dll",
        "/r:$WpfDir\PresentationFramework.dll"
    )

    Write-Host '==> Compiling Glassy WPF Uninstall-Flash.exe (x64)...'
    $UninstExe = Join-Path $WorkDir 'Uninstall-Flash.exe'
    & $CscExe /nologo /target:winexe /platform:x64 /optimize+ `
        "/win32icon:$IconIco" `
        "/resource:$IconPng,Flash.Logo.png" `
        "/resource:$IconIco,Flash.AppIcon.ico" `
        @WpfRefs `
        "/out:$UninstExe" $UninstCs
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $UninstExe)) {
        throw "Failed to compile Uninstall-Flash.exe (exit code $LASTEXITCODE)"
    }

    $ExactTotalBytes = [int64]$TotalBytes + (Get-Item -LiteralPath $UninstExe).Length
    $ExactTotalFiles = $Files.Count + 1
    $MetaPath = Join-Path $WorkDir 'payload-meta.txt'
    [System.IO.File]::WriteAllText($MetaPath, "$ExactTotalFiles|$ExactTotalBytes", [System.Text.Encoding]::UTF8)

    Write-Host '==> Compiling single-file Glassy WPF Flash-Setup.exe (x64)...'
    & $CscExe /nologo /target:winexe /platform:x64 /optimize+ `
        "/win32icon:$IconIco" `
        "/resource:$CabPath,Flash.Payload.cab" `
        "/resource:$MetaPath,Flash.PayloadMeta.txt" `
        "/resource:$UninstExe,Flash.Uninstall.exe" `
        "/resource:$License,Flash.LICENSE" `
        "/resource:$IconPng,Flash.Logo.png" `
        "/resource:$IconIco,Flash.AppIcon.ico" `
        @WpfRefs `
        "/out:$OutputExe" $SetupCs
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $OutputExe)) {
        throw "Failed to compile Flash-Installer.exe (exit code $LASTEXITCODE)"
    }

    # Notify Windows Shell that the output installer binary and its embedded icon updated
    try {
        Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class FlashShellNotify {
    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    public static extern void SHChangeNotify(int wEventId, uint uFlags, string dwItem1, IntPtr dwItem2);
}
"@ -ErrorAction SilentlyContinue
        [FlashShellNotify]::SHChangeNotify(0x00002000, 0x1005, $OutputExe, [IntPtr]::Zero)
        [FlashShellNotify]::SHChangeNotify(0x08000000, 0x1000, $null, [IntPtr]::Zero)
    } catch { }

    $OutInfo = Get-Item -LiteralPath $OutputExe
    $Sha256  = (Get-FileHash -LiteralPath $OutputExe -Algorithm SHA256).Hash
    Write-Host ''
    Write-Host '==> Build Succeeded!'
    Write-Host ("    Installer : {0}" -f $OutInfo.FullName)
    Write-Host ("    Size      : {0:N2} MB ({1:N0} bytes)" -f ($OutInfo.Length / 1MB), $OutInfo.Length)
    Write-Host ("    Version   : {0}" -f $OutInfo.VersionInfo.FileVersion)
    Write-Host ("    SHA-256   : {0}" -f $Sha256)
} finally {
    if (Test-Path -LiteralPath $WorkDir) {
        Remove-Item -LiteralPath $WorkDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
