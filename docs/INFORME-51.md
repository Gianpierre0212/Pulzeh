# PULZEH 5.1.0 · Memoria y fluidez

27 de diciembre de 2026 · Windows x64 · Edición de evaluación

## Consumo propio

PULZEH registró 19,53 MB residentes de media en Inicio. La referencia de 5.0 fue 73,52 MB, una reducción observada del 73,4 %. En la misma medición de 5.1, la interfaz de PC Manager usó 99,93 MB. Durante el recorrido por las herramientas, la mayor muestra de PULZEH fue 32,44 MB.

| Aplicación | Residente media | Privada comprometida | CPU del equipo |
|---|---:|---:|---:|
| PULZEH 5.1 | 19,53 MB | 16,73 MB | 0,0000 % |
| PC Manager · interfaz | 99,93 MB | 104,55 MB | 0,0261 % |
| PC Manager · total | 357,52 MB | 209,34 MB | 0,0930 % |

Se tomó una muestra por segundo durante un minuto tras cuatro segundos de espera. Son 61 muestras y 60 intervalos de CPU. Máximo observado de PULZEH en ese minuto, 19,57 MB. Solo se contó el PID de la copia extraída del ZIP. Microsoft PC Manager 3.23.7.0 estaba abierto en el mismo equipo. El total de Microsoft incluye la interfaz, el núcleo y el servicio. Sumar residentes puede duplicar páginas compartidas. La actividad de los productos y sus vistas no se igualaron.

Se detectó la ventana en 283 ms en la prueba simultánea y en 106 ms en otra apertura con un detector distinto. También se verificaron maximización, minimización, restauración y cierre. La mayor lectura de esa prueba de ventana fue 19,71 MB.

El recorrido se ejecutó con una compilación instrumentada en diez puntos, desde Inicio hasta volver a Inicio tras pasar por RAM, arranque, limpieza, energía, duplicados, Internet, fluidez y Gaming. No abre el selector de carpetas, no envía tráfico y no aplica ajustes. No se garantiza un máximo permanente de 35 MB durante análisis extensos, diálogos ni en otras configuraciones.

## ¿Se superaron los 3,35 GB?

Sí como cifra en una carga de mayor tamaño. Sigue sin demostrarse una ventaja sobre Microsoft con la misma carga. En el modo profundo, Windows tuvo 3,40 GB adicionales de mediana a los diez segundos con 3,45 GB de datos creados para el ensayo. Los tres resultados fueron +3,40, +3,37 y +3,41 GB. La primera lectura posterior demoró 614,65 ms frente a 14,00 ms de control. Es un coste relevante si se necesita volver a usar los datos enseguida.

| Intervención | Ajustados | 5 s | 10 s | 1.ª lectura | 2.ª lectura |
|---|---:|---:|---:|---:|---:|
| 3,45 GB · control | 0 de 6 | +10,47 MB | +0,84 MB | 14,00 ms | 12,27 ms |
| 3,45 GB · profundo | 6 de 6 | +3,38 GB | +3,40 GB | 614,65 ms | 14,40 ms |
| 480 MB · control | 0 de 6 | −4,49 MB | −3,53 MB | 3,24 ms | 2,13 ms |
| 480 MB · inteligente | 6 de 6 | +423,92 MB | +413,56 MB | 83,77 ms | 2,70 ms |

La referencia histórica de Boost fue +3,35 GB a los 9,90 s con la carga normal. Se tomó del registro de la comparación de 4.3 en esta misma laptop, con origen estimado en 12 784 ms y muestra final en 22 681 ms. Seis auxiliares ocupaban unos 607 MB residentes. Gran parte de la variación global se produjo fuera del grupo. No se pulsó Boost otra vez. Con esos mismos tamaños, PULZEH 5.1 registró +413,56 MB de mediana y 0 B residentes en el grupo a los diez segundos. Las seis aplicaciones seguían abiertas y la prueba verificó sus datos.

Cada serie alternó control, ajuste, ajuste, control, control, ajuste con procesos nuevos. Se muestran medianas por columna, sin restar el control. Dos ventanas minimizadas con dos hijos cada una reservaron 575 MB por proceso en la serie grande y 80 MB en la normal. El banco comprueba el margen de memoria antes de empezar y usa solo sus propios procesos. Omite la antigüedad mínima de tres minutos. En la serie grande midió una presión real del 83 al 84 %. La serie normal simuló 85 % para activar la política con una presión física del 65 al 66 %. Los ajustes de Windows y las cifras de disponibilidad fueron reales. Los campos de 600 ms vacíos indican que el ajuste tardó más.

