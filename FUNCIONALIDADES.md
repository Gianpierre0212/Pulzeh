# Funcionalidades de PULZEH 2.0.0

PULZEH es un monitor y asistente local de rendimiento para Windows 10 y 11 de 64 bits. Todas las cifras provienen de APIs de Windows, `sysinfo` o cálculos sobre datos medidos; cuando un dato no está disponible se muestra «No disponible» o una explicación, nunca una estimación.

## Navegación

La barra lateral agrupa las secciones en tres bloques:

- **Principal:** Inicio y Rendimiento.
- **Equipo:** Hardware, Procesos y Almacenamiento.
- **Gestión:** Herramientas y Preferencias.

Atajos de teclado: `Alt+1` Inicio, `Alt+2` Rendimiento, `Alt+3` Hardware, `Alt+4` Procesos, `Alt+5` Almacenamiento, `Alt+6` Herramientas y `Alt+7` Preferencias. Se desactivan mientras hay una herramienta modal abierta. Los controles interactivos muestran foco visible y se activan con `Enter` o `Espacio`.

En ventanas bajas la barra usa modo compacto: oculta el logotipo grande y los títulos de grupo, pero mantiene los siete accesos. Abajo se muestra el estado en vivo (o «Ahorro»), el intervalo de muestreo, si hay alertas activas y la versión.

## Inicio

- **Portada de diagnóstico:** animación decorativa limitada a 20 FPS que se pausa con «Reducir movimiento», modo ahorro, ventana sin foco o minimizada, o al abrir una herramienta.
- **Revisión en cinco muestras:** «Iniciar revisión» promedia cinco lecturas de CPU y RAM y consulta el espacio libre de la unidad del sistema al terminar. «Volver a medir» compara la nueva media con la anterior en puntos porcentuales. Si el espacio baja de 5 GB o el uso alcanza el umbral, ofrece una indicación concreta.
- **Tarjetas en vivo:** uso actual de CPU, RAM, motor GPU más ocupado y disco libre, con mini-gráficas de las últimas muestras.
- **Herramientas:** tarjetas para Limpieza, Impulso de RAM, Reparar DNS, Temperaturas y Plan de energía; cada una abre un diálogo modal con datos y acciones específicas.
- **Asistente local:** campo de consulta libre y accesos rápidos a las herramientas. Responde con reglas locales y adjunta evidencia medida de la sesión; el historial conserva las cinco últimas consultas en memoria.

### Evidencia del asistente

Cada respuesta puede incluir:

- Picos y valores medios recientes de CPU y RAM.
- Correlación de Pearson entre CPU y RAM, calculada solo con al menos seis muestras y variación en ambas series; si no hay datos suficientes se indica.
- Número de coincidencias por encima del umbral configurado.
- Proceso con más CPU (normalizado por núcleos lógicos) y proceso con más RAM.
- Estado de los adaptadores de red y de la batería, incluida su salud cuando el firmware la expone.

Si la consulta llega antes de que exista una muestra de procesos, Inicio solicita una nueva muestra y completa la respuesta cuando llega, con un tiempo máximo de espera de 10 segundos. Sin datos suficientes se indica de forma explícita.

## Rendimiento

- Tarjetas de CPU y RAM con porcentaje, estado (Normal, Atención o Alto según el umbral), promedio reciente y memoria usada/total en GB decimales.
- Gráficas de las últimas 60 muestras de CPU y RAM.
- Resumen de red: descarga y subida actuales, acumulados, estado de interfaces, conexiones TCP y detalle desplegable de adaptadores. El resumen prioriza Ethernet y Wi-Fi conectados de hardware sin filtro; si no hay coincidencias suma todas las interfaces y lo advierte porque el agregado puede duplicar tráfico.
- La cabecera muestra el sistema operativo, el uso del motor GPU más ocupado y el intervalo de actualización activo.

## Hardware

- Procesador: modelo, núcleos físicos y lógicos, uso y frecuencia por cada procesador lógico.
- Memoria RAM: total detectado y uso actual.
- Sistema operativo y tiempo activo.
- Adaptadores gráficos leídos del registro de Windows y actividad del motor más ocupado.
- Volúmenes lógicos de almacenamiento con porcentaje usado, espacio libre/total y barra de aviso a partir del 90 %.
- Batería en portátiles: porcentaje, estado de carga, tiempo restante y detalle de capacidad de diseño, capacidad llena actual, carga restante, ciclos y salud estimada por capacidad cuando el firmware lo permite. Se advierte que Windows puede limitar la carga máxima.
- Sensores de almacenamiento con temperatura y origen explícito («Almacenamiento · IOCTL nativo»). CPU y GPU muestran «No disponible» si Windows no expone esos sensores.

## Procesos

- Resumen superior con mayor uso de CPU (normalizado por la capacidad lógica total), mayor uso de RAM y número de conexiones TCP activas.
- Tabla paginada de 20 filas con búsqueda por nombre o PID exacto y filtro «Solo TCP».
- Orden por Aplicación, PID, CPU, RAM o TCP; «Fijar orden» estabiliza las posiciones mientras cambian las cifras y «Reordenar» aplica el criterio en ese instante. El orden se actualiza automáticamente cada 5 s salvo que el puntero esté sobre las filas.
- Detalle desplegable al seleccionar un proceso: nombre, PID, CPU, RAM, tiempo activo, PID padre, ruta del ejecutable (consultada una sola vez bajo demanda), conexiones TCP activas y acciones de optimización.
- **Reducir prioridad:** pasa un proceso normal a prioridad inferior para ceder CPU a otras tareas. Se restaura manualmente o al cerrar PULZEH.
- **Modo eficiencia (EcoQoS):** solicita a Windows reducir la velocidad de ejecución sin cambiar la prioridad; guarda y restaura el estado anterior. No se puede combinar con prioridad reducida.
- Ambas acciones rechazan procesos críticos, de otra sesión, propios o con PID reutilizado.
- «Optimizar RAM» dentro del detalle aplica `EmptyWorkingSet` a ese proceso validado.

