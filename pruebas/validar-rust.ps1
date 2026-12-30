# Extrae la imagen administrativa de nuestro paquete sin registrar el producto.
$Version='1.1.0'
$ErrorActionPreference='Stop'
$raiz=Split-Path $PSScriptRoot -Parent
$dir=Join-Path $raiz 'target'
$paquete=Join-Path $dir "PULZEH-$Version-x64.msi"
$destino=Join-Path $dir ('imagen-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $destino | Out-Null
$registro=Join-Path $destino 'administrativa.log'
$arg=@('/a',('"{0}"' -f $paquete),'/qn','/norestart',('TARGETDIR="{0}"' -f $destino),'/L*v',('"{0}"' -f $registro))
$proceso=Start-Process -FilePath "$env:SystemRoot\System32\msiexec.exe" -WindowStyle Hidden -ArgumentList $arg -Wait -PassThru
if($proceso.ExitCode -ne 0){throw "Error de extracción $($proceso.ExitCode) en $registro"}
foreach($fuente in @("$dir\llvm\release\PULZEH.exe","$raiz\LEEME.txt","$dir\LICENCIAS.txt")){
    $nombre=Split-Path $fuente -Leaf
    $copias=@(Get-ChildItem -LiteralPath $destino -Filter $nombre -File -Recurse)
    if($copias.Count -ne 1 -or (Get-FileHash -LiteralPath $fuente).Hash -ne (Get-FileHash -LiteralPath $copias[0].FullName).Hash){throw "Error al cotejar $nombre"}
    Write-Output "Comprobado $nombre"
}
Write-Output $registro