Las lecturas revisan una posición por página e incluyen la comunicación entre procesos. La memoria disponible es una cifra global que también varía por la actividad de fondo. Los valores se expresan en MB y GB decimales. La prueba de capacidad no establece cuánto recuperará PULZEH con aplicaciones personales, ni cuánto se debe exclusivamente al nuevo algoritmo.

## Fluidez de la ventana

| Animación de 10 s | Intervalos | FPS de dibujo | P95 | Más de 33 ms |
|---|---:|---:|---:|---:|
| Ronda 1 | 599 | 60,0 | 17,3 ms | 0 |
| Ronda 2 | 597 | 59,8 | 17,6 ms | 1 |
| Ronda 3 | 599 | 60,0 | 17,4 ms | 0 |

La ventana nativa repinta la región animada, limita las solicitudes pendientes y registra el tiempo después de una copia correcta del búfer y el vaciado del lote GDI. El temporizador local solo se activa durante la prueba. La referencia de 5,7 FPS de la versión 5.0 medía callbacks de WPF. El método cambió, por lo que no se calcula un multiplicador de velocidad. Los resultados no son cuadros presentados por el monitor ni FPS obtenidos en una partida.

## Mejoras y comprobaciones

- RAM. El modo profundo considera combinaciones alternativas, con el mismo máximo de 4 GB y 24 procesos. Revalida identidad, actividad, memoria y ventanas. El aviso para selecciones grandes incluye el coste observado al releer.
- CPU y Gaming. Se puede ceder prioridad por 2, 5 o 10 minutos. En dos auxiliares que compitieron por un núcleo, el competidor recibió 1 062,5 ms de CPU en 1 500 ms antes y 1 234,4 ms en 1 505 ms durante el cambio. La app que cedió pasó de 343,8 a 0 ms de CPU en esos intervalos. Puede ralentizarse de forma notable. Se verificó la restauración por inactividad y por recuperación de la ventana. No se probó una partida real.
- Internet. Los ocho pings a chatgpt.com respondieron. Se observaron 7,5 ms de media y 3,14 ms de variación. Otra consulta DNS tardó 13,74 ms y la lectura local de caché, 1,04 ms. La interfaz incorpora el percentil 95 y compara la latencia con la medición previa del mismo destino. No demuestra una mejora de ancho de banda.
- Archivos. Se probaron 512 temporales desechables de 16,78 MB en total. Se eliminaron en 323 ms y se conservaron los archivos de control. Se añadieron filtros de 7 y 30 días y cachés de perfiles beta. Para duplicados de al menos 1 MB se comprueban primero los extremos. Una coincidencia exige además comprobar el archivo completo. Una prueba con el mismo inicio y fin, pero distinto centro, se descartó correctamente.
- Arranque y energía. Se indica de dónde provienen las entradas. Se encontraron tres con acceso parcial al historial. Los ajustes de 5, 15 y 30 minutos se probaron con un simulador. Se consultó el estado real del equipo sin cambiarlo.

## Seguridad y alcance

117 pruebas superadas. El ZIP portable contiene únicamente el ejecutable y la guía. Defender completó el examen de los paquetes, la aplicación y el ejecutable extraído sin registrar alertas. Se corrigió una mención de versión en la guía después del ensayo de consumo y se verificó la identidad del ejecutable. Es una versión sin firma digital. La detección de 3.3 no se considera resuelta y esa edición permanece retirada. No se desactivaron defensas ni se añadieron exclusiones.

La ventana principal tiene controles propios con ratón y teclado. No se ha implementado compatibilidad completa con lectores de pantalla. Los resultados solo describen esta sesión. Se conservan también las mediciones preliminares por separado. Las pruebas de memoria se hicieron con el mismo motor, antes de los últimos cambios de interfaz y archivos.

SHA-256 de PULZEH.exe

F0BC7AB931AB05445B6B6EFC369A4BC82967FD413CB57C61ADB194302450A430
