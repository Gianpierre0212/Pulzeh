# Empaqueta únicamente el ejecutable y su guía. No recoge muestras ni preferencias.
$ErrorActionPreference = 'Stop'
$raiz = Split-Path $PSScriptRoot -Parent
Push-Location $raiz
try {
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Falló la compilación.' }
    $metadatos = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
    $version = ($metadatos.packages | Where-Object { $_.name -eq 'PULZEH' }).version
    if (!$version) { throw 'Falta la versión de PULZEH.' }
    $exe = Join-Path $metadatos.target_directory 'release\PULZEH.exe'
    $salida = Join-Path $metadatos.target_directory "PULZEH-$version-Windows.zip"
    Compress-Archive -LiteralPath @($exe, (Join-Path $raiz 'LEEME.txt')) -DestinationPath $salida -Force
    $archivo = [IO.Compression.ZipFile]::OpenRead($salida)
    try {
        if ($archivo.Entries.Count -ne 2) { throw 'Paquete incorrecto.' }
        foreach ($ruta in @($exe, (Join-Path $raiz 'LEEME.txt'))) {
            $entrada = $archivo.GetEntry((Split-Path $ruta -Leaf))
            $flujo = $entrada.Open()
            try {
                if ((Get-FileHash -InputStream $flujo).Hash -ne (Get-FileHash -LiteralPath $ruta).Hash) {
                    throw 'El contenido del paquete difiere del original.'
                }
            } finally { $flujo.Dispose() }
        }
    } finally { $archivo.Dispose() }
    $huella = (Get-FileHash $salida).Hash
    "$huella  $(Split-Path $salida -Leaf)" | Set-Content -Encoding ascii -LiteralPath "$salida.sha256"
    Write-Output $salida
} finally { Pop-Location }
