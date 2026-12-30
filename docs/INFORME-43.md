# PULZEH 4.3.0 · Pruebas de memoria

27 de diciembre de 2026 · Windows x64 · Edición de evaluación

## ¿Cuánta RAM quedó disponible?

Microsoft PC Manager consiguió el mayor aumento de RAM disponible en el equipo. A los diez segundos, la diferencia fue de unos 2,83 GB a su favor. Los seis procesos de prueba ocupaban juntos unos 607 MB al comenzar. Por tanto, el cambio global de Microsoft incluye actividad fuera del grupo observado. El ensayo no identifica qué otras aplicaciones contribuyeron al cambio.

| Misma carga de 480 MB | A los 5 s | A los 10 s | RAM residente del grupo al final |
|---|---:|---:|---:|
| Sin ajuste · 3 rondas | +8,42 MB | +73,92 MB | 606,97 MB |
| PULZEH 4.3 · 3 rondas | +446,89 MB | +521,73 MB | 0,06 MB |
| PC Manager · 1 ronda | +1,91 GB | +3,35 GB | 4,08 MB |

PULZEH ajustó los seis procesos en cada ronda activa. Ambos programas redujeron casi toda la memoria residente del grupo. La diferencia residual de unos 4 MB es pequeña y solo se hizo una ronda con Microsoft. No permite afirmar que un motor sea superior en ese grupo.

PC Manager mostró una caída del uso de RAM del 81 % al 59 % e informó de la eliminación de 1,2 MB de archivos temporales durante Boost. El impulso de RAM de PULZEH no borra archivos.

## Brave y Visual Studio Code

Con ambas ventanas minimizadas, PULZEH ajustó seis procesos de Brave y tres de VS Code. La RAM disponible aumentó 75,6 MB a los 0,6 s, 532,5 MB a los 5 s y 530 MB a los 10 s. Quedaron disponibles 3,82 GB. La suma residente de esos nueve procesos bajó de 1,28 GB a 32,6 MB. Se restauraron las dos ventanas sin cerrar aplicaciones.

Una observación con la compilación previa de 4.3 y los filtros normales. Se transcribieron las cifras redondeadas de la interfaz. La entrega final incorporó ajustes de presentación y avisos. En dos análisis previos no hubo aplicaciones aptas.

## Qué cuesta volver a usar la memoria

Cada prueba recorre una posición de cada página de los seis bloques tras la medición de diez segundos y repite el recorrido enseguida. Los tiempos incluyen comunicación y despacho de las ventanas de prueba. No predicen el tiempo que tardaría en abrirse una pestaña.

| 480 MB de datos | A los 5 s | A los 10 s | Primera lectura | Segunda lectura |
|---|---:|---:|---:|---:|
| Sin ajuste | +8,42 MB | +73,92 MB | 3,68 ms | 2,39 ms |
| PULZEH 4.3 | +446,89 MB | +521,73 MB | 96,72 ms | 2,51 ms |

| 2,76 GB de datos | A los 5 s | A los 10 s | Primera lectura | Segunda lectura |
|---|---:|---:|---:|---:|
| Sin ajuste | −5,01 MB | +6,28 MB | 11,96 ms | 12,91 ms |
| PULZEH 4.3 | +2,71 GB | +2,68 GB | 477,38 ms | 6,25 ms |

En la carga grande, PULZEH ajustó los seis procesos en las tres rondas. A los diez segundos, la ganancia osciló entre 2,65 y 2,72 GB. La primera lectura tardó unos 465 ms más que en el control al comparar medianas. Microsoft no se probó con esa carga. Esta cifra mide capacidad y no debe usarse para comparar productos.

## Cómo funciona el impulso

El usuario elige qué aplicaciones minimizadas ajustar. El motor revisa el proceso principal y sus hijos directos del mismo ejecutable, sin ventanas visibles en los hijos. Comprueba identidad, actividad de CPU, cambios en memoria y operaciones de entrada y salida. Antes del ajuste vuelve a validar la selección. La aplicación usa K32EmptyWorkingSet de Windows y mantiene los procesos abiertos.

La versión de escritorio exige al menos un 75 % de uso de RAM durante el análisis y al comenzar. Deja de ajustar si el uso baja del 65 %. El límite por operación es de 24 procesos y 4 GB residentes. Elige aplicaciones que vayas a dejar en segundo plano. La memoria puede volver a ocuparse. Evita seleccionar llamadas, reproducciones o tareas en curso.

## Cómo leer las mediciones

Los valores a 5 y 10 segundos son cambios de memoria física disponible de todo Windows respecto al inicio de cada ronda. Incluyen variaciones de fondo y no se les ha restado el control. La suma residente puede contar páginas compartidas varias veces. Se usan MB y GB decimales. Una mayor disponibilidad temporal por sí sola no demuestra una mejora de velocidad.

Para PULZEH se muestran medianas por columna de tres controles y tres impulsos por carga. El orden fue control, impulso, impulso, control, control, impulso. Cada ronda recreó dos procesos con ventana minimizada y dos hijos por ventana. En la serie normal se usaron 80 MB por proceso y una señal de presión simulada del 85 %. En la amplia se usaron 460 MB y presión real. El banco omitió la antigüedad mínima y limitó el ajuste a sus propios procesos. Las llamadas de Windows y todas las cifras de memoria fueron reales.

Para Microsoft se utilizó la misma carga normal en el mismo equipo. Se recogieron 155 muestras durante 39 segundos. Se estimó el inicio en la muestra de 12 784 ms, previa al salto de CPU de la interfaz y de memoria disponible. Se tomaron las muestras más cercanas, a 17 712 y 22 681 ms. El instante del clic es aproximado. La relectura de Microsoft se realizó unos 26 segundos después del impulso y queda fuera de la comparación de latencia.

Los CSV parciales documentan tres ensayos previos interrumpidos por margen insuficiente, medición incompleta o selección incompleta. Se conservan fuera de las medianas de las series completas. El primer impulso parcial dio +2,57 GB a los 10 s y 876,48 ms de relectura. En la serie amplia final, dos ajustes duraron más de 600 ms y sus primeras muestras se dejaron vacías. Las columnas de 5 y 10 s están completas.

## Verificación de la entrega

Se superaron 87 pruebas automatizadas. Se verificó el contenido del ZIP y se abrió una extracción nueva en 499 ms en una ejecución. Defender terminó los exámenes locales del ejecutable, su copia extraída y ambos paquetes de distribución sin registrar alertas. El ejecutable carece de firma digital. El examen corresponde a esta compilación y no resuelve la causa de la detección de 3.3, que permanece retirada.

SHA-256 de PULZEH.exe

58655F0E70B4D2A2A2F7E5C4B4C8615CCB89C735A7E59AC3874B37B019F85CB4
