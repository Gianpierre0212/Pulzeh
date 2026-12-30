# PULZEH · Qué cambió en la CPU de toda la laptop

28 de diciembre de 2026 · Windows x64 · AMD Ryzen 7 170 · 16 procesadores lógicos

**No se demostró que PULZEH reduzca la CPU total mejor que Microsoft PC Manager.** En la comparación directa, la CPU posterior de 1.0.2 fue menor que tras Boost, pero se mantuvo prácticamente igual a su propio valor inicial. El motor retiró el ajuste en las tres rondas. La revisión 1.0.3 que se entrega reduce el tiempo de espera para retirar un ajuste sin beneficio y evita aplicarlo otra vez durante diez minutos al mismo proceso.

## Comparación directa de 1.0.2

Se usó batería del 19 % al 15 % con el ahorro de Windows activo. Se pulsó Boost en la aplicación real de Microsoft tres veces. Cada vez se comprobaron 0 KB visibles antes de pulsar y la confirmación de impulso en pantalla. PULZEH ejecutó su botón Optimizar en una compilación instrumentada, limitada a tres aplicaciones auxiliares del banco para proteger las aplicaciones personales. La consulta de red usó un destino de referencia. Microsoft pudo actuar sobre el equipo completo.

| Tres rondas por opción | CPU previa | CPU posterior | Diferencia en puntos | Tiempo medio por lote antes y después | Cambio de CPU por filtro |
| --- | ---: | ---: | ---: | ---: | ---: |
| PULZEH 1.0.2 | 27,05 % | 27,09 % | +0,04 | 593,73 → 593,32 ms | +2,19 % |
| Microsoft PC Manager | 26,33 % | 29,64 % | +3,31 | 589,40 → 589,53 ms | +1,14 % |
| Sin intervención | 26,75 % | 27,61 % | +0,86 | 591,21 → 591,35 ms | −0,30 % |

Las medias dan el mismo peso a cada ronda. Los cambios relativos son la media de las variaciones porcentuales de las rondas. Los cálculos se hicieron antes del redondeo. P identifica Optimizar, M indica Boost y C identifica una fase sin intervención.

| Ronda | CPU previa | CPU posterior | Cambio en puntos | Lote antes y después | Ajustes de PULZEH al inicio y al final de la fase posterior |
| --- | ---: | ---: | ---: | ---: | ---: |
| P1 | 26,70 % | 26,09 % | -0,61 | 593,95 → 595,63 ms | 3 → 0 |
| M1 | 25,92 % | 29,32 % | 3,40 | 596,04 → 590,51 ms | 0 → 0 |
| C1 | 26,64 % | 29,82 % | 3,17 | 590,01 → 585,29 ms | 0 → 0 |
| M2 | 26,94 % | 29,49 % | 2,55 | 581,50 → 598,13 ms | 0 → 0 |
| C2 | 27,55 % | 26,48 % | -1,06 | 592,80 → 593,54 ms | 0 → 0 |
| P2 | 27,79 % | 27,66 % | -0,13 | 594,89 → 592,50 ms | 1 → 0 |
| C3 | 26,07 % | 26,54 % | 0,47 | 590,81 → 595,21 ms | 0 → 0 |
| P3 | 26,67 % | 27,53 % | 0,86 | 592,34 → 591,82 ms | 3 → 0 |
| M3 | 26,15 % | 30,12 % | 3,97 | 590,67 → 579,94 ms | 0 → 0 |

El protocolo exigía superar a Microsoft y al control en el cambio de CPU total de cada bloque, reducir el tiempo de CPU por filtro y mantener la duración media de los lotes dentro del margen fijado. PULZEH obtuvo el mejor cambio global en uno de tres bloques. Cumplió el criterio de duración, pero los auxiliares gastaron más CPU por tarea. Los tres abandonaron el modo eficiente antes de terminar cada ronda.

**Qué explica la diferencia con Boost.** El tiempo medio acumulado de CPU del resto del sistema, fuera del banco y sus auxiliares, subió de 23,10 a 31,41 segundos por fase con Microsoft. Esa diferencia de 8,31 segundos representa casi toda la subida de 8,45 segundos del equipo. Al tomar solo los ocho segundos finales de cada fase, el cambio de CPU global con Microsoft pasó de +3,31 a +0,28 puntos. La actividad transitoria influye mucho en este resultado. No se puede identificar la causa exacta con estos contadores.

## Comprobación de 1.0.3

La revisión retira la política al fallar la primera evaluación, en torno a los cuatro segundos, cuando antes podía esperar hasta ocho. Solo conserva el ajuste si observa una caída relativa mínima del 12 % y de al menos 1,5 puntos de un procesador lógico. Si detecta un aumento intenso o falta de mejora, evita reintentar durante diez minutos. La pausa se identifica por PID y hora de creación del proceso y solo dura dentro de la sesión. Volver a una app o cerrar PULZEH normalmente también inicia la restauración. Una aplicación en modo eficiente puede tardar más en completar tareas en segundo plano.

