# SPDX-License-Identifier: GPL-3.0-or-later
# Builds self-extracting cross-platform Linux (.run) and macOS (.command) installers from Windows.

$ErrorActionPreference = 'Stop'
$Python = 'C:\msys64\ucrt64\bin\python3.exe'
if (-not (Test-Path -LiteralPath $Python)) {
    $Python = (Get-Command python -ErrorAction Stop).Source
}

& $Python (Join-Path $PSScriptRoot 'pack_cross_installers.py')
if ($LASTEXITCODE -ne 0) {
    throw "pack_cross_installers.py failed with exit code $LASTEXITCODE"
}
