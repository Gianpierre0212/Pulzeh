# PULZEH 5.0.0 · Resultados de laboratorio

27 de diciembre de 2026 · Windows x64 · Edición de evaluación

## ¿Dónde gana PULZEH?

La nueva versión usó un 79,0 % menos de memoria residente que el conjunto de procesos de Microsoft PC Manager en la medición simultánea. Al comparar solo con la interfaz de Microsoft, la diferencia fue del 23,8 %. En aumento de memoria disponible del sistema, la referencia anterior de Boost sigue por delante.

| Aplicación | Residente media | Privada comprometida | CPU del equipo |
|---|---:|---:|---:|
| PULZEH 5.0 | 73,52 MB | 48,69 MB | 0,0049 % |
| PC Manager · interfaz | 96,53 MB | 104,70 MB | 0,0130 % |
| PC Manager · total | 350,42 MB | 210,64 MB | 0,0554 % |

Se registraron 61 muestras y 60 intervalos de CPU en un minuto con ambas aplicaciones abiertas. Se aisló por PID la copia de 5.0 extraída del ZIP. PC Manager 3.23.7.0 ya estaba en ejecución. No se igualaron ni controlaron las vistas de ambos productos. La fila total incluye interfaz, núcleo y servicio. Al sumar residentes pueden contarse páginas compartidas varias veces. La cifra de memoria privada comprometida no equivale a RAM física exclusiva.

Se detectó la ventana de la primera ejecución en 790 ms. En otra ejecución se registró una ventana visible a los 305 ms. Los detectores fueron distintos. Se probaron maximización, minimización, restauración y cierre normal. Las metas de menos de 300 ms de apertura y de menos de 35 MB residentes quedan pendientes.

## Carga normal · 480 MB

| Intervención | Ajustados | 5 s | 10 s | 1.ª lectura | 2.ª lectura |
|---|---:|---:|---:|---:|---:|
| Sin ajuste | 0 de 6 | −16,83 MB | −4,57 MB | 3,16 ms | 2,53 ms |
| Inteligente | 6 de 6 | +495,90 MB | +585,53 MB | 78,06 ms | 2,33 ms |

La referencia de Microsoft fue +3,35 GB en el equipo a los 9,90 s, con 4,08 MB residentes en los seis auxiliares. PULZEH registró +585,53 MB a los 10 s y una mediana de 0 B residentes en esos auxiliares antes de releerlos. El valor 0 indica páginas fuera del conjunto residente en esa muestra. Los procesos seguían abiertos y los datos se verificaron al volver.

La referencia proviene del Boost autorizado en la prueba de 4.3 en esta misma laptop el 27 de diciembre. No se repitió Boost en 5.0. La carga de seis procesos se reprodujo con los mismos tamaños, pero el estado del resto de Windows cambió. El grupo inicial solo sumaba unos 607 MB residentes. El aumento global de 3,35 GB incluye cambios fuera de ese grupo. La referencia es una sola ejecución con inicio aproximado en la muestra de 12 784 ms y final en la de 22 681 ms. No se atribuye una victoria global a ninguno.

## Carga grande · 2,76 GB

| Intervención | Ajustados | 5 s | 10 s | 1.ª lectura | 2.ª lectura |
|---|---:|---:|---:|---:|---:|
| Sin ajuste | 0 de 6 | −65,78 MB | −67,33 MB | 11,08 ms | 9,84 ms |
| Inteligente | 1 de 6 | +413,97 MB | +428,75 MB | 215,18 ms | 10,90 ms |
| Profundo | 6 de 6 | +2,69 GB | +2,69 GB | 447,30 ms | 9,24 ms |

Con presión real, el modo inteligente ajustó un proceso por ronda. El profundo ajustó seis y dejó más RAM disponible, con un coste mayor al volver. La primera lectura en inteligente tardó un 51,9 % menos que en profundo. La meta de 150 ms no se cumplió en esta carga. La mediana de 4.3 en la carga grande fue +2,68 GB con 477,38 ms de relectura. La pequeña diferencia de disponibilidad con profundo no basta para establecer una mejora sostenida.

Microsoft no se probó con la carga de 2,76 GB. La meta de recuperar entre 2 y 4 GB con aplicaciones personales sigue sin verificarse para 5.0. No se usaron aplicaciones del usuario como objetivos de ajuste en esta versión.

## Seguimiento de cinco minutos

