# SPDX-License-Identifier: GPL-3.0-or-later
# Stages a completely self-contained Windows x64 runtime bundle for Flash
# under build\flash-windows using MSYS2 UCRT64 libraries.

param(
    [string]$MsysRoot = 'C:\msys64',
    [string]$BundleDir = ''
)

$ErrorActionPreference = 'Stop'
$RepoRoot = Split-Path -Parent $PSScriptRoot

if ([string]::IsNullOrWhiteSpace($BundleDir)) {
    $BundleDir = Join-Path $RepoRoot 'build\flash-windows'
}

$UcrtBin   = Join-Path $MsysRoot 'ucrt64\bin'
$UcrtLib   = Join-Path $MsysRoot 'ucrt64\lib'
$UcrtShare = Join-Path $MsysRoot 'ucrt64\share'
$UcrtEtc   = Join-Path $MsysRoot 'ucrt64\etc'
$BashExe   = Join-Path $MsysRoot 'usr\bin\bash.exe'

$BuiltExe = Join-Path $RepoRoot 'target\x86_64-pc-windows-gnu\release\flash.exe'
if (-not (Test-Path -LiteralPath $BuiltExe)) {
    throw "Compiled flash.exe not found at $BuiltExe. Run cargo build --release --target x86_64-pc-windows-gnu first."
}
Write-Host "==> Using compiled binary: $BuiltExe"

Write-Host "==> Staging self-contained Windows bundle at $BundleDir ..."
if (Test-Path -LiteralPath $BundleDir) {
    Remove-Item -LiteralPath $BundleDir -Recurse -Force
}

$DstBin      = Join-Path $BundleDir 'bin'
$DstEtc      = Join-Path $BundleDir 'etc'
$DstLib      = Join-Path $BundleDir 'lib'
$DstShare    = Join-Path $BundleDir 'share'
$DstLoaders  = Join-Path $DstLib 'gdk-pixbuf-2.0\2.10.0\loaders'
$DstEnchant  = Join-Path $DstLib 'enchant-2'
$DstSchemas  = Join-Path $DstShare 'glib-2.0\schemas'
$DstIcons    = Join-Path $DstShare 'icons'
$DstHunspell = Join-Path $DstShare 'hunspell'
$DstLocale   = Join-Path $DstShare 'locale'

foreach ($d in @($DstBin, $DstEtc, $DstLib, $DstShare, $DstLoaders, $DstEnchant, $DstSchemas, $DstIcons, $DstHunspell, $DstLocale)) {
    New-Item -ItemType Directory -Force -Path $d | Out-Null
}

# 1. Core binaries & helpers
Copy-Item -LiteralPath $BuiltExe -Destination (Join-Path $DstBin 'flash.exe') -Force
foreach ($helper in @('gdbus.exe', 'gspawn-win64-helper.exe', 'gspawn-win64-helper-console.exe')) {
    $hp = Join-Path $UcrtBin $helper
    if (Test-Path -LiteralPath $hp) {
        Copy-Item -LiteralPath $hp -Destination (Join-Path $DstBin $helper) -Force
    }
}

# 2. Core GDK-Pixbuf loaders
$CoreLoaders = @(
    'pixbufloader_svg.dll',
    'libpixbufloader-ani.dll',
    'libpixbufloader-bmp.dll',
    'libpixbufloader-gif.dll',
    'libpixbufloader-icns.dll',
    'libpixbufloader-ico.dll',
    'libpixbufloader-jpeg.dll',
    'libpixbufloader-png.dll',
    'libpixbufloader-pnm.dll',
    'libpixbufloader-qtif.dll',
    'libpixbufloader-tga.dll',
    'libpixbufloader-tiff.dll',
    'libpixbufloader-xbm.dll',
    'libpixbufloader-xpm.dll'
)
foreach ($ldr in $CoreLoaders) {
    $src = Join-Path $UcrtLib "gdk-pixbuf-2.0\2.10.0\loaders\$ldr"
    if (Test-Path -LiteralPath $src) {
        Copy-Item -LiteralPath $src -Destination (Join-Path $DstLoaders $ldr) -Force
    }
}

