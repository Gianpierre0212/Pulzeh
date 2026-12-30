# PULZEH 1.0.1 · CPU total frente a Microsoft PC Manager

28 de diciembre de 2026 · Windows x64 · Comparación local con batería

**El ensayo no demuestra una ventaja de PULZEH sobre Microsoft.** La media posterior fue 1,14 puntos menor con PULZEH y el tiempo medio de trabajo fue casi idéntico. Sin intervención, la CPU total también bajó 2,95 puntos. Los tres auxiliares que PULZEH podía ajustar consumieron ligeramente más tiempo de CPU en promedio tras Optimizar.

## Resultados observados

| Intervención | CPU previa | CPU posterior | Diferencia en puntos | Media por lote antes | Media por lote después |
| --- | ---: | ---: | ---: | ---: | ---: |
| PULZEH, 2 rondas | 28,44 % | 24,24 % | −4,20 | 547,75 ms | 539,44 ms |
| Microsoft, 2 rondas | 24,35 % | 25,38 % | +1,02 | 536,58 ms | 539,34 ms |
| Sin intervención, 1 ronda | 26,68 % | 23,73 % | −2,95 | 549,73 ms | 556,10 ms |

Los cálculos usan los valores sin redondear. El resultado de cada ronda permite ver cuánto cambia el equipo entre muestras. P significa Optimizar, M significa Boost y C indica control. La columna de procesos cuenta ajustes de PULZEH al comienzo de la fase posterior.

| Ronda | CPU previa % | CPU posterior % | Cambio en puntos | Mediana previa ms | Mediana posterior ms | Filtros antes / después | Procesos ajustados |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| P1 | 26,95 | 24,22 | -2,73 | 534,20 | 529,24 | 288 / 288 | 2 |
| M1 | 23,32 | 25,86 | 2,54 | 524,37 | 532,02 | 288 / 288 | 0 |
| M2 | 25,38 | 24,89 | -0,50 | 544,33 | 549,32 | 289 / 289 | 0 |
| P2 | 29,93 | 24,25 | -5,67 | 557,91 | 540,27 | 288 / 288 | 3 |
| C1 | 26,68 | 23,73 | -2,95 | 546,06 | 550,51 | 288 / 288 | 0 |

### De dónde procede la diferencia

Se sumaron los segundos de CPU de todos los procesadores lógicos ocupados en cada intervalo de 12 segundos. Estos tiempos pueden superar 12 segundos de reloj.

| Tiempo de CPU por fase, media de dos rondas | PULZEH antes | PULZEH después | Microsoft antes | Microsoft después |
| --- | ---: | ---: | ---: | ---: |
| Equipo completo | 54,62 s | 46,59 s | 46,81 s | 48,75 s |
| Carga principal e interfaz de prueba | 24,63 s | 24,58 s | 24,32 s | 24,33 s |
| Tres auxiliares minimizados | 5,44 s | 5,56 s | 5,58 s | 5,37 s |
| Resto del sistema por diferencia | 24,55 s | 16,45 s | 16,91 s | 19,05 s |

Prácticamente toda la caída de CPU tras Optimizar se observa fuera de los procesos medidos directamente. Los contadores de proceso y de sistema se leen por separado y tienen resolución limitada. No se puede atribuir la diferencia a una aplicación concreta. La carga adicional de filtros fue de 288 a 289 tareas por fase. El cambio de tiempo de CPU de esos auxiliares con PULZEH fue de +2,3 %. No hay evidencia de que el motor reduzca por sí mismo el tiempo de CPU necesario para realizar estas operaciones.

En P1 el motor pasó de dos ajustes activos al empezar la medición posterior a cero al final. En P2 mantuvo tres hasta la restauración explícita. Los resultados incluyen ambas rondas completas. En M1 el uso de memoria bajó de alrededor del 69 % al 55 %. Las siguientes rondas partieron de un estado distinto. La batería pasó del 23 % al 21 % durante las cinco rondas y alcanzó el 20 % antes de poder empezar otro par. Se detuvo la carga para preservar el margen.