| Tiempo | Cambio disponible en Windows | Residentes del grupo |
|---|---:|---:|
| 0 s | 0,00 MB | 607,13 MB |
| 10 s | +341,14 MB | 0,38 MB |
| 60 s | +497,23 MB | 8,73 MB |
| 300 s | +501,00 MB | 16,69 MB |

Se realizó una ronda adicional sin volver a tocar los datos hasta los 300 s. No hubo control paralelo. Los cambios de Windows también incluyen el trabajo en segundo plano. Un intento previo se interrumpió porque los auxiliares de prueba tenían un límite de 52 s. Se conservó el registro incompleto y se amplió el tiempo de vida únicamente para ese ensayo.

## CPU, red, limpieza y fluidez

- CPU. Dos auxiliares compitieron en el mismo procesador lógico. El competidor recibió 1 203,1 ms de CPU en 1 515 ms antes del cambio y 1 312,5 ms en 1 503 ms durante la cesión. El proceso que cedió pasó de 281,3 a 0 ms de CPU en esas ventanas. Puede quedar temporalmente sin tiempo de ejecución. Se verificó la restauración por inactividad y al recuperar la ventana. El intervalo de prueba no acredita una mejora de FPS.
- Gaming. El juego elegido debe estar en primer plano. PULZEH reduce la prioridad de una app secundaria seleccionada y comprueba periódicamente el foco. Se probaron las guardas de identidad y el mecanismo de prioridad. Falta una partida real y una validación completa del cambio de foco con un juego.
- Red. Chatgpt.com respondió a 8 de 8 ecos ICMP, con 8,625 ms de media y 4,43 ms de variación media. En otra consulta se midieron 17,64 ms de DNS y 0,49 ms de lectura desde caché. No se cambió de servidor DNS. El ensayo no mide un aumento de Mbps.
- Disco. La prueba eliminó 512 archivos creados para el ensayo, 16,78 MB lógicos en 369 ms. El espacio libre observado aumentó 16,25 MB. Los archivos de control se conservaron. Las nuevas categorías se probaron en carpetas desechables.
- Arranque y energía. Se detectaron tres entradas. El acceso al historial fue parcial y no se atribuyeron demoras. Se leyeron los modos de energía reales y se probaron los cambios y la restauración con un simulador.
- Fluidez. El ensayo de renderizado de la interfaz en esta sesión registró 5,7 FPS y un percentil 95 de 207,1 ms entre callbacks. Se contaron 50 de 57 intervalos por encima de 33 ms. Es un resultado bajo. En el prototipo anterior se observaron 5,5 FPS. Ninguna de estas cifras mide un juego ni presentaciones de la GPU.

## Método y límites

Cada fila de carga normal y grande resume las medianas por columna de tres rondas. En la normal se usó el orden CIICCI. En la grande se usó CIDDCIIDC. C representa control, I inteligente y D profundo. Se recrearon dos procesos con ventana minimizada y dos hijos cada uno. En la serie normal y el seguimiento, cada bloque era de 80 MB y se simuló una presión del 85 % para activar el motor. La grande usó 460 MB por proceso y la presión real. El banco omite la antigüedad mínima y solo admite sus propios ejecutables. La edición de escritorio no incluye esas excepciones.

Las cifras de 5 y 10 segundos son variaciones de RAM física disponible de todo el equipo sin restar el control. La lectura comprueba una posición por página e incluye la comunicación con las ventanas auxiliares. No mide la apertura de una aplicación. Las pruebas se realizaron en un escritorio en uso, con cambios de actividad de fondo y tareas de desarrollo. Los resultados son descriptivos. Se usan MB y GB decimales.

## Seguridad de la entrega

105 pruebas superadas. Defender completó el examen local de la aplicación, la copia extraída y los paquetes de programa y fuentes sin registrar alertas. El ejecutable de evaluación no tiene firma digital. No se restauraron las copias en cuarentena de 3.3 ni se agregaron exclusiones. Los eventos de PULZEH de los dos últimos días con detecciones y correcciones consultados correspondían al 26 de diciembre. Windows denegó la consulta del estado de amenazas por CIM. La causa de la alerta de 3.3 sigue sin determinarse y la versión permanece retirada. Los exámenes de 5.0 no certifican el estado del equipo.

SHA-256 de PULZEH.exe

8DEDEF4E610B9CF10A2F02F5705E8B2EAF43E4DE7B6DF19BB9E6836EBDE0563B