# 3. Enchant spellcheck providers
foreach ($prov in @('enchant_hunspell.dll', 'enchant_winspell.dll')) {
    $src = Join-Path $UcrtLib "enchant-2\$prov"
    if (Test-Path -LiteralPath $src) {
        Copy-Item -LiteralPath $src -Destination (Join-Path $DstEnchant $prov) -Force
    }
}

# 4. Exact transitive DLL closure via MSYS2 ldd
Write-Host '==> Resolving exact transitive DLL dependencies...'
$env:MSYSTEM = 'UCRT64'
$env:CHERE_INVOKING = '1'
$BundleUnix = '/' + $BundleDir.Substring(0, 1).ToLower() + ($BundleDir.Substring(2) -replace '\\', '/')
$DllList = & $BashExe -lc "ldd '$BundleUnix/bin/flash.exe' '$BundleUnix/bin/gdbus.exe' '$BundleUnix/lib/gdk-pixbuf-2.0/2.10.0/loaders/'*.dll '$BundleUnix/lib/enchant-2/'*.dll 2>/dev/null | grep -i '/ucrt64/bin/' | awk '{print `$3}' | sort -u"
$CopiedDlls = 0
foreach ($dllUnix in $DllList) {
    $dllName = Split-Path -Leaf $dllUnix.Trim()
    if ([string]::IsNullOrWhiteSpace($dllName)) { continue }
    $srcDll = Join-Path $UcrtBin $dllName
    if (Test-Path -LiteralPath $srcDll) {
        Copy-Item -LiteralPath $srcDll -Destination (Join-Path $DstBin $dllName) -Force
        $CopiedDlls++
    }
}
if ($CopiedDlls -lt 40) {
    throw "Expected at least 40 runtime DLLs, only bundled $CopiedDlls."
}
Write-Host "    Bundled $CopiedDlls runtime DLLs."

# 5. Portable relative GDK-Pixbuf loaders.cache
Write-Host '==> Generating portable GDK-Pixbuf loaders.cache...'
$CacheOut = Join-Path $DstLib 'gdk-pixbuf-2.0\2.10.0\loaders.cache'
$LoaderQuery = & $BashExe -lc "GDK_PIXBUF_MODULEDIR='$BundleUnix/lib/gdk-pixbuf-2.0/2.10.0/loaders' /ucrt64/bin/gdk-pixbuf-query-loaders.exe"
$NormLines = foreach ($line in $LoaderQuery) {
    if ($line -match '^".*loaders[/\\]+([^"\\\/]+)"$') {
        '"lib\\gdk-pixbuf-2.0\\2.10.0\\loaders\\' + $Matches[1] + '"'
    } else {
        $line
    }
}
[System.IO.File]::WriteAllLines($CacheOut, $NormLines, (New-Object System.Text.UTF8Encoding($false)))

# 6. Fontconfig, GtkSourceView 5 (+ all 11 Flash themes), Hunspell dicts, MIME
Write-Host '==> Copying fontconfig, 11 themes, schemas, icons, and dictionaries...'
Copy-Item -Path (Join-Path $UcrtEtc 'fonts') -Destination $DstEtc -Recurse -Force
Copy-Item -Path (Join-Path $UcrtShare 'gtksourceview-5') -Destination $DstShare -Recurse -Force
Copy-Item -Path (Join-Path $RepoRoot 'data\gtksourceview-5\styles\*.xml') -Destination (Join-Path $DstShare 'gtksourceview-5\styles') -Force
Copy-Item -Path (Join-Path $UcrtShare 'mime') -Destination $DstShare -Recurse -Force

foreach ($dict in @('en_US.aff', 'en_US.dic', 'en_GB.aff', 'en_GB.dic')) {
    $src = Join-Path $UcrtShare "hunspell\$dict"
    if (Test-Path -LiteralPath $src) {
        Copy-Item -LiteralPath $src -Destination (Join-Path $DstHunspell $dict) -Force
    }
}

# 7. GSettings schemas (GTK4 + Flash) & compile gschemas.compiled
Get-ChildItem -Path (Join-Path $UcrtShare 'glib-2.0\schemas') -Filter 'org.gtk.gtk4.*.gschema.xml' |
    ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $DstSchemas -Force }
