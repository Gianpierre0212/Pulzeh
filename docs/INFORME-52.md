# PULZEH 5.2.0 · Rendimiento medido

27 y 28 de diciembre de 2026 · Windows x64 · Edición de evaluación

## Qué muestran las pruebas

PULZEH 5.2 superó la referencia histórica de 3,35 GB en dos de tres rondas de Profundo. La mediana fue de +3,45 GB disponibles a los diez segundos. Microsoft Boost registró +3,83 GB en una ejecución. La carga fue idéntica, pero el estado de Windows varió y el inicio de Boost se estimó por muestreo. Esta prueba no demuestra una victoria de PULZEH.

## RAM disponible y respuesta

| Modo | Rondas | Uso inicial | Disponible a 10 s | Reducción residente | Pulso | 1.ª lectura | 2.ª lectura |
|---|---:|---:|---:|---:|---:|---:|---:|
| Sin ajuste | 3 | 74 % | +24,53 MB | 0,00 MB | 0,99 ms | 18,06 ms | 13,08 ms |
| PULZEH Inteligente | 3 | 74 % | −3,94 MB | 0,00 MB | 0,61 ms | 16,25 ms | 13,18 ms |
| PULZEH Profundo | 3 | 75 % | +3,45 GB | +3,58 GB | 1,12 ms | 597,59 ms | 12,22 ms |
| Microsoft Boost | 1 | 74 % | +3,83 GB | +3,57 GB | 1,41 ms | 541,29 ms | 7,05 ms |

Seis procesos con 575 MB de datos cada uno sumaron 3,45 GB. El conjunto residente inicial incluyó además el código y las bibliotecas y rondó 3,58 GB en todas las rondas. La diferencia entre ambas cifras no representa datos adicionales recuperados.

- Profundo. Con un 76 % y un 75 % de RAM en uso, ajustó los seis procesos y ganó 3,46 y 3,45 GB disponibles. Con un 74 % omitió el ajuste y Windows varió +15,97 MB. La primera relectura en las dos rondas activas tardó 597,59 y 597,95 ms. La mediana del control fue de 18,06 ms.
- Inteligente. Mantuvo los seis procesos intactos en las tres rondas. Al 76 % de uso su límite era de 512 MB, menor que el tamaño de cada auxiliar. Las otras dos rondas quedaron por debajo del umbral de activación del 75 %. Las pequeñas variaciones globales no se atribuyen al motor.
- Microsoft. Se pulsó Boost una sola vez y la interfaz informó que liberó 111 KB temporales. El banco registró un 74 % de RAM al preparar la carga y la interfaz mostró un 75 % antes del clic. En la ronda de Profundo que también empezó al 74 %, PULZEH no intervino. El observador de Microsoft admite el 74 % para registrar esta situación. Los dos intentos previos de preparar el observador se detuvieron sin pulsar Boost.

El inicio de Boost es aproximado. El banco eligió la última muestra anterior a una caída de al menos 200 MB residentes en los auxiliares. Entre 12,899 y 22,965 s de la traza, la disponibilidad de Windows pasó de 4,72 a 8,55 GB. El primer aumento global comenzó antes. Si se toma como referencia 12,169 s, justo antes del primer salto global de más de 50 MB entre muestras, a los 22,172 s el aumento es de 3,67 GB. Ambas cifras provienen de la misma ejecución. Las columnas de uso inicial y de variación de memoria se tomaron en momentos distintos. Para PULZEH se usó el inicio del ajuste registrado dentro del motor.

Los dos motores redujeron casi todo el conjunto residente en las rondas activas. Los datos volvieron a leerse correctamente. Una ventana que contesta en uno o dos milisegundos todavía puede tardar más de medio segundo en recuperar sus páginas. No se cumplió el objetivo de superar a Microsoft sin penalizar esa primera lectura.

La cifra de referencia de 3,35 GB procede de una prueba anterior con otra carga. La columna de memoria disponible mide el cambio global de Windows y recoge también actividad ajena a los seis procesos. La reducción residente suma el cambio de los seis procesos y puede contar páginas compartidas varias veces. Las dos columnas no se suman. Todas las unidades de capacidad usan GB y MB decimales.

El pulso mide el tiempo que tardaron las dos ventanas de prueba en responder a una petición breve. Luego cada proceso comprueba una posición por página, dos veces. La primera lectura indica cuánto puede costar volver a tocar los datos. Las cifras incluyen los mensajes entre procesos. El comportamiento de otras aplicaciones puede variar.

## Ensayo adicional de 1,80 GB

| Modo | Rondas | Uso inicial | Disponible a 10 s | Reducción residente | Pulso | 1.ª lectura | 2.ª lectura |
|---|---:|---:|---:|---:|---:|---:|---:|
| Sin ajuste | 3 | 81 % | +23,97 MB | 0,00 MB | 3,56 ms | 19,60 ms | 6,75 ms |
| PULZEH Inteligente | 3 | 81 % | +570,56 MB | +636,56 MB | 0,69 ms | 136,44 ms | 6,28 ms |
| PULZEH Profundo | 3 | 81 % | +1,78 GB | +1,93 GB | 1,51 ms | 290,81 ms | 5,84 ms |

