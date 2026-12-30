# PULZEH 5.3.2 para Windows x64

28 de diciembre de 2026 · Edición portable · .NET Framework 4.8

## Qué se comprobó

La versión distribuida abrió desde un ZIP extraído en una ruta con espacios y acentos. La ventana apareció en 265 ms en un arranque. Se comprobó la identidad de los archivos del ZIP con sus originales. Microsoft Defender completó los análisis del ejecutable, de ambos ZIP y de la copia extraída sin alertas registradas. La compilación carece de firma digital. No se ha publicado externamente.

Se superaron 134 comprobaciones automatizadas. Se revisaron nueve vistas, el foco, la invalidación al cambiar el tamaño, la navegación y la función Optimizar. El recorrido de prueba llegó a 31,78 MB residentes en las muestras registradas. Se probaron mediante simulación la ausencia de batería, la laptop conectada, la desconexión y la fuente desconocida. Se usó una laptop física. Falta validar otra PC.

## CPU de PULZEH

Medianas de seis rondas por versión. Se alternó el orden de las versiones por pareja, con una ejecución de calentamiento por tarea antes de tomar tiempos. Las pruebas se compilaron con los motores y la interfaz de cada revisión. El tiempo de CPU se refiere al proceso de prueba y el tiempo transcurrido al reloj de pared.

| Trabajo por ronda | CPU 5.3.1 | CPU 5.3.2 | Reducción | Tiempo 5.3.1 | Tiempo 5.3.2 |
|---|---:|---:|---:|---:|---:|
| Tres búsquedas de duplicados | 187,50 ms | 109,38 ms | 41,7 % | 179,55 ms | 102,01 ms |
| 240 dibujos de Inicio | 726,56 ms | 78,13 ms | 89,2 % | 722,08 ms | 80,85 ms |

Cada búsqueda examinó los mismos 96 archivos sintéticos de 524 288 bytes, con 80 archivos únicos y ocho pares idénticos. Se exigieron ocho copias y cero omisiones. El ensayo de Inicio dibujó a 940 × 596, cambió el botón señalado en cada paso e invalidó el tamaño cada 12 pasos. Es una medición de trabajo repetido del panel. Los resultados dependen del tamaño de los archivos, de la reutilización del dibujo y del equipo. No permiten extrapolar el ahorro a la CPU total, a otras aplicaciones ni a los FPS.

## Consumo en reposo

Medición simultánea de 30 segundos, con 31 lecturas de memoria y 30 intervalos de CPU. Se usó la copia extraída y abierta de PULZEH 5.3.2, con cuatro segundos de estabilización. Se excluyeron otras versiones de PULZEH. Microsoft PC Manager 3.23.7.0 ya estaba iniciado. Se informa el proceso de interfaz por separado para distinguirlo de los servicios.

| Proceso o grupo | Memoria residente media | Memoria privada media | CPU media del equipo |
|---|---:|---:|---:|
| PULZEH 5.3.2 | 20,27 MB | 16,83 MB | 0,0032 % |
| Microsoft PC Manager, interfaz | 95,97 MB | 104,90 MB | 0,0332 % |
| Microsoft PC Manager, tres procesos incluida la interfaz | 360,79 MB | 210,91 MB | 0,1544 % |

La suma residente de varios procesos puede contar páginas compartidas más de una vez. Los porcentajes pequeños están sujetos a la resolución del contador. Esta medición compara el coste de tener abiertos los productos. No se ejecutó Boost en esta ronda ni se midió el rendimiento de una misma carga después de ambos botones.

## Límites de Optimizar

El botón mide tres intervalos de CPU y evita añadir trabajo con carga alta o sin una lectura válida. La limpieza y la búsqueda de duplicados moderan su propio ritmo. Se mantienen las prioridades de otras aplicaciones y el plan de energía. No se deshabilitan servicios. La limpieza permanente requiere una selección y confirmación aparte.

En la ejecución comprobada del botón se midió un 7 % inicial de CPU, se preparó la entrada DNS indicada y no se ajustó RAM. Preparar DNS no mide el ancho de banda ni garantiza menor latencia. Con uso de memoria sostenido del 85 % o más, se consideran solo auxiliares inactivos de aplicaciones compatibles minimizadas, con un máximo de 600 MB residentes en total. Puede haber una pausa al recuperar datos. La presión alta y las protecciones de batería se verificaron con pruebas de reglas, sin forzar al equipo hasta ese umbral.

La revisión automática del entorno bloqueó una conexión de telemetría de las herramientas de trabajo durante un intento previo. Se descartó la medición interrumpida. No se enviaron archivos a servicios de análisis externos.

## Identificadores SHA-256

~~~
5C5A43B503FE1F3308DDBA4CD4C74F20C410298E40893CA55B82FCD60452273F  PULZEH-5.3.2-Windows-x64.zip
5021022F5311BA46BDF35C3DFA41521747E920295A9DCEC616E0B14B12724945  PULZEH.exe
46EA92E193DA5A2602568D82FB38AF97B84B3F7E0711D009912A49B5A8DA7807  PULZEH-5.3.2-Fuentes.zip
~~~
