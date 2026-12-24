# Kernel incluye el tiempo inactivo.
if (!('TiemposPulzeh' -as [type])) {
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class TiemposPulzeh {
    [DllImport("kernel32.dll")]
    private static extern bool GetSystemTimes(out long idle, out long kernel, out long user);
    private static long anterior, reposo;
    public static double? Medir() {
        long i, k, u;
        if (!GetSystemTimes(out i, out k, out u)) return null;
        long total = k+u, dt=total-anterior, di=i-reposo;
        bool valido = anterior!=0 && dt>0 && di>=0 && di<=dt;
        anterior=total;
        reposo=i;
        if (!valido) return null;
        return Math.Round(100.0*(dt-di)/dt,3);
    }
}
"@
}
