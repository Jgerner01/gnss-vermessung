# Zweck:    Erhoeht die Buildnummer, testet, baut und erzeugt die beiden Dateien, die der Update-Dienst erwartet:
#             gnss-vermessung-v<Version>-win-x64.zip  und  ...zip.sha256
#           Die Version stammt aus Cargo.toml. Das Skript veroeffentlicht nichts.
# Aufruf:   powershell -ExecutionPolicy Bypass -File tools\Release-Paket.ps1 [-GleicherBuild]
# Hardware: Windows-PC
# Autor:    Johann Gerner

param(
    # Buildnummer nicht erhoehen
    [switch]$GleicherBuild
)

$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)

$treffer = Select-String -Path "Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $treffer) { throw "Die Version wurde in Cargo.toml nicht gefunden." }
$version = $treffer.Matches[0].Groups[1].Value
$tag = "v$version"

$build = [int](Get-Content "BUILDNUMMER" -Raw).Trim()
if (-not $GleicherBuild) {
    $build++
    [System.IO.File]::WriteAllText((Resolve-Path "BUILDNUMMER"), "$build`n")
}

Write-Host "Baue gnss-vermessung $version (Build $build) ..."
cargo test --release
if ($LASTEXITCODE -ne 0) { throw "Tests fehlgeschlagen." }
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build ist fehlgeschlagen." }

$ziel = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
if (-not $ziel) { throw "Der Zielordner von cargo konnte nicht ermittelt werden." }
$dateien = @("$ziel\release\gnss-gui.exe", "$ziel\release\gnss-vermessung.exe", "README.md")
foreach ($d in $dateien) { if (-not (Test-Path $d)) { throw "$d fehlt." } }

New-Item -ItemType Directory -Force -Path "dist" | Out-Null
$zipName = "gnss-vermessung-$tag-win-x64.zip"
$zipPfad = Join-Path "dist" $zipName
if (Test-Path $zipPfad) { Remove-Item $zipPfad }
Compress-Archive -Path $dateien -DestinationPath $zipPfad

$hash = (Get-FileHash -Algorithm SHA256 -Path $zipPfad).Hash
# Format: "<Pruefsumme>  <Dateiname>", ohne Byte-Order-Mark
[System.IO.File]::WriteAllText((Join-Path (Resolve-Path "dist") "$zipName.sha256"), "$hash  $zipName`n")

Write-Host ""
Write-Host "Fertig: $zipPfad  (Build $build)"
Write-Host "Naechste Schritte:"
Write-Host "  git commit -am `"Release $tag (Build $build)`"; git push"
Write-Host "  gh release create $tag `"$zipPfad`" `"$zipPfad.sha256`" --title `"GNSS-Vermessung $version`" --notes `"...`""
