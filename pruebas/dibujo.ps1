# Eventos sintéticos únicamente en el contexto egui de la ventana que se abre aquí.
param([string]$Ejecutable,[ValidateRange(1,5)][int]$Repeticiones=1)
$ErrorActionPreference='Stop'
$raiz=Split-Path $PSScriptRoot -Parent
if(!$Ejecutable){$Ejecutable=Join-Path $raiz 'target\release\PULZEH.exe'}
$carpeta=Join-Path $raiz 'target\medicion'
New-Item -ItemType Directory -Path $carpeta -Force | Out-Null
foreach($n in 1..$Repeticiones){
    foreach($modo in '--medir-dibujo','--medir-interaccion'){
        $psi=[Diagnostics.ProcessStartInfo]::new($Ejecutable)
        $psi.Arguments=$modo
        $psi.UseShellExecute=$false
        $psi.EnvironmentVariables['LOCALAPPDATA']=$carpeta
        $p=[Diagnostics.Process]::Start($psi)
        try {
            if(!$p.WaitForExit(90000)){[void]$p.CloseMainWindow(); throw "Ensayo sin terminar $modo"}
            if($p.ExitCode -ne 0){throw "Falló $modo"}
        }finally{$p.Dispose()}
    }
}
