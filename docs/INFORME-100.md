# PULZEH 1.0.0 · Validación en Windows x64

28 de diciembre de 2026 · Edición portable local

## Qué se ha comprobado

Se superaron 143 pruebas del banco, incluida la regresión de módulos históricos. La prueba de la interfaz se ejecutó aparte. Se abrió la copia de distribución tras extraerla del ZIP en una ruta con espacios y acentos. En este arranque la ventana se detectó a los 277 ms.

### CPU del equipo

El botón toma una muestra de la CPU total y solicita el modo de eficiencia EcoQoS de Windows para un máximo de cuatro procesos compatibles con ventanas minimizadas. Omite servicios, tareas intensivas, aplicaciones visibles, procesos elevados y procesos con una política explícita. Los trabajos ajustados podrían tardar más en segundo plano. El programa intenta restaurar el estado al recuperar una ventana, detectar actividad de archivos o CPU intensa, terminar el plazo de cinco minutos, pulsar Restaurar o salir normalmente.

En una prueba real de Windows se activó la política sobre un proceso auxiliar minimizado, se verificó su lectura sin cambiar la prioridad y se confirmó la restauración al recuperar la ventana. El auxiliar reemplaza la lista de programas admitidos y no tiene que esperar los tres minutos de antigüedad de la edición normal. No se modificaron aplicaciones personales. En un intento anterior el auxiliar quedó fuera del filtro. Se estabilizó su carga de prueba conservando los umbrales del producto.

La prueba del botón con las apps personales excluidas pasó del 18 % al 14 % de CPU total sin aplicar ningún ajuste de CPU. Este ejemplo muestra por qué dos lecturas aisladas no demuestran una mejora. Se verificó la intervención reversible, sin demostrar una bajada de CPU general ni una mejora de FPS.

### Internet

Un clic verifica la caché de Windows y solicita los nombres necesarios si faltan. Los clientes admitidos son Teams, Zoom, Discord, Spotify y ChatGPT. Si ninguno coincide, usa chatgpt.com. Las pruebas de selección múltiple usaron un resolvedor simulado. La consulta real de referencia encontró la entrada en caché. La segunda acción de interfaz midió 10,68 ms para la consulta local. En el banco de diagnóstico se recibieron ocho respuestas de ocho con una media de 7,875 ms a chatgpt.com. El programa distribuido no ejecuta ese ensayo de ping. No se ha demostrado una mejora de latencia ni de ancho de banda.

### Limpieza y selección

Se identificó una causa de análisis vacíos. Windows concedía acceso a Temp sin permitir verificar las dos carpetas de datos completas. El motor ahora comprueba por separado la ruta física de Temp mediante un identificador de directorio. Exige unidad local fija, rechaza redirecciones y verifica la identidad de cada archivo antes del borrado.

En la lectura del equipo se revisaron 63 archivos, con siete omisiones entre rutas y archivos y cero candidatos. Fue una revisión parcial. No se borraron datos personales. El inventario de arranque también fue parcial.

Con nueve archivos propios, se detectaron siete aptos. Se probaron las filas, Marcar todo, Desmarcar, la selección por archivo, el cambio de página y el regreso al grupo. Se simuló rechazar la confirmación y se conservaron los nueve. Al ejecutar el motor sobre los dos seleccionados se eliminaron exactamente dos y se conservaron los otros siete. Otra prueba independiente eliminó 512 temporales sintéticos y conservó el control.

### Consumo en reposo

Hubo 31 muestras simultáneas durante 30 segundos, con cuatro segundos de espera tras detectar la ventana de PULZEH. PC Manager ya estaba en ejecución. Se midió únicamente la instancia extraída de PULZEH. Las unidades son decimales.

| Proceso observado | RAM residente media | Memoria privada media | CPU media del equipo usada por el proceso |
| --- | ---: | ---: | ---: |
| PULZEH 1.0.0 | 26,47 MB | 21,63 MB | 0,0129 % |
| Microsoft PC Manager, interfaz | 96,11 MB | 104,73 MB | 0,0292 % |
| Microsoft PC Manager, interfaz, núcleo y servicio | 361,00 MB | 211,57 MB | 0,0976 % |

La última fila incluye la interfaz. Al sumar memoria residente de varios procesos pueden contarse páginas compartidas más de una vez. Es una medición pasiva del consumo propio. No se ejecutó Boost ni se comparó la capacidad de reducir la CPU total bajo la misma carga.

PULZEH cumplió el objetivo de menos de 35 MB en reposo. El máximo muestreado durante el recorrido instrumentado de pantallas fue de 38,64 MB residentes. Ese recorrido también guarda capturas. No se comprobó un límite permanente de 35 MB.

### Dibujo de la interfaz

Se ejecutaron tres series de diez segundos del ensayo de dibujo de PULZEH.

| Serie | FPS de dibujo | Percentil 95 del intervalo | Intervalos superiores a 33 ms |
| --- | ---: | ---: | ---: |
| 1 | 59,8 | 17,7 ms | 2 |
| 2 | 60,0 | 17,4 ms | 0 |
| 3 | 60,0 | 17,6 ms | 0 |

Esta prueba mide el dibujo de la pista de ensayo de PULZEH. La animación de Inicio usa otro temporizador, de 25 ms, y se detiene en reposo. No se ejecutó un juego en esta ronda.

## Distribución

El ZIP de Windows contiene únicamente PULZEH.exe y LEEME.txt. El de fuentes incluye el icono, el código y las herramientas de prueba. Se verificó la identidad de cada archivo comprimido con el original. Microsoft Defender completó análisis locales de los dos ZIP, del ejecutable y de la copia extraída sin registrar detecciones. Son resultados locales de esta compilación. El archivo carece de firma Authenticode. La edición 3.3 permanece retirada. No se publicó en Internet ni se comprobó todavía en un segundo equipo.

El informe, las capturas, las huellas SHA-256 y los registros de consumo y dibujo están en la carpeta de entrega. SeleccionPrueba.png muestra archivos de prueba. Inicio.png, Resultado.png, Internet.png y Limpieza.png proceden del recorrido con mediciones del equipo.

Referencia técnica de Microsoft sobre [calidad del servicio y eficiencia de CPU](https://learn.microsoft.com/es-es/windows/win32/procthread/quality-of-service).
