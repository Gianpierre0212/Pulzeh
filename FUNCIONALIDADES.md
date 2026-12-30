> Histórico de versiones anteriores. Para 3.0.0 consulta el [informe vigente](docs/INFORME-3.md) y la [guía](README.md).

# Funcionalidades de PULZEH 2.0.0

## Revisión de PULZEH 2.0.0 hasta 451abd4

En Optimizar (Alt+8) elige un perfil y espera cinco muestras. Selecciona las revisiones de procesador, memoria, Internet, almacenamiento, energía, arranque y temperaturas. Usa Revisar para abrir cada herramienta. Volver a medir compara CPU, memoria y espacio libre. Las diferencias también reflejan cambios en otras aplicaciones.

En Internet (Alt+9) se pueden consultar Wi-Fi, latencia al router, UDP local y DNS. El tráfico medido incluye solo conexiones TCP abiertas con EStats. Los totales se agrupan por proceso con su cobertura visible. Las pruebas externas consumen datos.

Hardware añade memoria y firmware SMBIOS cuando están disponibles. Temperaturas admite proveedores LibreHardwareMonitor y OpenHardwareMonitor en ejecución. Procesos ofrece agrupación por nombre, GPU según disponibilidad, controles de eficiencia y cierre normal confirmado. Almacenamiento permite eliminar una copia verificada. Limpiar disco amplía la selección a doce categorías y muestra el resultado y la variación libre en la unidad del perfil.

## Referencia histórica anterior a esta revisión

PULZEH es un monitor y asistente local de rendimiento para Windows 10 y 11 de 64 bits. Todas las cifras provienen de APIs de Windows, `sysinfo` o cálculos sobre datos medidos; cuando un dato no está disponible se muestra «No disponible» o una explicación, nunca una estimación.

## Navegación

La barra lateral agrupa las secciones en tres bloques:

- **Principal:** Inicio y Rendimiento.
- **Equipo:** Hardware, Procesos y Almacenamiento.
- **Gestión:** Herramientas y Preferencias.

Atajos de teclado: `Alt+1` Inicio, `Alt+2` Rendimiento, `Alt+3` Hardware, `Alt+4` Procesos, `Alt+5` Almacenamiento, `Alt+6` Herramientas y `Alt+7` Preferencias. Se desactivan mientras hay una herramienta modal abierta. Los controles interactivos muestran foco visible y se activan con `Enter` o `Espacio`.

En ventanas bajas la barra usa modo compacto: oculta el logotipo grande y los títulos de grupo, pero mantiene los siete accesos. Abajo se muestra el estado en vivo (o «Ahorro»), el intervalo de muestreo, si hay alertas activas y la versión.

## Inicio

- **Portada de diagnóstico:** animación decorativa limitada a 20 FPS que se pausa con «Reducir movimiento», modo ahorro, perfil Ahorro de batería, ventana sin foco o minimizada, o al abrir una herramienta.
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

Si la consulta llega antes de que exista una muestra de procesos, Inicio solicita una nueva muestra y completa la respuesta cuando llega, con un tiempo máximo de espera de 10 segundos. Sin datos suficientes se indica de forma explícita. El asistente reconoce consultas sobre temperatura, red/Internet/velocidad, memoria, disco/almacenamiento/duplicados/inicio, batería/energía/perfiles, procesos/CPU/rendimiento y seguridad/resumen; las respuestas orientan a la herramienta correspondiente sin inventar datos.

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
- Detalle desplegable al seleccionar un proceso: nombre, PID, CPU, RAM, tiempo activo, PID padre, ruta del ejecutable, firma digital (`WinVerifyTrust`, sin comprobación de revocación en línea), prioridad, número de hilos (instantánea ToolHelp), handles, memoria privada, memoria de trabajo y tiempo de CPU, consultados una sola vez bajo demanda y cacheados por PID e instante de creación. Muestra «No disponible» si Windows deniega el dato.
- **Reducir prioridad:** pasa un proceso normal a prioridad inferior para ceder CPU a otras tareas. Se restaura manualmente o al cerrar PULZEH.
- **Modo eficiencia (EcoQoS):** solicita a Windows reducir la velocidad de ejecución sin cambiar la prioridad; guarda y restaura el estado anterior. No se puede combinar con prioridad reducida.
- Ambas acciones rechazan procesos críticos, de otra sesión, propios o con PID reutilizado.
- «Optimizar RAM» dentro del detalle aplica `EmptyWorkingSet` a ese proceso validado.

