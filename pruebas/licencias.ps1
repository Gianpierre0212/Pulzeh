# Incluye los avisos disponibles de la cadena real para Windows x64, sin rutas locales.
param([switch]$PorArchivo)
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'cargo-datos.ps1')
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $lista=Leer-DatosCargo -Parametros @('tree','--locked','--offline','--target','x86_64-pc-windows-msvc','--prefix','none','--format','{p} {l}') -PorArchivo:$PorArchivo
    if ($LASTEXITCODE) {throw 'No se pudo resolver el árbol de licencias'}
    $carpeta=if($env:CARGO_HOME){$env:CARGO_HOME}else{Join-Path $HOME '.cargo'}
    $salida=[Text.StringBuilder]::new()
    [void]$salida.AppendLine('PULZEH | Componentes de terceros para Windows x64')
    [void]$salida.AppendLine('El código propio no incluye una licencia de redistribución pública. Cada dependencia conserva su licencia.')
    $paquetes=$lista | ForEach-Object {$_ -replace ' \(\*\)$',''} | Sort-Object -Unique
    $vistos=@{}
    foreach ($linea in $paquetes) {
        if ($linea -notmatch '^([\w-]+) v(\S+) (.*)$' -or $linea.StartsWith('PULZEH ')) {continue}
        $nombre=$Matches[1]; $version=$Matches[2]; $licencia=$Matches[3]
        $dir=Get-ChildItem -Path "$carpeta\registry\src\*\$nombre-$version" -Directory | Select-Object -First 1
        [void]$salida.AppendLine("`n$nombre $version | $licencia | https://crates.io/crates/$nombre/$version")
        if (!$dir) {throw "Falta $nombre"}
        $avisos=Get-ChildItem -LiteralPath $dir.FullName -File -Recurse | Where-Object { $_.Name -match '^(LICENSE|LICENCE|NOTICE|COPYING|OFL)(\.|-|$)' }
        foreach ($f in $avisos){
            $hash=(Get-FileHash -LiteralPath $f.FullName).Hash
            if ($vistos[$hash]) {
                [void]$salida.AppendLine("Texto idéntico a $($vistos[$hash])")
            } else {
                $vistos[$hash]="$nombre $version / $($f.Name)"
                [void]$salida.AppendLine($vistos[$hash])
                [void]$salida.AppendLine([IO.File]::ReadAllText($f.FullName))
            }
        }
    }
    [IO.File]::WriteAllText("$PWD\target\LICENCIAS.txt",$salida.ToString())
} finally {Pop-Location}