## Almacenamiento

- Lista de unidades con espacio libre/total y barra de uso.
- Botones para abrir el sensor de almacenamiento de Windows y la papelera de reciclaje.
- **Archivos grandes:** búsqueda de solo lectura en Descargas, Documentos, Vídeos, Imágenes o Escritorio, con umbral de 100 MB, 500 MB, 1 GB o 5 GB. Muestra hasta 100 resultados, total de archivos y bytes, y un desglose por tipo: Documentos, Imágenes, Vídeos, Audio, Comprimidos, Instaladores, Código y datos, y Otros.
- El análisis de archivos grandes omite enlaces, puntos de unión y archivos sin conexión, se detiene con «Detener» o al salir de la vista, y se limita a 100 000 entradas o 15 segundos desde su inicio. «Ver carpeta» abre el Explorador sin modificar archivos.

## Herramientas

- Cabecera con estado de batería (o «Equipo de escritorio · sin batería») y tiempo activo.
- Accesos directos a paneles de Configuración de Windows: inicio automático, aplicaciones instaladas, notificaciones, Seguridad de Windows, Windows Update, historial de actualizaciones, energía y suspensión, pantalla, solución de problemas, estado de red, uso de datos y Bluetooth.
- **Aplicaciones de inicio:** inventario de solo lectura de claves `Run` (usuario, equipo y 32 bits) y carpetas Startup, con nombre, ámbito, origen y comando. Limitado a 256 entradas y leído en segundo plano. PULZEH no modifica esas entradas; ofrece abrir la pantalla de inicio de Windows.

### Limpieza de disco

- Inventario en segundo plano de archivos con más de 24 horas, 7 días (predeterminado) o 30 días sin modificarse, dentro de las raíces seguras del perfil local.
- Categorías: Caché y temporales, Registros temporales, Otros en Temp, Volcados de errores, Caché de DirectX, Informes de Windows archivados y Caché de miniaturas.
- El inventario se limita a 50 000 entradas u 8 segundos y nunca sigue puntos de unión.
- Se pueden seleccionar categorías completas o filtrar y marcar archivos individuales. La confirmación muestra todas las páginas y el número total de archivos; la eliminación es permanente y solo afecta a archivos que sigan exactamente iguales.
- Enlaces para abrir el Almacenamiento de Windows y el Liberador de espacio de Windows para otras cachés y la papelera.

### Impulso de RAM

- Lista de hasta 25 procesos de la sesión con mayor uso de memoria; se pueden seleccionar varios.
- «Actualizar lista» reinicia la selección. «Aplicar impulso» valida cada proceso y solicita a Windows liberar sus páginas residentes sin cerrarlo.
- El resultado separa la variación de memoria residente de los procesos medidos y la variación de memoria disponible del equipo a los 2 segundos. Se advierte que puede causar recargas y no garantiza una mejora.

### Reparar DNS y red

- Prueba la resolución DNS de `www.microsoft.com`, la conexión TCP al puerto 443, la IP usada y la latencia ICMP real a `1.1.1.1`.
- «Vaciar DNS y verificar» ejecuta `ipconfig /flushdns` y repite la prueba mostrando antes y después.
- Si ICMP está bloqueado o no hay conexión se explica sin inventar valores. Solo se contacta con la red al pulsar una acción.

### Temperaturas

- Sensores de almacenamiento con su origen y fecha de lectura, actualizados como máximo cada 15 segundos mientras la vista esté visible.
- Si no hay sensores disponibles se indica; no se instalan controladores ni se consultan proveedores WMI de terceros.

### Plan de energía

- Lista los planes que Windows ofrece mediante `powercfg.exe /list` y marca el activo.
- Permite cambiar el plan para todo el sistema y volver al plan anterior durante la sesión. Si solo hay un plan no se ofrecen alternativas ficticias.

## Preferencias y actividad

- Tema oscuro o claro y opción «Reducir movimiento».
- Frecuencia de lectura: En vivo (1 s) o Ahorro (3 s). El modo ahorro también pausa la animación de Inicio.
- Umbral de alerta de CPU/RAM entre 50 % y 100 % (predeterminado 85 %). Las alertas y recuperaciones requieren tres lecturas consecutivas; la recuperación exige bajar al menos cinco puntos del umbral.
- Resumen de media y pico de las últimas 60 muestras de CPU y RAM, consumo propio de PULZEH y recomendación basada en el promedio reciente.
- Guardado explícito de preferencias en `%LOCALAPPDATA%\Pulzeh-preferencias.txt`.
- Historial de hasta 50 cambios de alerta durante la sesión y copia de las últimas 60 muestras en formato delimitado por punto y coma.

## Límites deliberados

- No se muestra temperatura de CPU/GPU si ACPI no la expone; no se estiman temperaturas ni salud SMART.
- Las conexiones por aplicación cuentan conexiones TCP activas, no bytes ni UDP.
- Las métricas de GPU representan el motor más ocupado de los adaptadores expuestos por Windows.
- El espacio libre corresponde a la unidad del sistema y el análisis de archivos grandes se limita a las cinco carpetas personales indicadas.
- PULZEH no instala controladores, no se eleva a administrador y no requiere conexión a Internet para funcionar.
