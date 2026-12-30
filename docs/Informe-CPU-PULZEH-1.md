# PULZEH 1 · CPU del equipo

29 de diciembre de 2026 · Windows x64 · 16 procesadores lógicos · Batería · Equilibrado

**Se descartan las dos variantes para publicación.** La preferencia de núcleo mantuvo los tiempos dentro de los umbrales pero no mostró un ahorro consistente. La alternativa HighQoS redujo el consumo observado a costa de mayor demora. No se pulsó Boost ni se instalaron optimizadores externos.

## Resultados frente al control

| Variante | Carga | Diferencia de CPU total | Pares favorables | Respuesta |
|---|---|---:|---:|---|
| Preferencia de núcleo | Filtros y lectores | +0,91 puntos | 1 de 4 | Dentro de los límites |
| Preferencia de núcleo | Solo filtros | −0,07 puntos | 0 de 2 | Dentro de los límites |
| HighQoS | Filtros y lectores | −1,80 puntos | 3 de 4 | Demora de 1,275 a 7,919 ms |
| HighQoS | Solo filtros | −1,30 puntos | 2 de 2 | Un par excedió el límite del lote, con 3,29 puntos |

Un valor negativo favorece a PULZEH. Se calcula el cambio posterior menos el anterior en X (Optimizar) y se resta el cambio de Y (control sin intervención). Un par se considera favorable si también hay descenso absoluto en X. Las diferencias pequeñas se deben interpretar con cautela. Son series cortas en una sola laptop, con actividad de fondo y sin prueba de significación estadística.

En la nueva serie, con lectores, la CPU pasó de 23,40 % a 23,51 % en X y de 23,84 % a 23,04 % en Y. El lote pasó de 517,65 a 516,76 ms y la demora de 1,356 a 1,267 ms en X. La mayor demora aislada fue de 71,18 ms antes de la intervención. En el control, la demora media pasó de 1,255 a 1,274 ms. El promedio de CPU incluyendo los ocho segundos de intervención fue menos favorable que el de la fase posterior por sí sola.

## Qué se comprobó

El banco ejecutó dos series de doce rondas alternadas. En cada ronda procesó 192 imágenes y 1.152 filtros con comprobación del contenido. En ocho rondas de cada serie también verificó 1.152 cambios por ronda. El contador de Windows cubre toda la laptop. Los procesos de prueba simulan carga de edición. El banco usa el controlador del botón con una lista restringida a procesos propios. No se modificaron aplicaciones personales en las comparaciones. La demora es la de detección de cambios del lector de prueba. No mide FPS ni la latencia de aplicaciones comerciales.

En la serie de núcleos se aplicaron siete preferencias en cinco de las seis rondas X. Windows confirmó las siete restauraciones. En X2 no había un destino apto. Ninguna preferencia siguió activa al terminar. Windows puede ignorar una sugerencia. Verificar una preferencia no demuestra que el hilo se haya ejecutado en ese núcleo.

En los pilotos individuales con lectores, limitar HighQoS a la ventana principal dio una demora posterior de 8,595 ms. Respetar explícitamente las solicitudes de temporizador dio 8,514 ms. Ejecutar el botón sin aplicar la política dio 1,246 ms. Estos pilotos sirven para diagnóstico y no se mezclan con las series alternadas. Windows denegó dos intentos de cambiar el modo de energía. No se registró tiempo en Mejor rendimiento. Se verificó Equilibrado. Las pruebas conservaron las protecciones de Windows.

Una observación aparte, de cuatro intervalos de seis segundos, encontró como máximo cerca de 0,06 % de CPU media por grupo de aplicaciones accesibles en reposo. Solo se contaron procesos con lecturas comparables, excluyendo el muestreador y los PID de 0 a 4. No representa la carga bajo uso intensivo ni incluye todos los componentes del sistema.

## Criterio y datos

Para los cuatro pares con lectores se exige una mediana favorable superior a un punto y tres pares favorables. También se exigen los dos pares sin lectores. El aumento relativo de duración por lote frente al control debe quedar dentro de dos puntos porcentuales en cada par. El aumento medio de demora respecto al control no puede exceder 0,5 ms por par. El coste de intervención se informa por separado.

Los CSV, protocolos y registros se conservan en Evidencia-CPU-PULZEH-1.zip. No contiene programas. El analizador pulzehUno/analizar_cpu.py recibe la carpeta de extracción, el prefijo Nucleo o Rapido y el número 16. Con --exigir devuelve error para ambas series. Las columnas de ajustes activos se muestrean y pueden omitir cambios breves. El registro de restauración contabiliza cada intervención. En las tablas de detalle, ΔCPU, ΔX, ΔY e incl. se expresan en puntos de CPU. Incl. incorpora los ocho segundos de acción. Lote expresa diferencias de cambios relativos en puntos porcentuales y demora está en milisegundos.

## Preferencia de núcleo · ensayo de desarrollo

~~~text
Con lectores
X  CPU 23.40 → 23.51 %, con intervención 23.96 %
   Lote 517.65 → 516.76 ms, CPU por filtro 21.891 → 21.216 ms
   Demora 1.356 → 1.267 ms, máxima 71.18 → 14.95 ms
   CPU ajena al banco 5.06 → 5.23 %, filtros 4608, cambios 4608
