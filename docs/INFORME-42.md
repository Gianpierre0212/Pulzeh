# PULZEH 4.2.0 · Resultados del 27 de diciembre de 2026

## Medición simultánea en Windows

Tres intervalos de 30 segundos, 93 lecturas de memoria y 90 intervalos de CPU por fila. Se midió el proceso exacto de PULZEH 4.2 y se excluyó la versión 3.1 ya abierta. En Microsoft PC Manager 3.23.7.0 se observaron MSPCManager, MSPCManagerCore y MSPCManagerService. El proceso principal ya está incluido en el total. Durante estas mediciones de consumo no se controló la vista de las ventanas. El impulso se ejecutó después, en otra prueba. Las cifras representan consumo observado, sin equivalencia de funciones.

| Programa | Residente media | Comprometida privada | CPU del equipo |
|---|---:|---:|---:|
| PULZEH 4.2.0 | 69,83 MB | 47,20 MB | 0,004 % |
| PC Manager, proceso principal | 171,79 MB | 106,72 MB | 0,020 % |
| PC Manager, tres procesos | 471,98 MB | 212,71 MB | 0,113 % |

Las sumas de memoria residente pueden incluir páginas compartidas más de una vez. Los bytes privados comprometidos no representan memoria física exclusiva.

## Memoria disponible del equipo en el banco aislado

Medianas de tres rondas por acción. Se alternó el orden de los controles, recortes de 4.1 y cierres de 4.2 sobre nueve auxiliares independientes. Se realizaron tres recortes adicionales con 4.2 en otra serie. Cada auxiliar tenía un bloque de 240 MB y unos 264 MB residentes al inicio. Se simuló el umbral de presión y se omitió la antigüedad mínima. Las operaciones y lecturas de Windows fueron reales.

| Acción | A 0,6 s | A 5 s |
|---|---:|---:|
| Sin ajuste | −6,19 MB | −25,19 MB |
| Recorte de 4.1 con el proceso abierto | −8,95 MB | +220,52 MB |
| Recorte de 4.2 con el proceso abierto | +147,74 MB | +245,06 MB |
| Cierre normal de 4.2 | +231,92 MB | +245,14 MB |

Las acciones tienen costes distintos. Cerrar una app interrumpe su trabajo. Un recorte permite mantenerla abierta y puede ralentizar la próxima activación. El cambio de memoria disponible también refleja otros procesos y no se puede atribuir por completo a PULZEH.

En otra prueba de 4.2 con dos auxiliares abiertos, el conjunto residente agregado pasó de 528,29 MB a 8,10 MB. La RAM disponible del equipo aumentó 109,78 MB. La doble intervención solo se ofrece previa confirmación y se revalida la presión antes de ambas operaciones.

## Boost en Microsoft PC Manager 3.23.7.0

Se verificó la firma de Microsoft y se activó Boost una única vez en la aplicación instalada. El panel marcó 78 % antes, 71 % al confirmar y 62 % unos segundos después. Indicó 0 KB de temporales liberados. No se habilitó Smart Boost ni se ejecutó limpieza profunda.

Se utilizó un auxiliar nuevo con el mismo bloque de 240 MB. Se tomaron 176 lecturas durante unos 39 segundos. Como referencia temporal se eligió la última observación previa al aumento sostenido de CPU de PC Manager y al descenso de su conjunto residente. Se usó el punto más cercano a cada intervalo. La precisión del instante de pulsación es aproximada.

| Momento aproximado | RAM disponible | Variación | Residente del auxiliar |
|---|---:|---:|---:|
| Antes, 16.204 ms del registro | 3,63 GB | 0 MB | 264,09 MB |
| +0,68 s | 3,97 GB | +338,15 MB | 264,09 MB |
| +5,03 s | 5,20 GB | +1,56 GB | 0 MB |
| +10,03 s | 6,17 GB | +2,54 GB | 0 MB |
| +19,91 s | 6,00 GB | +2,36 GB | 1,76 MB |

En ambos motores el auxiliar siguió vivo mientras Windows llegó a registrar 0 MB residentes. La mejora global observada tras Boost fue mayor. También disminuyó la memoria residente de la propia interfaz de Microsoft. PULZEH limitó su ajuste a un auxiliar en la comparación individual. Las cargas del resto del equipo cambiaron entre series. No hay una estimación fiable de la diferencia de velocidad entre los productos ni de cuánto durará el efecto.

En particular, los 9 MB previos se midieron con otra carga y a los 600 ms. No son una base válida para calcular cuántas veces mejoró el motor. La aparente ventaja del recorte individual 4.2 sobre 4.1 tampoco establece causalidad. La llamada de recorte individual se conserva.

## Otras pruebas

Se superaron 73 comprobaciones. La prioridad de CPU se recuperó al volver a la ventana y al quedar inactiva la carga. El resolver DNS confirmó la respuesta local y evitó consultas adicionales. Se simularon el error y la reparación de DNS. La aplicación extraída abrió en 462 ms en una ejecución y completó un ciclo de maximizar, restaurar, minimizar, restaurar y cerrar.

Defender no registró detecciones en la aplicación 4.2, la copia extraída ni los dos ZIP examinados. La edición es de evaluación y carece de firma digital. No hay garantía de ausencia de amenazas. Se mantiene la retirada de 3.3.
