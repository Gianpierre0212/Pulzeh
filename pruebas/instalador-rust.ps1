# MSI de Windows Installer para el usuario actual. No instala ni ejecuta acciones personalizadas.
$Version='1.1.0'
$ErrorActionPreference='Stop'
$raiz=Split-Path $PSScriptRoot -Parent
$dir=Join-Path $raiz 'target'
$ruta=Join-Path $dir "PULZEH-$Version-x64.msi"
$temporal=Join-Path $dir ('msi-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $temporal | Out-Null
$Ejecutable="$dir\llvm\release\PULZEH.exe"
if((Get-Item -LiteralPath $Ejecutable).VersionInfo.FileVersion -ne $Version){throw 'Versión inesperada'}
& "$PSScriptRoot\verificar-defender.ps1" -Archivo $Ejecutable
$origenes=@($Ejecutable,"$raiz\LEEME.txt","$dir\LICENCIAS.txt")
$ids='Programa','Guia','Licencias'
Push-Location $temporal
try{
    $ddf=@('.OPTION EXPLICIT','.Set CabinetNameTemplate=datos.cab','.Set DiskDirectoryTemplate=.','.Set CompressionType=MSZIP','.Set Cabinet=on','.Set Compress=on','.Set MaxDiskSize=0')
    for($n=0;$n -lt $ids.Count;$n++){
        Copy-Item -LiteralPath $origenes[$n] -Destination $ids[$n]
        $ddf+=$ids[$n]
    }
    $ddf | Set-Content -Encoding ascii datos.ddf
    & "$env:SystemRoot\System32\makecab.exe" /F datos.ddf
    if ($LASTEXITCODE -or !(Test-Path datos.cab)){throw 'Falló el gabinete MSI'}
    $motor=New-Object -ComObject WindowsInstaller.Installer
    $base=$motor.OpenDatabase("$temporal\instalador.msi",3)
    function Ejecutar-SentenciaMsi([string]$Sql){
        $consulta=$base.OpenView($Sql)
        try{$consulta.Execute()}finally{$consulta.Close()}
    }
    function Crear-TablaMsi([string]$Nombre,[string]$Columnas,[string]$Clave){
        $sql='CREATE TABLE `'+$Nombre+'` ('+$Columnas+' PRIMARY KEY `'+$Clave+'`)'
        Ejecutar-SentenciaMsi $sql
    }
    function Agregar-FilaMsi([string]$Tabla,[string]$Columnas,[string]$Valores){
        $campos='`'+$Columnas.Replace(',','`,`')+'`'
        Ejecutar-SentenciaMsi ('INSERT INTO `'+$Tabla+'` ('+$campos+') VALUES ('+$Valores+')')
    }
    function Agregar-RecursoMsi([string]$Tabla,[string]$Clave,[string]$Nombre,[string]$Archivo){
        $consulta=$base.OpenView('INSERT INTO `'+$Tabla+'` (`'+$Clave+'`,`Data`) VALUES (?,?)')
        $registro=$motor.CreateRecord(2)
        $registro.StringData(1)=$Nombre
        $registro.SetStream(2,$Archivo)
        $consulta.Execute($registro)
        $consulta.Close()
    }
    $resumen=$base.SummaryInformation(12)
    $resumen.Property(2)='Instalación de PULZEH'
    $resumen.Property(3)='PULZEH'
    $resumen.Property(4)='PULZEH'
    $resumen.Property(7)='x64;3082'
    $resumen.Property(9)=[guid]::NewGuid().ToString('B').ToUpperInvariant()
    $resumen.Property(14)=500
    $resumen.Property(15)=10
    $resumen.Property(18)='PULZEH'
    $resumen.Persist()
    Crear-TablaMsi Property '`Property` CHAR(72) NOT NULL, `Value` CHAR(0) NOT NULL LOCALIZABLE' Property
    $valores=@{ProductCode='{044C2202-3D71-4913-8816-F081387DDA92}';UpgradeCode='{DD6D4D9F-EF68-40C4-814F-938D45241CA9}';ProductName='PULZEH 1.1';Manufacturer='PULZEH';ProductLanguage='3082';ProductVersion=$Version;ARPPRODUCTICON='Pulzeh.ico';ARPNOMODIFY='1';INSTALLLEVEL='1';DefaultUIFont='Normal'}
    foreach($k in $valores.Keys){Agregar-FilaMsi Property 'Property,Value' "'$k','$($valores[$k])'"}
    Crear-TablaMsi Directory '`Directory` CHAR(72) NOT NULL, `Directory_Parent` CHAR(72), `DefaultDir` CHAR(255) NOT NULL LOCALIZABLE' Directory
    Agregar-FilaMsi Directory 'Directory,DefaultDir' "'TARGETDIR','SourceDir'"
    foreach($v in @("'LocalAppDataFolder','TARGETDIR','.'","'ProgramMenuFolder','TARGETDIR','.'","'DesktopFolder','TARGETDIR','.'","'INSTALLDIR','LocalAppDataFolder','PULZEH11'")){Agregar-FilaMsi Directory 'Directory,Directory_Parent,DefaultDir' $v}
    Crear-TablaMsi Component '`Component` CHAR(72) NOT NULL, `ComponentId` CHAR(38), `Directory_` CHAR(72) NOT NULL, `Attributes` SHORT NOT NULL, `Condition` CHAR(255), `KeyPath` CHAR(72)' Component
    Agregar-FilaMsi Component 'Component,ComponentId,Directory_,Attributes,KeyPath' "'Principal','{C25110F1-7ABD-4B60-93B4-735757D4E2FA}','INSTALLDIR',260,'Marca'"
    Crear-TablaMsi Registry '`Registry` CHAR(72) NOT NULL, `Root` SHORT NOT NULL, `Key` CHAR(255) NOT NULL LOCALIZABLE, `Name` CHAR(255) LOCALIZABLE, `Value` CHAR(0) LOCALIZABLE, `Component_` CHAR(72) NOT NULL' Registry
    Agregar-FilaMsi Registry 'Registry,Root,Key,Name,Value,Component_' "'Marca',1,'Software\Pulzeh\Instalacion11','Version','$Version','Principal'"
    Crear-TablaMsi Feature '`Feature` CHAR(38) NOT NULL, `Feature_Parent` CHAR(38), `Title` CHAR(64) LOCALIZABLE, `Description` CHAR(255) LOCALIZABLE, `Display` SHORT, `Level` SHORT NOT NULL, `Directory_` CHAR(72), `Attributes` SHORT NOT NULL' Feature
    Agregar-FilaMsi Feature 'Feature,Title,Display,Level,Directory_,Attributes' "'Pulzeh','PULZEH',1,1,'INSTALLDIR',0"
    Ejecutar-SentenciaMsi 'CREATE TABLE `FeatureComponents` (`Feature_` CHAR(38) NOT NULL, `Component_` CHAR(72) NOT NULL PRIMARY KEY `Feature_`,`Component_`)'
    Agregar-FilaMsi FeatureComponents 'Feature_,Component_' "'Pulzeh','Principal'"
    Crear-TablaMsi File '`File` CHAR(72) NOT NULL, `Component_` CHAR(72) NOT NULL, `FileName` CHAR(255) NOT NULL LOCALIZABLE, `FileSize` LONG NOT NULL, `Version` CHAR(72), `Language` CHAR(20), `Attributes` SHORT, `Sequence` SHORT NOT NULL' File
    for($n=0;$n -lt $ids.Count;$n++){
        $tam=(Get-Item -LiteralPath $origenes[$n]).Length
        $nombre=Split-Path $origenes[$n] -Leaf
        if ($nombre -eq 'LICENCIAS.txt'){$nombre='LICENCIA.TXT|LICENCIAS.txt'}
        Agregar-FilaMsi File 'File,Component_,FileName,FileSize,Attributes,Sequence' "'$($ids[$n])','Principal','$nombre',$tam,512,$($n+1)"
    }
    Crear-TablaMsi Media '`DiskId` SHORT NOT NULL, `LastSequence` LONG NOT NULL, `DiskPrompt` CHAR(64) LOCALIZABLE, `Cabinet` CHAR(255), `VolumeLabel` CHAR(32), `Source` CHAR(72)' DiskId
    Agregar-FilaMsi Media 'DiskId,LastSequence,Cabinet' "1,3,'#datos.cab'"
    Agregar-RecursoMsi _Streams Name datos.cab "$temporal\datos.cab"
    Crear-TablaMsi Icon '`Name` CHAR(72) NOT NULL, `Data` OBJECT NOT NULL' Name
    Agregar-RecursoMsi Icon Name Pulzeh.ico "$raiz\assets\iconos\pulzeh.ico"
    Crear-TablaMsi Shortcut '`Shortcut` CHAR(72) NOT NULL, `Directory_` CHAR(72) NOT NULL, `Name` CHAR(128) NOT NULL LOCALIZABLE, `Component_` CHAR(72) NOT NULL, `Target` CHAR(72) NOT NULL, `Arguments` CHAR(255), `Description` CHAR(255) LOCALIZABLE, `Hotkey` SHORT, `Icon_` CHAR(72), `IconIndex` SHORT, `ShowCmd` SHORT, `WkDir` CHAR(72)' Shortcut
    Agregar-FilaMsi Shortcut 'Shortcut,Directory_,Name,Component_,Target,WkDir' "'Acceso','ProgramMenuFolder','PULZEH11|PULZEH 1.1','Principal','[#Programa]','INSTALLDIR'"
    Agregar-FilaMsi Shortcut 'Shortcut,Directory_,Name,Component_,Target,WkDir' "'Escritorio','DesktopFolder','PULZEH11|PULZEH 1.1','Principal','[#Programa]','INSTALLDIR'"
    foreach($tabla in 'InstallExecuteSequence','InstallUISequence','AdminExecuteSequence','AdminUISequence'){
        Crear-TablaMsi $tabla '`Action` CHAR(72) NOT NULL, `Condition` CHAR(255), `Sequence` SHORT' Action
        $acciones=@{CostInitialize=800;FileCost=900;CostFinalize=1000}
        if($tabla -eq 'InstallExecuteSequence'){
            $acciones+=@{InstallValidate=1400;InstallInitialize=1500;ProcessComponents=1600;UnpublishFeatures=1800;RemoveRegistryValues=2600;RemoveShortcuts=3200;RemoveFiles=3500;RemoveFolders=3600;InstallFiles=4000;CreateShortcuts=4500;WriteRegistryValues=5000;RegisterUser=6000;RegisterProduct=6100;PublishFeatures=6300;PublishProduct=6400;InstallFinalize=6600}
        }elseif($tabla -eq 'AdminExecuteSequence'){
            $acciones+=@{InstallValidate=1400;InstallInitialize=1500;InstallAdminPackage=3900;InstallFiles=4000;InstallFinalize=6600}
        }else{$acciones+=@{ExecuteAction=1300}}
        foreach($accion in $acciones.Keys){Agregar-FilaMsi $tabla 'Action,Sequence' "'$accion',$($acciones[$accion])"}
    }
    Crear-TablaMsi TextStyle '`TextStyle` CHAR(72) NOT NULL, `FaceName` CHAR(32) NOT NULL, `Size` SHORT NOT NULL, `Color` LONG, `StyleBits` SHORT' TextStyle
    Agregar-FilaMsi TextStyle 'TextStyle,FaceName,Size,StyleBits' "'Normal','Segoe UI',9,0"
    Agregar-FilaMsi TextStyle 'TextStyle,FaceName,Size,StyleBits' "'Titulo','Segoe UI',16,1"
    Crear-TablaMsi Dialog '`Dialog` CHAR(72) NOT NULL, `HCentering` SHORT NOT NULL, `VCentering` SHORT NOT NULL, `Width` SHORT NOT NULL, `Height` SHORT NOT NULL, `Attributes` LONG, `Title` CHAR(128) LOCALIZABLE, `Control_First` CHAR(50) NOT NULL, `Control_Default` CHAR(50), `Control_Cancel` CHAR(50)' Dialog
    Agregar-FilaMsi Dialog 'Dialog,HCentering,VCentering,Width,Height,Attributes,Title,Control_First,Control_Default,Control_Cancel' "'Bienvenida',50,50,350,185,3,'PULZEH | $Version','Aceptar','Aceptar','Cancelar'"
    Ejecutar-SentenciaMsi 'CREATE TABLE `Control` (`Dialog_` CHAR(72) NOT NULL, `Control` CHAR(50) NOT NULL, `Type` CHAR(20) NOT NULL, `X` SHORT NOT NULL, `Y` SHORT NOT NULL, `Width` SHORT NOT NULL, `Height` SHORT NOT NULL, `Attributes` LONG, `Property` CHAR(50), `Text` CHAR(0) LOCALIZABLE, `Control_Next` CHAR(50), `Help` CHAR(50) LOCALIZABLE PRIMARY KEY `Dialog_`,`Control`)'
    foreach($dato in @("'Cabecera','Text',18,14,310,32,3,'{&Titulo}Instalar PULZEH $Version'","'Detalle','Text',18,55,310,72,3,'Asistente de rendimiento y limpieza para Windows. Se instalará solo para tu cuenta y creará accesos en el escritorio y en Inicio. Puedes quitarlo desde Aplicaciones instaladas. No se iniciará con Windows.'","'Linea','Line',0,134,350,1,3,''")){
        Agregar-FilaMsi Control 'Dialog_,Control,Type,X,Y,Width,Height,Attributes,Text' "'Bienvenida',$dato"
    }
    Agregar-FilaMsi Control 'Dialog_,Control,Type,X,Y,Width,Height,Attributes,Text,Control_Next' "'Bienvenida','Aceptar','PushButton',171,146,78,24,3,'Instalar','Cancelar'"
    Agregar-FilaMsi Control 'Dialog_,Control,Type,X,Y,Width,Height,Attributes,Text,Control_Next' "'Bienvenida','Cancelar','PushButton',255,146,78,24,3,'Cancelar','Aceptar'"
    Ejecutar-SentenciaMsi 'CREATE TABLE `ControlEvent` (`Dialog_` CHAR(72) NOT NULL, `Control_` CHAR(50) NOT NULL, `Event` CHAR(50) NOT NULL, `Argument` CHAR(255) NOT NULL, `Condition` CHAR(255), `Ordering` SHORT PRIMARY KEY `Dialog_`,`Control_`,`Event`,`Argument`,`Condition`)'
    foreach($boton in 'Aceptar','Cancelar'){
        $resultado=if($boton -eq 'Aceptar'){'Return'}else{'Exit'}
        Agregar-FilaMsi ControlEvent 'Dialog_,Control_,Event,Argument,Condition,Ordering' "'Bienvenida','$boton','EndDialog','$resultado','1',1"
    }
    Agregar-FilaMsi InstallUISequence 'Action,Condition,Sequence' "'Bienvenida','NOT Installed AND NOT REMOVE',1200"
    $base.Commit()
    $resumen=$null
    $base=$null
    [GC]::Collect()
    [GC]::WaitForPendingFinalizers()
    $lectura=$motor.OpenDatabase("$temporal\instalador.msi",0)
    $ver=$lectura.OpenView('SELECT `Data` FROM `_Streams` WHERE `Name`=''datos.cab''')
    $ver.Execute()
    $fila=$ver.Fetch()
    if($fila.DataSize(1) -ne (Get-Item datos.cab).Length){throw 'Gabinete no verificado'}
    # msiReadStreamBytes devuelve un carácter por byte. Se valida el gabinete real del MSI.
    $largo=$fila.DataSize(1)
    $flujo=[IO.File]::OpenWrite("$temporal\leido.cab")
    try {
        while($largo -gt 0){
            $datos=$fila.ReadStream(1,[Math]::Min([int]$largo,65536),1)
            if(!$datos.Length){throw 'El gabinete del paquete está truncado'}
            $bytes=[Text.Encoding]::Latin1.GetBytes($datos)
            $flujo.Write($bytes,0,$bytes.Length)
            $largo-=$datos.Length
        }
    }finally{$flujo.Dispose();$ver.Close()}
    if((Get-FileHash leido.cab).Hash -ne (Get-FileHash datos.cab).Hash){throw 'El gabinete incrustado ha cambiado'}
    New-Item -ItemType Directory comprobacion | Out-Null
    & "$env:SystemRoot\System32\expand.exe" leido.cab -F:* comprobacion
    for ($n=0;$n -lt $ids.Count;$n++){
        if ((Get-FileHash -LiteralPath "comprobacion\$($ids[$n])").Hash -ne (Get-FileHash -LiteralPath $origenes[$n]).Hash){throw 'Contenido MSI distinto del original'}
    }
    Copy-Item -LiteralPath "$temporal\instalador.msi" -Destination $ruta -Force
    "$((Get-FileHash $ruta).Hash)  $(Split-Path $ruta -Leaf)" | Set-Content -Encoding ascii "$ruta.sha256"
    & "$PSScriptRoot\verificar-defender.ps1" -Archivo $ruta
    Write-Output $ruta
}finally{Pop-Location}