## Cambios en el motor

La versión 1.0.1 procesa primero las aplicaciones minimizadas compatibles con mayor carga estable y comprueba hasta cuatro ajustes simultáneos. Cada seis segundos vuelve a medir el proceso que ajustó. Solicita la restauración si la carga supera la referencia en más de un 25 % y más de dos puntos de un procesador lógico, o si cae por debajo del 1 %. Continúan las comprobaciones rápidas de ventana, prioridad, actividad intensa y transferencias de archivos. El modo eficiente puede alargar trabajos en segundo plano.

## Método y límites

Se midió en una laptop con Windows x64, 16 procesadores lógicos y alimentación por batería. Los dos programas permanecieron abiertos. El orden de los dos primeros pares fue PULZEH, Microsoft, Microsoft, PULZEH. Se midió la máquina completa con GetSystemTimes. Se restó el tiempo inactivo una sola vez porque Windows lo incluye en el tiempo del kernel. En cada fase se promediaron 12 intervalos de aproximadamente un segundo.

Se procesaron cuatro imágenes de 512 × 512 en paralelo cada segundo, con 480 pasadas de suavizado por imagen. Cada fase completó 48 imágenes y devolvió el control numérico 1 274 900 en los doce lotes. Tres procesos adicionales con ventanas minimizadas filtraron imágenes a una cadencia de ocho por segundo cada uno. El recuento de filtros puede variar ligeramente al cruzar los límites de medición. El tiempo por lote se mide desde el inicio hasta la terminación de los cuatro trabajos, sin la pausa entre lotes.

PULZEH utilizó la compilación instrumentada con el controlador de Optimizar de la 1.0.1. Para aislar la prueba se admitieron solo los auxiliares del banco, sin exigir tres minutos de antigüedad ni una ventana en primer plano cuando el escritorio no la identificaba. Se usó un único destino DNS de referencia. Ninguna aplicación personal fue candidata de PULZEH. La edición distribuida aplica sus verificaciones normales. Microsoft actuó sobre el equipo completo.

Cada Boost se inició en la interfaz de Microsoft con 0 KB visibles en temporales. Se verificó visualmente Performance boosted y se usó la caída de memoria residente de los tres auxiliares para marcar la intervención. El banco esperó 12 segundos tras la acción para medir de nuevo. Los intervalos excluyen el coste puntual de activar cada optimizador. El tiempo de espera anterior al impulso dependió del manejo de la ventana de Microsoft.

Las diferencias de actividad de Windows, el calentamiento, la memoria liberada por Boost, la batería y los procesos abiertos pueden cambiar las mediciones. No se restauró una imagen del sistema entre pruebas. La igualdad se refiere a la carga programada, no al estado exacto de toda la máquina.

Referencia de contadores de CPU en [Microsoft Learn](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes).

## Comprobaciones y archivos

Se superaron 145 pruebas del banco. Los ensayos de CPU y el ejecutable de distribución se compilaron por separado. Microsoft Defender completó los análisis del ejecutable, de los dos ZIP y de la copia extraída sin alertas registradas. El ejecutable carece de firma digital. La revisión automática del entorno bloqueó una conexión de telemetría de una herramienta externa durante la espera de la primera pareja. El banco de medición independiente terminó con todos sus intervalos y controles.

CPU-101.csv conserva los 120 intervalos. La columna cpu_total_pct expresa uso total, cpu_total_ms acumula tiempo ocupado en todos los procesadores, cpu_lotes_y_ui_ms incluye la carga principal y la interfaz de ensayo y cpu_filtros_ms cubre los tres auxiliares. La columna corriente vale 0 cuando funciona con batería. La columna eficientes_inicio_fase indica el estado al principio de los 12 segundos, no un recuento actualizado en cada segundo. El ZIP de fuentes incluye el código del ensayo y las instrucciones de uso.