## Almacenamiento

- Lista de unidades con espacio libre/total y barra de uso.
- Botones para abrir el sensor de almacenamiento de Windows y la papelera de reciclaje.
- **Archivos grandes:** búsqueda de solo lectura en Descargas, Documentos, Vídeos, Imágenes o Escritorio, con umbral de 100 MB, 500 MB, 1 GB o 5 GB. Muestra hasta 100 resultados, total de archivos y bytes y un desglose por tipo: Documentos, Imágenes, Vídeos, Audio, Comprimidos, Instaladores, Código y datos, y Otros.
- **Mapa de bloques y carpetas:** sobre el total analizado se dibuja un treemap proporcional por tipo de archivo y se listan las 12 carpetas de primer nivel con más peso, con barra y porcentaje reales.
- El análisis de archivos grandes omite enlaces, puntos de unión y archivos sin conexión, se detiene con «Detener» o al salir de la vista, y se limita a 100 000 entradas o 15 segundos desde su inicio. «Ver carpeta» abre el Explorador sin modificar archivos.
- **Archivos duplicados:** búsqueda de solo lectura por contenido real en la carpeta elegida (Descargas, Documentos, Vídeos, Imágenes o Escritorio). Agrupa por tamaño, compara un prefijo de 64 KiB y confirma los grupos comparando byte a byte hasta el final; nunca borra ni mueve archivos. Los enlaces duros al mismo archivo físico se cuentan aparte y los archivos vacíos se ignoran. Muestra grupos, copias, bytes recuperables estimados como copias redundantes (tamaño × (copias − 1)) y hasta 50 grupos. Límites: 120 000 entradas, 8 000 candidatos, 256 MiB comparados y 15 s; si se alcanzan se marca «Análisis parcial». Se puede cancelar con «Detener»; «Ver carpeta» abre el Explorador.

## Herramientas

- Cabecera con estado de batería (o «Equipo de escritorio · sin batería») y tiempo activo.
- Accesos directos a paneles de Configuración de Windows: inicio automático, aplicaciones instaladas, notificaciones, Seguridad de Windows, Windows Update, historial de actualizaciones, energía y suspensión, pantalla, solución de problemas, estado de red, uso de datos y Bluetooth.
- **Aplicaciones de inicio:** inventario de claves `Run` (usuario, equipo y 32 bits), estado `StartupApproved` y carpetas Startup, con nombre, ámbito, origen, comando y estado de aprobación. Limitado a 256 entradas y leído en segundo plano. Solo las entradas del usuario en `HKCU\...\Run` muestran botón «Deshabilitar»/«Habilitar»: el cambio exige confirmación, valida el nombre y que la entrada exista, guarda el valor original en `%LOCALAPPDATA%\Pulzeh-inicio-respaldo.tsv` y escribe el estado en `StartupApproved` (byte 3 para deshabilitar o elimina el valor para habilitar). «Restaurar cambios de inicio» pide confirmación y devuelve todos los valores originales. Los cambios se aplican al iniciar sesión de nuevo. Las entradas del equipo, las de 32 bits y las carpetas Startup son de solo lectura. También ofrece abrir la pantalla de inicio de Windows.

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

