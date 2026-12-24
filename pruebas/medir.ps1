# Solo controla el proceso que arranca. No envía teclas ni cambia preferencias.
$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot 'cpu-sistema.ps1')
$raiz = Split-Path $PSScriptRoot -Parent
$prueba = Join-Path $raiz "target\medicion"
New-Item -ItemType Directory -Path $prueba -Force | Out-Null
$ejecutable = Join-Path $raiz "target\release\PULZEH.exe"
$datos=Join-Path $prueba ("muestras-"+(Get-Date -Format yyyyMMddHHmmss)+".csv")
$procesadores=[Environment]::ProcessorCount
$conf=[Diagnostics.ProcessStartInfo]::new()
$conf.FileName=$ejecutable
$conf.Arguments="--recorrido-prueba"
$conf.UseShellExecute=$false
$conf.EnvironmentVariables["LOCALAPPDATA"]=$prueba
$proceso=[Diagnostics.Process]::Start($conf)
$reloj=[Diagnostics.Stopwatch]::StartNew()
$anterior=0
$cpu=0
$null=[TiemposPulzeh]::Medir()
$proceso.WaitForInputIdle(10000) | Out-Null
while (!$proceso.HasExited -and $reloj.Elapsed.TotalSeconds -lt 330){
    Start-Sleep -Milliseconds 400
    $proceso.Refresh()
    if($proceso.HasExited){break}
    $t=$reloj.Elapsed.TotalSeconds
    $uso=$proceso.TotalProcessorTime.TotalSeconds
    $vista=if($t -lt 60){"Inicio"}elseif($t -lt 120){"Hardware"}elseif($t -lt 180){"Rendimiento"}elseif($t -lt 240){"Procesos"}elseif($t -lt 280){"Cambios"}else{"Minimizada"}
    $sistema=[TiemposPulzeh]::Medir()
    if($t -gt 3 -and $t -lt 330 -and ($t-$anterior) -lt 2){
        [pscustomobject]@{
           Vista=$vista
           Sistema=$sistema
           Tiempo=[math]::Round($t,2)
           CPU=[math]::Round(100*($uso-$cpu)/($t-$anterior)/$procesadores,3)
           Residente=[math]::Round($proceso.WorkingSet64/1e6,2)
           Privada=[math]::Round($proceso.PrivateMemorySize64/1e6,2)
           Hilos=$proceso.Threads.Count
           Handles=$proceso.HandleCount
        } | Export-Csv -LiteralPath $datos -Append
    }
    $anterior=$t
    $cpu=$uso
}
if(!$proceso.HasExited){$proceso.CloseMainWindow() | Out-Null}
Write-Output $datos
