# El modo de archivo se usa en entornos que restringen las tuberías de procesos.
function Leer-DatosCargo([string[]]$Parametros,[switch]$PorArchivo) {
    if(!$PorArchivo){
        $texto=& cargo @Parametros
        if($LASTEXITCODE){throw "Cargo terminó con código $LASTEXITCODE"}
        return $texto
    }
    $archivo=Join-Path (Split-Path $PSScriptRoot -Parent) ("target\cargo-"+[guid]::NewGuid().ToString('N')+".txt")
    try{
        $programa='import subprocess,sys; f=open(sys.argv[1],"xb"); subprocess.run(["cargo", *sys.argv[2:]],stdout=f,check=True); f.close()'
        $info=[Diagnostics.ProcessStartInfo]::new((Get-Command python.exe -CommandType Application | Select-Object -First 1).Source)
        $info.UseShellExecute=$false
        $info.CreateNoWindow=$true
        $info.WorkingDirectory=Split-Path $PSScriptRoot -Parent
        foreach($elemento in (@('-c',$programa,$archivo)+$Parametros)){ $info.ArgumentList.Add($elemento) }
        $trabajo=[Diagnostics.Process]::Start($info)
        try{ $trabajo.WaitForExit(); $codigo=$trabajo.ExitCode }finally{$trabajo.Dispose()}
        if($codigo){throw 'No se pudieron consultar los datos de Cargo'}
        Get-Content -LiteralPath $archivo -Encoding utf8
    }finally{
        if(Test-Path -LiteralPath $archivo -PathType Leaf){Remove-Item -LiteralPath $archivo}
    }
}