Cada proceso contenía 300 MB de datos. En una ronda Inteligente el motor omitió el ajuste. Ese resultado forma parte de la mediana. En esta carga el modo Profundo recuperó más RAM a costa de una primera lectura más lenta. Para apps que vas a usar enseguida, déjalas desmarcadas.

## Consumo en reposo

| Producto | Residente media | Privada comprometida | CPU media |
|---|---:|---:|---:|
| PULZEH 5.2 | 19,46 MB | 16,74 MB | 0,0047 % |
| PC Manager · interfaz | 120,56 MB | 105,84 MB | 0,0049 % |
| PC Manager · total | 388,28 MB | 213,92 MB | 0,0840 % |

Se tomaron 61 muestras simultáneas y 60 intervalos de CPU durante un minuto. El total de PC Manager incluye su interfaz y dos procesos de servicio. Para PULZEH se midió únicamente la copia 5.2 recién extraída. El máximo registrado al recorrer diez vistas de la compilación instrumentada fue de 32,73 MB. Es un máximo muestreado, no un límite de consumo. Las dos aperturas de la copia extraída tardaron 297 y 71 ms con métodos de detección de ventana diferentes.

## CPU, conexión y archivos

- CPU. Dos auxiliares compitieron en un mismo procesador lógico. Windows confirmó la reducción de prioridad. Al detectar poco avance, PULZEH restauró la prioridad a los 764 ms. Se verificó también la restauración al volver a la ventana. Esta prueba no estima el rendimiento de juegos.
- Internet. La consulta de chatgpt.com tardó 7,40 ms y la lectura posterior de caché 0,53 ms. En el ensayo de ping hubo 8 respuestas de 8, con 6,25 ms de media y 2,57 ms de variación. Son lecturas puntuales. El diagnóstico separa bajada y subida y admite destinos solo IPv6. No se vació la caché DNS del equipo ni se probó un aumento del ancho de banda.
- Limpieza. Se analizaron 512 temporales de laboratorio en 61 ms y se eliminaron en 332 ms. Se recuperaron 16.777.216 bytes y se conservó el archivo de control. Se probaron filtros para GitHub Desktop, Signal y VSCodium, exclusión de apps abiertas y verificación de duplicados. La limpieza de PULZEH se limitó a los archivos de prueba.
- Energía y arranque. Se consultó el plan real del equipo y se ensayó la restauración en una simulación. La lectura parcial del arranque detectó tres entradas.

## Fluidez de la interfaz

| Ronda | Intervalos | FPS de dibujo | P95 | Más de 33 ms |
|---|---:|---:|---:|---:|
| Ronda 1 | 599 | 60,0 | 17,6 ms | 0 |
| Ronda 2 | 598 | 59,9 | 17,5 ms | 1 |

La animación mide el dibujo de PULZEH mediante GDI. No representa FPS en juegos. La revisión automática bloqueó una conexión a dc.services.visualstudio.com por posible telemetría. Quedaron dos rondas completas. El primer intento de medir la RAM también se interrumpió. Al recoger la salida de la prueba con Microsoft, la revisión automática volvió a rechazar una conexión por posible telemetría. Los datos de Microsoft y la traza completa ya estaban guardados en el equipo. Se excluyó la muestra incompleta y se rehízo la serie de 1,80 GB.

## Método y límites

Cada ronda crea dos ventanas minimizadas y dos hijos por ventana. Los seis procesos escriben una posición por página, verifican los datos y se estabilizan antes del análisis. El banco usa el motor de PULZEH compilado con permisos de prueba limitados a sus propios auxiliares y omite la antigüedad mínima de tres minutos. La presión de RAM es la real del equipo. Las cifras de cada modo son medianas por columna. La prueba con auxiliares no sustituye un ensayo prolongado con aplicaciones de uso diario.

Inteligente y Gaming protegen el proceso principal y limitan el ajuste a un auxiliar por aplicación. Profundo permite hasta 4 GB residentes y 24 procesos. Cada tres ajustes el motor comprueba si los procesos ya están recargando datos antes de seguir. Los ajustes realizados pueden causar esperas al volver a usar las aplicaciones.

## Verificación

Se superaron 134 comprobaciones. Defender completó los análisis locales de la aplicación, la copia extraída y ambos paquetes de distribución sin alertas registradas. La compilación de evaluación carece de firma digital. La edición 3.3 sigue retirada y su alerta anterior permanece sin explicación. Mantén activo el antivirus.

SHA-256 de PULZEH.exe

D0B49F0BDF61C386C2A6EC904F499295A145769C92EBA16292BD4AFF730418D1
