# Controla solo la ventana visible del proceso recién lanzado.
param([string]$Ejecutable,[ValidateRange(1,10)][int]$Repeticiones=1,[string]$Registro)
$ErrorActionPreference='Stop'
$raiz=Split-Path $PSScriptRoot -Parent
if(!$Ejecutable){$Ejecutable="$raiz/target/release/PULZEH.exe"}
if(-not ("EnumWin" -as [type])){
Add-Type @"
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public class EnumWin {
  [DllImport("psapi.dll",SetLastError=true)]
  private static extern bool QueryWorkingSet(IntPtr hProcess,[Out] UIntPtr[] info,uint size);
  // Conteo PSAPI de páginas residentes. No se leen contenidos ni se modifica la memoria.
  public static double[] Paginas(IntPtr process) {
      int capacity=16384;
      for (int intento=0; intento<4; ++intento) {
          var datos=new UIntPtr[capacity];
          if(!QueryWorkingSet(process,datos,(uint)(IntPtr.Size*capacity))){
              int error=Marshal.GetLastWin32Error();
              if(error!=24) throw new System.ComponentModel.Win32Exception(error);
              capacity=checked((int)datos[0].ToUInt64()+1024);
              if(capacity>1048576)throw new InvalidOperationException("Demasiadas páginas");
              continue;
          }
          int n=checked((int)datos[0].ToUInt64());
          if(n>=capacity)throw new InvalidOperationException("Conjunto incompleto");
          int propias=0,compartidas=0;
          for(int i=1;i<=n;++i){
              ulong bits=datos[i].ToUInt64();
              if((bits & 256UL)==0)propias++;
              else if(((bits>>5)&7UL)>1)compartidas++;
          }
          double mb=Environment.SystemPageSize/1e6;
          return new double[]{propias*mb,compartidas*mb,(n-propias-compartidas)*mb};
      }
      throw new InvalidOperationException("Memoria variable, no se obtuvo una lectura completa");
  }

  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr h,int modo);
  [DllImport("user32.dll",SetLastError=true)] private static extern bool PostMessageW(IntPtr h,uint msg,IntPtr w,IntPtr l);
  public static bool Cerrar(IntPtr h, uint esperado){
      uint pid;
      return h!=IntPtr.Zero && GetWindowThreadProcessId(h,out pid)!=0 &&
             pid==esperado && PostMessageW(h,0x0010,IntPtr.Zero,IntPtr.Zero);
  }
  public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lParam);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT r);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int n);
  public static List<string> List(uint target) {
    var res = new List<string>();
    EnumWindows((h, l) => {
      uint pid; GetWindowThreadProcessId(h, out pid);
      if (pid == target) {
        var sb = new StringBuilder(256); GetWindowText(h, sb, 256);
        RECT r; GetWindowRect(h, out r);
        res.Add(h + " vis=" + IsWindowVisible(h) + " rect=" + r.Left + "," + r.Top + "," + r.Right + "," + r.Bottom + " title=" + sb);
      }
      return true;
    }, IntPtr.Zero);
    return res;
  }
}
"@
}
if($Registro -and (Test-Path -LiteralPath $Registro)){throw 'El archivo de medición ya existe'}
New-Item -ItemType Directory -Path "$raiz/target/medicion" -Force | Out-Null
foreach($repeticion in 1..$Repeticiones){
$psi=[Diagnostics.ProcessStartInfo]::new($Ejecutable)
$psi.UseShellExecute=$false
$psi.EnvironmentVariables["LOCALAPPDATA"]="$raiz/target/medicion"
$reloj=[Diagnostics.Stopwatch]::StartNew()
$h=[IntPtr]::Zero
$p=[Diagnostics.Process]::Start($psi)
try{
    do{
        Start-Sleep -Milliseconds 20
        $ventana=[EnumWin]::List($p.Id) | Where-Object {$_ -like '*vis=True*title=PULZEH*'} | Select-Object -First 1
    }while (!$ventana -and !$p.HasExited -and $reloj.ElapsedMilliseconds -lt 8000)
    if(!$ventana){throw 'Sin ventana visible de la prueba'}
    $h=[IntPtr]::new([long]$ventana.Split(' ')[0])
    $apertura=$reloj.ElapsedMilliseconds
    Write-Output "Ventana visible a los $apertura ms"
    foreach($modo in -1,3,9,6,9){
        $actual=[uint32]0
        $null=[EnumWin]::GetWindowThreadProcessId($h,[ref]$actual)
        if ($actual -ne $p.Id -or $p.HasExited){throw "La ventana se cerró"}
        if($modo -gt 0){$null=[EnumWin]::ShowWindowAsync($h,$modo)}
        Start-Sleep -Milliseconds 950
        if($p.HasExited -or [EnumWin]::IsIconic($h) -ne ($modo -eq 6) -or [EnumWin]::IsZoomed($h) -ne ($modo -eq 3)){throw "Estado inesperado $modo"}
        $p.Refresh()
        $cpu=$p.TotalProcessorTime.TotalSeconds
        $t=$reloj.Elapsed.TotalSeconds
        if($modo -eq -1 -or $modo -eq 6){Start-Sleep -Seconds 12}else{Start-Sleep -Seconds 2}
        $p.Refresh()
        $uso=100*($p.TotalProcessorTime.TotalSeconds-$cpu)/($reloj.Elapsed.TotalSeconds-$t)/[Environment]::ProcessorCount
        $paginas=[EnumWin]::Paginas($p.Handle)
        if($Registro){
            [pscustomobject]@{
                Serie=$repeticion
                Apertura_ms=$apertura
                Modo=$modo
                CPU=[Math]::Round($uso,3)
                Residente_MB=[Math]::Round($p.WorkingSet64/1e6,3)
                Privada_MB=[Math]::Round($p.PrivateMemorySize64/1e6,3)
                ResidentePrivada_MB=[Math]::Round($paginas[0],3)
                ResidenteCompartida_MB=[Math]::Round($paginas[1],3)
                CompartibleSinCompartir_MB=[Math]::Round($paginas[2],3)
                Hilos=$p.Threads.Count
                Handles=$p.HandleCount
            } | Export-Csv -LiteralPath $Registro -Append
        }
        Write-Output ("Modo {0} | CPU {1:N3}% | {2:N2} MB residentes | {3:N2} MB privados | {4} hilos | {5} handles" -f $modo,$uso,($p.WorkingSet64/1e6),($p.PrivateMemorySize64/1e6),$p.Threads.Count,$p.HandleCount)
    }
}finally{
    if(!$p.HasExited){
        if(![EnumWin]::Cerrar($h,$p.Id)){$null=$p.CloseMainWindow()}
        if(!$p.WaitForExit(8000)){throw "El proceso de prueba no respondió al cierre"}
    }
}
    if($p.ExitCode -ne 0){throw "El proceso salió con código $($p.ExitCode)"}
    $p.Dispose()
}