Y  CPU 23.84 → 23.04 %, con intervención 22.99 %
   Lote 515.48 → 514.10 ms, CPU por filtro 22.990 → 20.264 ms
   Demora 1.255 → 1.274 ms, máxima 10.98 → 17.73 ms
   CPU ajena al banco 5.46 → 5.02 %, filtros 4608, cambios 4608
Par    ΔX     ΔY    ΔCPU   incl.   lote    demora   estable  activos al muestrear
 1   -0.90  -0.12  -0.78  -0.80  -1.31   -0.074     sí        1
 2   -1.72  -2.94  +1.21  +2.58  -0.02   -0.132     sí        0
 3   +1.11  +1.76  -0.64  -0.01  +0.67   -0.057     sí        1
 4   +1.95  -1.90  +3.85  +3.87  +1.03   -0.168     sí        1
Diferencia media +0.909 puntos, mediana +0.284. Favorables 1 de 4.
Pares con fondo estable 4, diferencia media +0.909 puntos.
No cumple el criterio de CPU.
Dentro de los umbrales de tiempo.

Sin lectores
X  CPU 21.95 → 22.60 %, con intervención 22.75 %
   Lote 517.60 → 513.74 ms, CPU por filtro 22.786 → 22.363 ms
   CPU ajena al banco 6.11 → 6.94 %, filtros 2304, cambios 0
Y  CPU 21.62 → 22.35 %, con intervención 22.23 %
   Lote 514.51 → 512.04 ms, CPU por filtro 22.786 → 22.575 ms
   CPU ajena al banco 5.78 → 6.66 %, filtros 2304, cambios 0
Par    ΔX     ΔY    ΔCPU   incl.   lote    demora   estable  activos al muestrear
 5   +1.00  +1.00  +0.00  +0.37  -0.74   +0.000     sí        2
 6   +0.30  +0.45  -0.15  +0.02  +0.21   +0.000     sí        1
Diferencia media -0.074 puntos, mediana -0.074. Favorables 0 de 2.
Pares con fondo estable 2, diferencia media -0.074 puntos.
No cumple el criterio de CPU.
Dentro de los umbrales de tiempo.
~~~

## HighQoS · descartado

~~~text
Con lectores
X  CPU 24.81 → 23.28 %, con intervención 23.55 %
   Lote 532.49 → 533.93 ms, CPU por filtro 22.209 → 20.394 ms
   Demora 1.275 → 7.919 ms, máxima 9.43 → 46.49 ms
   CPU ajena al banco 6.05 → 6.74 %, filtros 4608, cambios 4608
Y  CPU 24.44 → 24.71 %, con intervención 24.92 %
   Lote 533.07 → 534.26 ms, CPU por filtro 21.460 → 22.144 ms
   Demora 1.344 → 1.241 ms, máxima 18.11 → 5.67 ms
   CPU ajena al banco 5.67 → 5.83 %, filtros 4608, cambios 4608
Par    ΔX     ΔY    ΔCPU   incl.   lote    demora   estable  activos al muestrear
 1   -1.69  -1.25  -0.45  -0.61  -0.97   +6.685     sí        4
 2   +0.02  +0.75  -0.73  -0.81  +0.69   +6.680     sí        4
 3   -3.31  -0.40  -2.91  -3.40  +1.27   +6.964     sí        4
 4   -1.12  +1.97  -3.09  -2.13  -0.77   +6.660     sí        4
Diferencia media -1.795 puntos, mediana -1.822. Favorables 3 de 4.
Pares con fondo estable 4, diferencia media -1.795 puntos.
Cumple el criterio de CPU.
Se superó al menos un umbral de tiempo.

Sin lectores
X  CPU 24.71 → 23.38 %, con intervención 23.42 %
   Lote 518.56 → 523.93 ms, CPU por filtro 22.624 → 22.347 ms
   CPU ajena al banco 8.95 → 7.39 %, filtros 2304, cambios 0
Y  CPU 23.44 → 23.41 %, con intervención 23.23 %
   Lote 536.95 → 535.58 ms, CPU por filtro 22.705 → 22.689 ms
   CPU ajena al banco 7.16 → 7.06 %, filtros 2304, cambios 0
Par    ΔX     ΔY    ΔCPU   incl.   lote    demora   estable  activos al muestrear
 5   -1.74  +0.07  -1.80  -1.92  +3.29   +0.000     no        3
 6   -0.92  -0.12  -0.80  -0.24  -0.61   +0.000     sí        3
Diferencia media -1.300 puntos, mediana -1.300. Favorables 2 de 2.
Pares con fondo estable 1, diferencia media -0.796 puntos.
Cumple el criterio de CPU.
Se superó al menos un umbral de tiempo.
~~~

## Comprobaciones de la compilación de desarrollo

Se superaron 190 pruebas, se generaron ocho vistas y Defender completó sus exámenes sin alertas. El ejecutable de desarrollo carece de firma digital. Estos resultados se limitan a los archivos analizados y no validan instaladores antiguos. En 30 segundos de reposo tras cinco segundos de arranque se observaron 22.73 MB residentes como máximo y 46.875 ms de CPU del proceso.

- SHA-256 del banco de núcleos — D32932AB907F3A3D7DE5BDC907CB686AD29CFE5B6F8E70CD7808912E263C911B
- SHA-256 de la compilación de desarrollo — 46B9085DEE946A54DB05BE655EB847820B4370BBED925D6553820B0714343398