Se realizó una segunda serie, separada varias horas de la primera, con la misma carga programada. A indica Optimizar y B indica el control. No se volvió a pulsar Boost. No es válido atribuir las cifras de Microsoft de la primera serie a una comparación directa con la 1.0.3.

| Ronda | CPU previa | CPU posterior | Cambio en puntos | Lote antes y después | Ajustes de PULZEH al inicio y al final de la fase posterior |
| --- | ---: | ---: | ---: | ---: | ---: |
| A1 | 29,64 % | 24,58 % | -5,06 | 548,56 → 561,38 ms | 2 → 0 |
| B1 | 25,46 % | 26,02 % | 0,56 | 562,58 → 561,14 ms | 0 → 0 |
| B2 | 21,94 % | 27,50 % | 5,56 | 556,03 → 552,73 ms | 0 → 0 |
| A2 | 23,16 % | 27,41 % | 4,25 | 567,57 → 559,61 ms | 1 → 0 |

Windows indicó batería y ahorro activo durante toda la serie, con un nivel del 10 % al inicio y del 9 % al empezar la última ronda. Se completaron exactamente 64 imágenes de la carga principal y 384 filtros secundarios por fase en ambas series.

| Dos rondas por opción | CPU previa | CPU posterior | Cambio en puntos | CPU por filtro, antes y después | Tiempo por lote, antes y después |
| --- | ---: | ---: | ---: | ---: | ---: |
| PULZEH 1.0.3 | 26,40 % | 25,99 % | −0,41 | 22,30 → 21,71 ms | 558,07 → 560,50 ms |
| Sin intervención | 23,70 % | 26,76 % | +3,06 | 21,69 → 21,38 ms | 559,30 → 556,93 ms |

La CPU por filtro cayó un 2,62 % de media con la revisión y un 1,31 % sin intervenir. La duración media de los lotes aumentó un 0,47 % con el motor y se redujo un 0,42 % en el control. El valor absoluto de CPU por filtro después de Optimizar aún era mayor que en el control. La CPU global bajó en A1 y subió en A2. Si se consideran solo los ocho segundos finales de cada fase de PULZEH, el cambio global pasa de −0,41 a +1,16 puntos. Dos repeticiones con esta variabilidad no permiten afirmar una reducción sostenida.

La revisión descartó los ajustes en las dos rondas. En la segunda pulsación no quedó ningún proceso ajustado. El botón respondió en 1,267 y 1,254 segundos. La primera pulsación se realizó después de una espera programada de 14 segundos que no forma parte del tiempo de respuesta de PULZEH.

## Cómo leer los datos

- Cada fase de 16 segundos incluye 16 lotes de cuatro imágenes de 512 × 512, con 480 pasadas de suavizado por imagen. Se comprobó el resultado de los lotes y la suma de control de los auxiliares. Tres procesos con ventanas minimizadas realizan ocho filtros por segundo cada uno. Los tiempos por lote excluyen la espera hasta el siguiente segundo.
- Se midió el equipo con GetSystemTimes, los hilos principales con GetThreadTimes y los auxiliares con TotalProcessorTime. La CPU global incluye toda la actividad de Windows. En cada intervalo se restó una vez el tiempo inactivo al de kernel más usuario. Los segundos de CPU se suman entre 16 procesadores lógicos y pueden superar los segundos de reloj.
- Las fases posteriores arrancan entre 3,1 y 4,1 segundos después de detectar la acción. El banco usó el descenso de memoria residente de los auxiliares para sincronizarse con Boost. La medición no incluye todo el coste puntual del botón. La manipulación de la ventana de Microsoft, los procesos abiertos, el calentamiento y los cambios de memoria tras Boost pueden influir en la comparación.
- El código instrumentado sustituye la lista de ejecutables compatibles por sus propios auxiliares y permite observarlos sin esperar tres minutos. La versión de distribución conserva las restricciones de antigüedad, usuario, sesión, prioridad y visibilidad. Las pruebas se hicieron con trabajo real generado en la laptop. No miden juegos ni la PC de escritorio.
- En los CSV, corriente igual a 0 indica batería y ahorro igual a 1 indica el modo de ahorro activo. cpu_trabajo_ms forma parte de cpu_lotes_y_ui_ms. cpu_filtros_ms corresponde a los tres procesos secundarios. Los campos eficientes_inicio y eficientes_fin son lecturas aproximadas al comenzar y terminar cada lote. Los intervalos no son ensayos independientes.
- El archivo de fuentes contiene las dos revisiones y sus instrucciones de compilación. El ZIP de Windows incluye exclusivamente el ejecutable portable 1.0.3 y LEEME.txt.

Referencia de Microsoft sobre [contadores de CPU de Windows](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes).

## Entrega y verificación

La compilación 1.0.3 superó 152 pruebas del banco. La copia extraída del ZIP apareció en 281 ms y promedió 25,34 MB residentes durante 10 segundos en reposo. Esta medición pasiva sirve para comprobar la apertura y el consumo propio. Microsoft Defender no registró detecciones en los exámenes locales del ejecutable, de los ZIP y de la copia extraída. El programa no tiene firma digital. Estos exámenes no constituyen una garantía de seguridad ni una prueba en el segundo equipo.
