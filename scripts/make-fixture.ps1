<#
.SYNOPSIS
  Crea una carpeta de pruebas segura en %TEMP%\quadra-fixture para probar
  escaneos, búsqueda y borrados sin tocar jamás archivos reales del PC.
#>
$ErrorActionPreference = "Stop"

$fixtureRoot = Join-Path $env:TEMP "quadra-fixture"

if (Test-Path $fixtureRoot) {
  Remove-Item -Path $fixtureRoot -Recurse -Force
}

function New-DummyFile {
  param(
    [string]$Path,
    [int]$SizeMb,
    [int]$DaysOld = 0
  )
  $parent = Split-Path -Path $Path -Parent
  if (-not (Test-Path $parent)) {
    New-Item -ItemType Directory -Path $parent -Force | Out-Null
  }
  $bytes = [int64]$SizeMb * 1MB
  $fs = [System.IO.File]::Create($Path)
  try {
    $fs.SetLength($bytes)
  } finally {
    $fs.Dispose()
  }
  if ($DaysOld -gt 0) {
    $oldDate = (Get-Date).AddDays(-$DaysOld)
    (Get-Item $Path).LastWriteTime = $oldDate
  }
}

# 1. Proyecto con package.json + node_modules falso (Seguro: Sí)
$projDir = Join-Path $fixtureRoot "Proyectos\proyecto-web"
New-Item -ItemType Directory -Path (Join-Path $projDir "node_modules\paquete-grande") -Force | Out-Null
Set-Content -Path (Join-Path $projDir "package.json") -Value '{"name":"proyecto-web","version":"1.0.0"}' -Encoding UTF8
New-DummyFile -Path (Join-Path $projDir "node_modules\paquete-grande\bundle.js") -SizeMb 12

# 2. Vídeos de relleno (Con cuidado)
New-DummyFile -Path (Join-Path $fixtureRoot "Videos\clip_prueba.mp4") -SizeMb 15
New-DummyFile -Path (Join-Path $fixtureRoot "Videos\grabacion_antigua.mkv") -SizeMb 8 -DaysOld 120

# 3. Descargas antiguas (> 90 días)
New-DummyFile -Path (Join-Path $fixtureRoot "Descargas\instalador_viejo.exe") -SizeMb 6 -DaysOld 140
New-DummyFile -Path (Join-Path $fixtureRoot "Descargas\backup_fotos.zip") -SizeMb 5 -DaysOld 110

# 4. Carpeta tipo juego de Steam
$steamApps = Join-Path $fixtureRoot "SteamLibrary\steamapps"
$gameDir = Join-Path $steamApps "common\JuegoPrueba"
New-Item -ItemType Directory -Path $gameDir -Force | Out-Null
@"
"AppState"
{
    "appid" "999999"
    "name" "Juego de Prueba"
    "installdir" "JuegoPrueba"
}
"@ | Set-Content -Path (Join-Path $steamApps "appmanifest_999999.acf") -Encoding UTF8
New-DummyFile -Path (Join-Path $gameDir "datos.pak") -SizeMb 10

Write-Output "Carpeta de pruebas creada en: $fixtureRoot"
Write-Output "Puedes elegir esta carpeta en Quadra con 'Elegir carpeta...' para probar borrados de forma 100% segura."
