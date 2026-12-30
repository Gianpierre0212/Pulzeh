# PULZEH 5.3.0 · Rendimiento por herramienta

28 de diciembre de 2026 · Windows x64 · Edición de evaluación

## Procesador

Pulsa CPU en Inicio. Si una aplicación minimizada reparte el trabajo entre procesos, ahora puedes seleccionar el auxiliar concreto que consume CPU. Se comprueban su identidad, ruta, sesión, antigüedad, ventanas, transferencias y relación con el padre. El cambio de prioridad requiere confirmación. En Gaming también se protege al juego seleccionado.

En una prueba con dos auxiliares que competían por un procesador lógico, uno quedó sin tiempo de CPU mientras cedía prioridad. PULZEH detectó la falta de avance y restauró la prioridad a los 258 ms. En el ensayo anterior, con el control de 750 ms, se habían medido 769 ms. Son dos mediciones locales de la reacción del motor. El proceso puede sufrir una pausa breve y Windows puede tardar en atender al monitor.

En otra prueba, el auxiliar consumía el 90 % de un núcleo. Solo se redujo su prioridad. Al recuperar la ventana principal, el banco comprobó la restauración 26 ms después de solicitar el cambio de ventana. En la interfaz el seguimiento se ejecuta aproximadamente cada 250 ms. Estas pruebas no miden el rendimiento de juegos.

## Internet

Varios servicios permite preparar la caché DNS de los dominios que elijas. El motor comprueba la lista antes de empezar y evita repetir consultas. El lote no cambia el proveedor DNS ni vacía la caché global. Se comprobaron el manejo de errores, los nombres repetidos y la cancelación con pruebas locales. La prueba de red real usó solo chatgpt.com.

| Medida local | Resultado |
|---|---:|
| Primera consulta DNS | 3,56 ms |
| Verificación de caché | 0,56 ms |
| Respuestas de ping | 8 de 8 |
| Latencia media | 6,75 ms |
| Variación media | 1,00 ms |

La entrada DNS puede caducar. La latencia depende de la red y del destino. Una lectura rápida de caché no demuestra cambios de ancho de banda.

## Limpieza y duplicados

Puedes filtrar por 7, 30 o 90 días y tamaños mínimos de 1, 10 o 100 MB. El análisis ordena los archivos de cada grupo por tamaño. En Duplicados puedes elegir el original que conservarás. Al cambiarlo, se desmarcan todas las copias de ese grupo. La comparación final byte a byte sigue siendo obligatoria antes de eliminar una copia.

La prueba de limpieza usó 512 temporales propios de 16,78 MB en total. El análisis tardó 97 ms y la eliminación 517 ms. Se conservó el archivo de control. No se eliminaron archivos personales. En el programa, el borrado confirmado es permanente.

| Motor | Tiempo mediano | Lectura lógica por ronda | Copias |
|---|---:|---:|---:|
| PULZEH 5.2 | 132,57 ms | 96,20 MB | 1 |
| PULZEH 5.3 | 23,29 ms | 8,49 MB | 1 |

El tiempo mediano bajó un 82,4 % en este conjunto. El banco compiló ambos motores en un ejecutable de prueba y alternó seis rondas por versión, con la primera de cada una para calentamiento. Se reutilizaron los mismos 24 archivos sintéticos de 4 MB, idénticos en los extremos y con diferencias en el centro excepto una copia real. La versión 5.3 compara cinco zonas y descartó 22 archivos antes de calcular la huella completa. Los bytes lógicos se calcularon para 5.2 y se contaron en el motor de 5.3. Los tiempos incluyen la caché de Windows. En archivos idénticos, las muestras extra pueden añadir trabajo.

## Arranque y energía

- Arranque ordena primero las demoras repetidas y presenta su mediana. Revisar compara nombres con el inventario anterior de la sesión. Windows permitió una lectura parcial de tres entradas y no ofreció demoras verificables. Los cambios de inicio se hacen desde Windows.
- Energía verifica la fuente antes y después de un ajuste temporal. En batería al 20 % o menos bloquea el modo de mayor rendimiento y el plan estándar de alto rendimiento. Si PULZEH los había activado, intenta restaurar el estado anterior. El modo de la fuente inactiva queda en solo lectura. Las pruebas de cambio y restauración se hicieron con una simulación. Solo se consultaron los tres modos reales de la laptop.

## Interfaz y consumo

La copia extraída promedió 19,60 MB residentes y 0,0000 % de CPU en 30 segundos. El máximo muestreado en los 13 pasos del recorrido de la compilación instrumentada fue de 32,90 MB. El consumo puede variar con la cantidad de archivos, el equipo y la tarea.

| Ronda | Intervalos | FPS de dibujo | P95 | Intervalos de más de 33 ms |
|---|---:|---:|---:|---:|
| 1 | 599 | 60,0 | 17,6 ms | 0 |
| 2 | 599 | 60,0 | 17,3 ms | 0 |
| 3 | 599 | 60,0 | 17,7 ms | 0 |

Se midió una animación GDI propia en tres rondas de diez segundos. El resultado describe la interfaz de PULZEH. No indica cuántos fotogramas entrega un juego ni cuántos muestra el monitor.

## RAM y seguridad

Si en la lectura final un proceso vuelve a ocupar al menos un cuarto de su memoria inicial o registra nuevas transferencias, PULZEH evita repetir el ajuste en ese PID durante 30 minutos en la sesión. En los demás casos conserva la pausa de cinco minutos. Se probaron los límites y el cambio de identidad. No se repitió Boost ni se realizó una comparación nueva de RAM.

Se superaron 168 comprobaciones. Defender completó sus análisis locales del ejecutable, de los ZIP de distribución y de la copia extraída sin alertas registradas. Esta edición de evaluación carece de firma digital. La 3.3 sigue retirada. No desactives la protección ni restaures archivos en cuarentena.

SHA-256 de PULZEH.exe

C0AE21999E8EC40879BA706A440E9BC624359B5D7067CCCD026FD4BA65BE65C4
