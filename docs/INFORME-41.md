# PULZEH 4.1.0 · Pruebas y límites

Windows x64 · Edición de evaluación · 27 de diciembre de 2026

## RAM · Resultado a los 600 ms

En el último ensayo el auxiliar pasó de 134,74 MiB residentes a 0 B registrados. La memoria disponible del equipo subió 9,34 MiB en ese intervalo. En otra medición bajó 712 KiB. El sistema seguía trabajando y las páginas de la app pueden volver a cargarse. Sería incorrecto anunciar 134 MiB de ganancia neta.

PULZEH exige presión sostenida de al menos 80 %, una app minimizada de al menos 96 MiB y baja actividad. Solo actúa tras confirmación y puede provocar una pausa al volver. Se simuló la presión y se omitió la antigüedad mínima de tres minutos en el banco. La operación de memoria fue real.

## CPU · Dos tareas en un procesador lógico

La segunda tarea recibió 953,1 ms de CPU en 1.508 ms antes del ajuste y 1.406,3 ms en 1.501 ms después. La tarea de menor prioridad pasó de 390,6 a 0,0 ms registrados durante esas ventanas. Es un intercambio de tiempo entre tareas. El resultado depende de la carga y no predice un aumento de FPS.

Los dos auxiliares de ensayo se limitaron al mismo procesador lógico. El competidor se pausó durante la comprobación y se reactivó antes de medir. La aplicación distribuida no cambia afinidades. Restaura la prioridad al recuperar la ventana, al dejar de avanzar el tiempo de CPU unos cuatro segundos, a petición, a los diez minutos o al cerrar normalmente. Un cierre forzado puede interrumpir la restauración.

## Internet · Alcance de la caché DNS

En la primera prueba con chatgpt.com sin respuesta previa en caché, Windows tardó 3,01 ms en consultar y 0,40 ms en leer la respuesta local. En la última ejecución ya estaba en caché y las medidas fueron 0,35 y 0,27 ms. Son operaciones distintas en un solo equipo. No se midieron Mbps, latencia de juegos ni tiempos de carga de páginas.

Se elige uno de seis dominios públicos. La ventaja solo puede aprovecharse mientras la entrada siga vigente y el programa utilice la caché de Windows. Se simularon la avería y la reparación. La opción de vaciar la caché global requiere confirmación y una segunda comprobación. Durante las pruebas se conservó la configuración de red y no se vació la caché.

## Seguridad y límites

El 27 de diciembre de 2026, Microsoft Defender completó exámenes del ejecutable, ambos ZIP y el ejecutable extraído sin registrar alertas para esos archivos. Se cotejaron los contenidos de ambos paquetes con los originales. El ejecutable carece de firma digital. Estos controles no garantizan ausencia de amenazas.

La edición 3.3 continúa retirada por la detección Bearfoos.A!ml. No se determinó la causa ni se clasificó como falso positivo. Conserva la cuarentena. Usa una carpeta nueva para 4.1.0. Si Defender vuelve a alertar, no abras ni restaures la copia.

## Cómo se probó

Las 66 comprobaciones incluyen selección de procesos, RAM, CPU, DNS, limpieza, duplicados y energía. Un auxiliar inicial quedó abierto y se cerró. Se corrigió su salida, se añadió un límite de vida y se verificó el cierre de ambos. En una prueba intermedia, la revalidación rechazó un recorte. El auxiliar pasó a esperar sin sondeos y el ensayo completo volvió a ejecutarse.

Las imágenes muestran la interfaz WPF con datos de demostración. Los PID, aplicaciones y cifras de las capturas no describen el estado del equipo. Solo se modificaron procesos y archivos desechables en las pruebas de rendimiento. No se comparó esta edición con productos comerciales.

## Consumo de PULZEH

La ventana del ejecutable extraído se mostró a los 496 ms en esta ejecución. En reposo con la ventana normal se observaron 69,93 MB residentes y 0,008 % de CPU del equipo durante la medición. Minimizada, 65,80 MB y 0,016 %.

Se comprobó la apertura, maximización, restauración, minimización, segunda restauración y cierre. Las cifras varían con la carga de Windows y el hardware.

## SHA-256

    b7dfdc5477c4d4f4845ab6c7666a7c594aee9f8aa04259ef2cb84ba9cb707b0e  PULZEH-4.1.0-Fuentes.zip
    d8cf4974827a0b1c0c298229cd80736af1da2756811f46baecd181f734cfc11d  PULZEH-4.1.0-Windows-x64.zip
    b6ff594b82678870eb320714c4b1f55a1bf6c6c5b3b38228110aa5490f5e1c9e  PULZEH.exe
