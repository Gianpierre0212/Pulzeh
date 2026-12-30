# Símbolo vectorial en una retícula de 64 unidades. El ICO contiene PNG independientes.
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$raiz=Join-Path $PSScriptRoot '../assets'
$formas=@(
    @{tono='#5265F7'; puntos='2,47 23,8 43,8 22,47'},
    @{tono='#1CA9EC'; puntos='27,47 48,8 62,8 41,47'},
    @{tono='#8696FF'; puntos='2,52 38,52 35,58 5,58'}
)
$paths=($formas | ForEach-Object {'<polygon points="'+$_.puntos+'" fill="'+$_.tono+'"/>'}) -join ''
$svg='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">'+$paths+'</svg>'
Set-Content (Join-Path $raiz 'logos/simbolo.svg') $svg
foreach ($modo in 'claro','oscuro'){
    $tinta=if($modo -eq 'claro'){'#161A32'}else{'#F5F6FF'}
    $marca=$svg.Replace('64 64','270 64').Replace('</svg>','<text x="76" y="48" fill="'+$tinta+'" font-family="Segoe UI, sans-serif" font-size="43" font-weight="700" letter-spacing="2">PULZEH</text></svg>')
    Set-Content (Join-Path $raiz "logos/marca-$modo.svg") $marca
}
$tamanos=16,20,24,32,40,48,64,96,128,256
$bloques=@{}
foreach ($n in $tamanos){
    $bmp=[Drawing.Bitmap]::new($n,$n)
    $g=[Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode='AntiAlias'
    $g.ScaleTransform(($n/64),($n/64))
    foreach ($forma in $formas){
        $puntos=[Drawing.PointF[]]($forma.puntos.Split(' ') | ForEach-Object {
            $x,$y=$_.Split(',')
            [Drawing.PointF]::new([float]$x,[float]$y)
        })
        $pincel=[Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml($forma.tono))
        $g.FillPolygon($pincel,$puntos)
        $pincel.Dispose()
    }
    $g.Dispose()
    $flujo=[IO.MemoryStream]::new()
    $bmp.Save($flujo,[Drawing.Imaging.ImageFormat]::Png)
    $bloques[$n]=$flujo.ToArray()
    $flujo.Dispose()
    $bmp.Dispose()
}
[IO.File]::WriteAllBytes((Join-Path $raiz 'iconos/pulzeh_icono.png'),$bloques[256])
[IO.File]::WriteAllBytes((Join-Path $raiz 'logos/pulzeh_logo_interfaz.png'),$bloques[96])
[IO.File]::WriteAllBytes((Join-Path $raiz 'logos/pulzeh_logo.png'),$bloques[256])
$ico=[IO.BinaryWriter]::new([IO.File]::Create((Join-Path $raiz 'iconos/pulzeh.ico')))
try {
    $ico.Write([uint16]0)
    $ico.Write([uint16]1)
    $ico.Write([uint16]$tamanos.Count)
    $offset=6+16*$tamanos.Count
    foreach ($n in $tamanos) {
        $ico.Write([byte]($n%256))
        $ico.Write([byte]($n%256))
        $ico.Write([uint16]0)
        $ico.Write([uint16]1)
        $ico.Write([uint16]32)
        $ico.Write([int]$bloques[$n].Length)
        $ico.Write([int]$offset)
        $offset+=$bloques[$n].Length
    }
    foreach ($n in $tamanos){$ico.Write([byte[]]$bloques[$n])}
} finally {$ico.Dispose()}
