# Rechaza trazas cortadas. La etiqueta de cada fase se estima por tiempo desde el lanzamiento.
param([string]$Archivo)
$ErrorActionPreference='Stop'
if(!$Archivo){
    $carpeta=Join-Path (Split-Path $PSScriptRoot -Parent) 'target\medicion'
    $Archivo=(Get-ChildItem -LiteralPath $carpeta -Filter 'resistencia-*.csv' |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
}
if(!$Archivo){throw 'Ejecuta pruebas/medir.ps1 -Resistencia'}
$datos=@(Import-Csv -LiteralPath $Archivo)
if(!$datos.Count -or [double]$datos[0].Tiempo -gt 5 -or [double]$datos[-1].Tiempo -lt 899){
    throw 'Ensayo de resistencia incompleto. Se necesitan los 15 minutos.'
}
$anterior=$null
$ciclos=@{}
foreach($dato in $datos){
    $tiempo=[double]$dato.Tiempo
    if($null -ne $anterior -and ($tiempo -le $anterior -or $tiempo-$anterior -gt 2)){
        throw "Serie discontinua en $tiempo segundos."
    }
    $anterior=$tiempo
    if($tiempo -ge 900){continue}
    $n=[int][math]::Floor($tiempo/60)
    if(!$ciclos.ContainsKey($n)){$ciclos[$n]=[Collections.Generic.List[object]]::new()}
    $ciclos[$n].Add($dato)
}
function Media-CicloPulzeh($Filas,[string]$Campo){
    [Math]::Round(($Filas | Measure-Object -Property $Campo -Average).Average,3)
}
$resultados=foreach($i in 0..14){
    $filas=$ciclos[$i]
    foreach($fase in 'Inicio','Equipo','Nucleos','Unidades','Sensores','Rendimiento','Procesos','Optimizar','Espacio','Regreso'){
        if($fase -notin $filas.Vista){throw "Falta $fase en el minuto $($i+1)"}
    }
    $vuelta=@($filas|Where-Object Vista -eq 'Regreso')
    [pscustomobject]@{
        Minuto=$i+1
        Muestras=$filas.Count
        CPU_pct=Media-CicloPulzeh $filas 'CPU'
        MaxCPU_pct=($filas|Measure-Object CPU -Maximum).Maximum
        MaxResidente_MB=($filas|Measure-Object Residente -Maximum).Maximum
        MaxPrivada_MB=($filas|Measure-Object Privada -Maximum).Maximum
        MaxHilos=($filas|Measure-Object Hilos -Maximum).Maximum
        MaxHandles=($filas|Measure-Object Handles -Maximum).Maximum
        RegresoResidente_MB=Media-CicloPulzeh $vuelta 'Residente'
        RegresoPrivada_MB=Media-CicloPulzeh $vuelta 'Privada'
        RegresoHilos=Media-CicloPulzeh $vuelta 'Hilos'
        RegresoHandles=Media-CicloPulzeh $vuelta 'Handles'
    }
}
$resultados