Copy-Item -LiteralPath (Join-Path $RepoRoot 'data\org.flash.Editor.gschema.xml') -Destination $DstSchemas -Force
& (Join-Path $UcrtBin 'glib-compile-schemas.exe') $DstSchemas
if ($LASTEXITCODE -ne 0) { throw "glib-compile-schemas failed ($LASTEXITCODE)" }

# 8. Icons (Adwaita + clean hicolor with milky-white Flash Grenade icons)
Copy-Item -Path (Join-Path $UcrtShare 'icons\Adwaita') -Destination $DstIcons -Recurse -Force
$DstHicolor = Join-Path $DstIcons 'hicolor'
New-Item -ItemType Directory -Force -Path (Join-Path $DstHicolor 'scalable\apps') | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DstHicolor 'symbolic\apps') | Out-Null
Copy-Item -LiteralPath (Join-Path $UcrtShare 'icons\hicolor\index.theme') -Destination (Join-Path $DstHicolor 'index.theme') -Force
Copy-Item -LiteralPath (Join-Path $RepoRoot 'data\icons\hicolor\scalable\apps\org.flash.Editor.svg') -Destination (Join-Path $DstHicolor 'scalable\apps\org.flash.Editor.svg') -Force
Copy-Item -LiteralPath (Join-Path $RepoRoot 'data\icons\hicolor\scalable\apps\org.flash.Editor.svg') -Destination (Join-Path $DstHicolor 'scalable\apps\flash.svg') -Force
Copy-Item -LiteralPath (Join-Path $RepoRoot 'data\icons\hicolor\symbolic\apps\org.flash.Editor-symbolic.svg') -Destination (Join-Path $DstHicolor 'symbolic\apps\org.flash.Editor-symbolic.svg') -Force
Copy-Item -LiteralPath (Join-Path $RepoRoot 'data\icons\hicolor\symbolic\apps\org.flash.Editor-symbolic.svg') -Destination (Join-Path $DstHicolor 'symbolic\apps\flash-symbolic.svg') -Force
Copy-Item -LiteralPath (Join-Path $RepoRoot 'build-aux\win32\org.flash.Editor.ico') -Destination (Join-Path $DstIcons 'flash.ico') -Force
& (Join-Path $UcrtBin 'gtk4-update-icon-cache.exe') -f -t $DstHicolor
& (Join-Path $UcrtBin 'gtk4-update-icon-cache.exe') -f -t (Join-Path $DstIcons 'Adwaita')

# 9. Translations
$MsgFmt = Join-Path $UcrtBin 'msgfmt.exe'
$PoDir = Join-Path $RepoRoot 'po'
if ((Test-Path -LiteralPath $MsgFmt) -and (Test-Path -LiteralPath $PoDir)) {
    Get-ChildItem -Path $PoDir -Filter '*.po' | ForEach-Object {
        $lang = $_.BaseName
        $moDir = Join-Path $DstLocale "$lang\LC_MESSAGES"
        New-Item -ItemType Directory -Force -Path $moDir | Out-Null
        & $MsgFmt -o (Join-Path $moDir 'flash.mo') $_.FullName
    }
}

# 10. License & rendered 256px logo PNG for installer
Copy-Item -LiteralPath (Join-Path $RepoRoot 'LICENSE') -Destination (Join-Path $BundleDir 'LICENSE') -Force
$LogoPng = Join-Path $PSScriptRoot 'flash.png'
& (Join-Path $UcrtBin 'rsvg-convert.exe') -w 256 -h 256 (Join-Path $RepoRoot 'data\icons\hicolor\scalable\apps\org.flash.Editor.svg') -o $LogoPng
if ($LASTEXITCODE -ne 0) { throw "rsvg-convert failed ($LASTEXITCODE)" }

$Stats = Get-ChildItem -LiteralPath $BundleDir -Recurse -File | Measure-Object -Property Length -Sum
Write-Host ("==> Bundle staged: {0} files ({1:N2} MB)" -f $Stats.Count, ($Stats.Sum / 1MB))
