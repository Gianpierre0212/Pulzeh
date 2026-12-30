# Lee las muestras del proceso y marca recorridos incompletos. No abre la aplicación.
param([string]$Archivo)
$ErrorActionPreference = 'Stop'
if (!$Archivo) {
    $carpeta = Join-Path (Split-Path $PSScriptRoot -Parent) 'target\medicion'
    $Archivo = (Get-ChildItem -LiteralPath $carpeta -Filter 'muestras-*.csv' |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
}
if (!$Archivo -or !(Test-Path -LiteralPath $Archivo)) { throw 'Ejecuta primero pruebas\medir.ps1.' }
$datos = @(Import-Csv -LiteralPath $Archivo)
if (!$datos.Count) { throw 'No se encontraron muestras.' }
$primero = [double]$datos[0].Tiempo
$ultimo = [double]$datos[-1].Tiempo
if ($ultimo -lt 309 -or $ultimo -gt 330) { Write-Warning 'Recorrido incompleto.' }
$previo = 0.0
foreach ($fila in $datos) {
    $tiempo = [double]$fila.Tiempo
    if ($previo -gt 0 -and ($tiempo - $previo -gt 2 -or $tiempo -le $previo)) {
        Write-Warning "Muestreo interrumpido alrededor de $previo segundos."
        break
    }
    $previo = $tiempo
}
foreach ($fase in 'Inicio','Hardware','Rendimiento','Procesos','Cambios','Minimizada') {
    $filas = @($datos | Where-Object { $_.Vista -eq $fase })
    if (!$filas.Count) { Write-Warning "Falta la fase $fase"; continue }
    $valores = @($filas | ForEach-Object { [double]$_.CPU } | Sort-Object)
    $cpu = $valores | Measure-Object -Average -Maximum
    $total = @($filas | Where-Object { $null -ne $_.Sistema -and $_.Sistema -ne '' } | Measure-Object Sistema -Average -Maximum)
    $sistema = [double]($total[0].Average)
    $maxSistema = [double]($total[0].Maximum)
    [pscustomobject]@{
        Vista = $fase
        Muestras = $filas.Count
        CPU = [math]::Round($cpu.Average, 3)
        P95 = $valores[[math]::Ceiling($valores.Count * 0.95) - 1]
        MaxCPU = $cpu.Maximum
        SYS = [math]::Round($sistema, 3)
        MaxSYS = $maxSistema
        RAM_MB = [math]::Round(($filas | Measure-Object Residente -Average).Average, 2)
        Privada_MB = [math]::Round(($filas | Measure-Object Privada -Average).Average, 2)
        MaxResidente_MB = ($filas | Measure-Object Residente -Maximum).Maximum
        HilosMax = ($filas | Measure-Object Hilos -Maximum).Maximum
        HandlesMax = ($filas | Measure-Object Handles -Maximum).Maximum
    }
}
Write-Output "Archivo: $Archivo (primera muestra $primero s, última $ultimo s, $($datos.Count) filas)"