- Prueba la resolución DNS de `www.microsoft.com`, la conexión TCP al puerto 443, la IP usada y seis intentos ICMP reales a `1.1.1.1` con media, jitter (diferencia media absoluta entre RTT consecutivos) y pérdida porcentual.
- «Leer adaptadores con Windows» consulta `GetAdaptersAddresses` bajo demanda y muestra de cada adaptador (hasta 128) su tipo, estado activo o desconectado, descripción, IPv4/IPv6, puerta de enlace, DNS, enlace negociado, MTU y MAC.
- **Prueba de velocidad:** botón explícito que descarga 5 MB y sube 1 MB a `speed.cloudflare.com` mediante WinHTTP nativo (HTTPS sin proxy, tiempos de espera acotados). Muestra Mbps de descarga y subida, duración y el detalle; si una mitad falla se muestra «no disponible» en esa mitad con el error real. Se avisa en la interfaz de que es el único servicio externo y consume datos.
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
- **Perfil de uso:** Equilibrado, Juegos, Trabajo y desarrollo, Ahorro de batería o Personalizado. Solo ajustan el comportamiento de PULZEH: el perfil Ahorro de batería fuerza muestreo cada 3 s y pausa la animación de Inicio; el resto mantiene 1 s y animaciones activas, respetando el ajuste manual «Ahorro» (3 s) y «Reducir movimiento». No cambian servicios, registro, planes de energía ni prioridades.
- **Inicio y batería:** tiempo real desde la creación del proceso hasta el primer fotograma (`GetProcessTimes`), y en portátiles serie de hasta 240 cambios de porcentaje/estado de carga durante la sesión con mínimo y máximo; en equipos de escritorio se indica que no se consulta batería.
- Frecuencia de lectura: En vivo (1 s) o Ahorro (3 s). El modo ahorro también pausa la animación de Inicio.
- Umbral de alerta de CPU/RAM entre 50 % y 100 % (predeterminado 85 %). Las alertas y recuperaciones requieren tres lecturas consecutivas; la recuperación exige bajar al menos cinco puntos del umbral.
- Resumen de media y pico de las últimas 60 muestras de CPU y RAM, consumo propio de PULZEH y recomendación basada en el promedio reciente.
- Guardado explícito de preferencias en `%LOCALAPPDATA%\Pulzeh-preferencias.txt` con cinco valores (umbral, ahorro, tema claro, movimiento reducido y perfil).
- **Seguridad del equipo (solo lectura):** consulta bajo demanda el estado de los servicios `WinDefend` y `mpssvc`, protección en tiempo real y exclusiones de Defender, firewall por perfiles y UAC. Muestra el origen de cada dato y «No disponible» si Windows lo protege. No modifica ninguna protección y no consulta antivirus/firewall de terceros por COM.
- **Historial de acciones:** hasta 100 entradas persistidas en `%LOCALAPPDATA%\Pulzeh-historial.tsv` con fecha UTC, acción, resultado, estado anterior/posterior, duración real en ms y marca de reversible. Registra automáticamente limpieza, diagnóstico/vaciado de DNS, impulso de RAM, prueba de velocidad, prioridad/eficiencia y sus restauraciones, cambios de inicio y restauración. Permite exportar CSV o JSON a `%LOCALAPPDATA%` y «Vaciar historial» borra las entradas y el archivo local sin confirmación adicional.
- Historial de hasta 50 cambios de alerta durante la sesión y copia de las últimas 60 muestras en formato delimitado por punto y coma.

## Límites deliberados

- No se muestra temperatura de CPU/GPU si ACPI no la expone; no se estiman temperaturas ni salud SMART.
- Las conexiones por aplicación cuentan conexiones TCP activas, no bytes ni UDP.
- Las métricas de GPU representan el motor más ocupado de los adaptadores expuestos por Windows.
- El espacio libre corresponde a la unidad del sistema y el análisis de archivos grandes se limita a las cinco carpetas personales indicadas.
- La búsqueda de duplicados informa de bytes recuperables potenciales (copias redundantes) pero nunca borra archivos; los límites por entradas, candidatos, bytes y tiempo pueden marcar el análisis como parcial.
- La prueba de velocidad no se ejecutó en las pruebas automáticas ni en la verificación final para no enviar datos a Internet; el único servicio externo es `speed.cloudflare.com` y solo se contacta al pulsar el botón.
- El diagnóstico de seguridad es de solo lectura y limitado a Defender, firewall de Windows y UAC; no consulta antivirus ni firewalls de terceros y puede mostrar «No disponible» cuando Windows protege una clave o servicio.
- La gestión de inicio solo actúa sobre entradas propias de usuario en `HKCU\...\Run`; las entradas del equipo, 32 bits y carpetas Startup no se modifican y los cambios se aplican al iniciar sesión de nuevo. Si Windows deniega la escritura después de guardar el respaldo, este permanece en `%LOCALAPPDATA%\Pulzeh-inicio-respaldo.tsv` y puede restaurarse más tarde.
- PULZEH no instala controladores, no se eleva a administrador y no requiere conexión a Internet para funcionar (salvo las pruebas de red y velocidad opcionales que el usuario decida ejecutar).
