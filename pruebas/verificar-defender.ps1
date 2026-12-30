# Verifica la copia exacta que se va a probar. No inicia la aplicación.
param([Parameter(Mandatory)][string]$Archivo)
$ErrorActionPreference='Stop'
$ruta=(Get-Item -LiteralPath $Archivo -ErrorAction Stop).FullName
$raiz=Join-Path $env:ProgramData 'Microsoft\Windows Defender\Platform'
$candidatos=@(Get-ChildItem -LiteralPath $raiz -Directory | Where-Object {$_.Name -match '^\d+(\.\d+){3}-\d+$'} | Sort-Object {[version]($_.Name.Split('-')[0])} -Descending | ForEach-Object {Join-Path $_.FullName 'MpCmdRun.exe'})
$candidatos+=Join-Path $env:ProgramFiles 'Windows Defender\MpCmdRun.exe'
$mp=$candidatos | Where-Object {Test-Path -LiteralPath $_ -PathType Leaf} | Select-Object -First 1
if(!$mp){throw 'Falta Microsoft Defender'}
$firma=Get-AuthenticodeSignature -LiteralPath $mp
if($firma.Status -ne 'Valid' -or $firma.SignerCertificate.Subject -notlike '*O=Microsoft Corporation*'){throw 'No se verificó la firma de Defender'}
$inicio=Get-Date
$antes=(Get-FileHash -LiteralPath $ruta -Algorithm SHA256).Hash
& $mp -Scan -ScanType 3 -File $ruta
if($LASTEXITCODE -ne 0){throw "Examen sin completar ($LASTEXITCODE)"}
$despues=(Get-FileHash -LiteralPath $ruta -Algorithm SHA256).Hash
if($antes -ne $despues){throw 'Archivo modificado durante la verificación'}
$completo=$false
for($intento=0;$intento -lt 12;$intento++){
    Start-Sleep -Milliseconds 700
    $eventos=@(Get-WinEvent -FilterHashtable @{LogName='Microsoft-Windows-Windows Defender/Operational';Id=1000,1001,1002,1116,1117,1118,1119; StartTime=$inicio.AddSeconds(-1)} -ErrorAction SilentlyContinue)
    $sesion=@()
    $fines=@()
    foreach($ev in $eventos){
        $campos=@{}
        foreach($dato in ([xml]$ev.ToXml()).Event.EventData.Data){$campos[$dato.Name]=$dato.'#text'}
        if($ev.Id -ge 1116 -and "$($campos['Path'])".IndexOf($ruta,[StringComparison]::OrdinalIgnoreCase) -ge 0){throw 'Alerta en el registro de Defender'}
        if($ev.Id -eq 1000 -and "$($campos['Scan Resources'])".IndexOf($ruta,[StringComparison]::OrdinalIgnoreCase) -ge 0){$sesion+=$campos['Scan ID']}
        if($ev.Id -eq 1001){$fines+=$campos['Scan ID']}
    }
    foreach($id in $sesion){if($id -and $id -in $fines){$completo=$true}}
    if($completo){break}
}
if(!$completo){throw 'Sin inicio y final de examen verificables'}
"Defender completó el examen de $(Split-Path -Leaf $ruta) sin alertas registradas. SHA-256 $antes"
