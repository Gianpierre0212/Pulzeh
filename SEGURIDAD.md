> Histórico de versiones anteriores. Para 3.0.0 consulta el [informe vigente](docs/INFORME-3.md) y la [guía](README.md).

# Seguridad y privacidad de PULZEH 2.0.0

## Revisión de PULZEH 2.0.0 hasta 451abd4

Las pruebas externas son opcionales. Comparar DNS envía consultas sobre www.microsoft.com mediante Windows, Cloudflare y Google. La prueba de velocidad usa speed.cloudflare.com. La señal Wi-Fi puede requerir autorización de ubicación. El inventario de antivirus mediante SecurityCenter2 y las temperaturas externas se solicitan expresamente.

Las acciones sobre procesos verifican creación, criticidad y ruta antes de actuar. Se excluyen rutas del sistema y nombres asociados a productos de protección. El filtrado por nombre es una protección adicional de cobertura limitada. El cierre normal envía una solicitud a la ventana y la aplicación puede rechazarla.

Al deshabilitar inicio se valida la copia de respaldo. Si no se puede demostrar que corresponde al comando actual se rechaza la operación. No borres los respaldos pendientes de restauración.

La limpieza admite doce categorías. Los temporales de Windows tienen una antigüedad mínima de siete días. Las cachés de Edge, Chrome y Brave se limitan a archivos reconocidos de Cache_Data del perfil Default. Revisa los archivos antes de confirmar. La eliminación de archivos y duplicados es permanente. Cancelar solo detiene los archivos restantes. Para duplicados se exige otra copia local idéntica, sin enlaces y abierta en exclusiva durante la comprobación final.

La auditoría de Cargo.lock consultó 1 691 avisos y 402 dependencias. Quedaron cinco advertencias de mantenimiento y cinco de versiones retiradas. No detectó vulnerabilidades conocidas en esa consulta. Es una revisión de dependencias y no certifica que un binario esté libre de malware.

## Referencia histórica anterior a esta revisión

## Modelo de seguridad

PULZEH se ejecuta con los privilegios del usuario actual, sin elevar permisos ni instalar servicios o controladores. Su superficie de riesgo se reduce a cuatro áreas: lectura de datos del equipo, operaciones de mantenimiento solicitadas por el usuario, ejecución de utilidades incluidas en Windows y dependencias de terceros.

No envía telemetría. Las conexiones de red se inician solo cuando el usuario pulsa explícitamente una prueba:

- Resolución DNS de `www.microsoft.com` y conexión TCP al puerto 443.
- Seis eco ICMP a `1.1.1.1` con `IcmpSendEcho` (si el firewall los bloquea se informa, sin estimar), con media, jitter y pérdida.
- **Prueba de velocidad:** solo al pulsar «Iniciar prueba de velocidad», WinHTTP nativo (sin proxy, HTTPS, tiempos de espera 5/5/10/15 s) descarga 5 MB con `GET /__down?bytes=5000000` y sube 1 MB con `POST /__up` a `speed.cloudflare.com`. Es el único servicio externo y la interfaz avisa antes del consumo de datos. No se ejecuta automáticamente ni al abrir la herramienta.

La apertura de páginas `ms-settings:` del propio Windows mediante `explorer.exe` es local y no genera tráfico de red por sí misma.

## Datos y privacidad

- Toda la información mostrada procede de APIs locales de Windows, `sysinfo` o del propio equipo. No hay cuentas, nube ni envío de informes.
- Las preferencias (umbral, ahorro, tema, movimiento reducido y perfil) se guardan en `%LOCALAPPDATA%\Pulzeh-preferencias.txt` con cinco valores separados por espacios.
- El historial de acciones se guarda en `%LOCALAPPDATA%\Pulzeh-historial.tsv` (máximo 100 entradas; fecha UTC, acción, resultado, estado anterior/posterior, duración real y marca de reversible). No guarda rutas personales ni contenido de archivos. La exportación CSV/JSON escribe `Pulzeh-historial.csv` o `Pulzeh-historial.json` en `%LOCALAPPDATA%` solo al pulsar el botón y exige que `LOCALAPPDATA` sea una ruta absoluta.
- El respaldo de cambios de inicio se guarda en `%LOCALAPPDATA%\Pulzeh-inicio-respaldo.tsv`: nombre del valor de `HKCU\...\Run` y bytes originales de su valor `StartupApproved` (o `-` si no existía). Permanece hasta que se restaura y se elimina entonces.
- El historial del asistente, las alertas, la serie de batería de la sesión, los sensores y los inventarios viven solo en memoria y se descartan al cerrar la aplicación.
- El análisis de almacenamiento, el mapa por tipo/carpetas, la búsqueda de duplicados y el inventario de temporales son de solo lectura y no modifican archivos. La lectura de adaptadores y el diagnóstico de seguridad tampoco escriben nada.
- Los datos que Windows no expone se muestran como «No disponible»; nunca se rellena un valor con una estimación.

## Operaciones con efecto sobre el sistema

### Limpieza de archivos

Solo se inspeccionan raíces fijas dentro de `%LOCALAPPDATA%`: `Temp`, `CrashDumps`, `D3DSCache`, `Microsoft\Windows\WER\ReportArchive` y `Microsoft\Windows\Explorer`. La ruta canónica se comprueba componente a componente y se rechazan puntos de unión y enlaces simbólicos. Las extensiones permitidas dependen de cada origen; además, en `Explorer` solo se admiten `thumbcache_*.db` e `iconcache_*.db`.

La eliminación exige que el archivo haya sido seleccionado y confirmado. Antes de borrar se abre en modo exclusivo con `FILE_FLAG_OPEN_REPARSE_POINT`, se comprueban tipo, tamaño, fecha de modificación, fecha de creación, atributos (no sistema, solo lectura ni punto de unión), número de enlaces igual a uno y ruta final obtenida del propio identificador. Solo entonces se marca para eliminación con `SetFileInformationByHandle` sobre ese mismo identificador, evitando condiciones de carrera con el nombre. Los archivos en uso, modificados o protegidos se omiten y se contabilizan. La eliminación es permanente: la papelera no se vacía desde PULZEH.

### Prioridad y modo eficiencia

`Prioridad::reducir` y `Eficiencia::activar` rechazan PIDs del sistema (≤ 4), el propio proceso, procesos de otra sesión, procesos críticos (`IsProcessCritical`) y procesos cuyo instante de creación no coincide con el observado. Mantienen el identificador abierto para que el PID no pueda reutilizarse y restauran el estado original en `Drop` o al pulsar el botón correspondiente. El modo eficiencia consulta antes el estado previo y lo restaura. Si el proceso se cierra, el ajuste termina con él.

### Impulso de RAM

Solo se aplica a procesos de la misma sesión distintos del propio y de los PIDs del sistema, validando de nuevo el instante de creación con el identificador abierto. Se usa `K32EmptyWorkingSet`, que solicita a Windows reducir páginas residentes sin cerrar el proceso. No se garantiza una mejora y la interfaz lo indica.

### Cambio de plan de energía

Se consulta `powercfg.exe /list`, se validan los identificadores devueltos en esa misma consulta y se ejecuta `powercfg.exe /setactive` con el identificador elegido. El resultado se verifica volviendo a listar. Si los planes cambiaron entre medias se cancela la operación. El cambio afecta a todo el sistema y persiste.

### Gestión reversible de aplicaciones de inicio

Solo se pueden deshabilitar o rehabilitar entradas del usuario en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Antes de escribir se valida el nombre (no vacío, hasta 256 caracteres, sin NUL y sin espacios en los extremos) y se comprueba que la entrada siga existiendo en `Run`. Se guarda el valor binario original de `HKCU\...\Explorer\StartupApproved\Run` en el respaldo antes de modificarlo; deshabilitar escribe 12 bytes con primer byte 3 (estado deshabilitado reconocido por Windows), habilitar borra el valor de `StartupApproved`. Cualquier error de la API de registro se devuelve como mensaje. «Restaurar cambios de inicio» escribe de nuevo todos los valores originales (o los borra si no existían) y solo elimina el respaldo si no hubo errores. Si la escritura falla después de guardar el respaldo, el archivo permanece para poder restaurar más tarde. La interfaz exige confirmación para cada cambio y para restaurar; el cambio se aplica al iniciar sesión de nuevo. Las entradas de `HKLM`, `WOW6432Node` y las carpetas Startup se muestran pero nunca se modifican.

### Diagnóstico de seguridad de solo lectura

La tarjeta de seguridad de Preferencias consulta `OpenSCManagerW`/`OpenServiceW`/`QueryServiceStatus` para `WinDefend` y `mpssvc`, y lee valores del registro (`Real-Time Protection`, recuento de exclusiones de Defender, `EnableFirewall` por perfil y `EnableLUA` de UAC) con `RegOpenKeyExW`/`RegQueryValueExW`/`RegQueryInfoKeyW` y `KEY_READ`. No escribe en el registro, no cambia servicios ni protecciones y no interroga el Centro de seguridad por COM (los antivirus/firewalls de terceros se indican como no consultados).

### Búsqueda de duplicados

Solo lee metadatos y contenido de la carpeta elegida. No borra, mueve ni renombra archivos. Omite enlaces simbólicos, puntos de unión, atributos sin conexión y del sistema, y no sigue reparse points; abre archivos de solo lectura y abre identificadores con `FILE_READ_ATTRIBUTES` para detectar enlaces duros. Límites de 120 000 entradas, 8 000 candidatos, 256 MiB comparados y 15 s, con pila máxima de 64 niveles.

### Otras utilidades del sistema

PULZEH no borra la papelera ni cachés ajenas; para esas tareas abre Configuración o utilidades de Windows. El vaciado de DNS es una acción explícita con `ipconfig.exe /flushdns` y muestra el antes y el después. El botón para abrir el liberador de disco usa `cleanmgr.exe` del sistema.

## Ejecución de procesos externos

No se usa `cmd.exe`, PowerShell, WMI, CIM ni intérpretes de comandos. Los únicos procesos que se lanzan en producción son utilidades incluidas en Windows, con argumentos fijos o validados y sin entrada libre del usuario:

- `explorer.exe` (por nombre, resuelto por Windows; en Almacenamiento, desde `%SystemRoot%`) con URIs `ms-settings:` o `shell:` fijas, o rutas de carpeta para mostrar en el Explorador.
- `powercfg.exe` e `ipconfig.exe` desde `%SystemRoot%\System32`, con argumentos fijos o un identificador de plan validado contra la lista actual.
- `cleanmgr.exe` desde `%SystemRoot%\System32`, abierto sin argumentos desde la interfaz. Si `%SystemRoot%` no está definido, no se lanza y se muestra un aviso con la alternativa de Almacenamiento de Windows.

Salvo `explorer.exe` (que abre la interfaz de Windows), los procesos se crean con `CREATE_NO_WINDOW` (`0x08000000`). El único proceso creado desde el propio ejecutable es el auxiliar de la prueba ignorada `auxiliar_ram` durante `cargo test`.

## Memoria y código nativo

- Los bloques `unsafe` se concentran en `hardware.rs`, `sensores.rs`, `energia.rs`, `red.rs`, `rendimiento.rs`, `mantenimiento.rs`, `procesos.rs`, `inicio.rs`, `seguridad.rs`, `duplicados.rs` y `velocidad.rs`, y llevan un comentario `SAFETY` que justifica tamaños, validez de punteros y liberación de identificadores o tablas.
- Las tablas nativas (`GetIfTable2`, `GetAdaptersAddresses`), los handle de WinHTTP (envueltos en `Recurso` con `Drop`), las claves de registro, las instantáneas ToolHelp y los identificadores de proceso, disco, batería, ICMP y PDH se liberan en todas las rutas. Cuando una lectura falla se devuelve `None` o una lista vacía, sin pánicos.
- `WinVerifyTrust` consulta la firma en caché local (`WTD_CACHE_ONLY_URL_RETRIEVAL`, `WTD_REVOKE_NONE`) y cierra siempre el estado de verificación con `WTD_STATEACTION_CLOSE`; no genera tráfico de red al abrir el detalle de un proceso.
- En código de producción en tiempo de ejecución no quedan `unwrap()`/`expect()` sobre datos externos. Los dos `expect` restantes son los PNG de icono y logotipo incrustados en tiempo de compilación, garantizados por el proceso de compilación (`build.rs` usa `expect` solo durante la compilación). El único `unwrap` sobre una colección se eliminó al revisar el gráfico de Inicio.
- Los límites de tiempo y entradas evitan recorridos sin fin en árboles de archivos: 100 000 entradas o 15 s en archivos grandes, 120 000/8 000/256 MiB/15 s en duplicados, 50 000 u 8 s en temporales, 256 entradas de inicio, 48 niveles de pila (64 en duplicados), 128 adaptadores, 64 KiB de prefijo comparado, 100 resultados grandes, 100 acciones de historial y 20 filas por página en Procesos. Los campos de historial se recortan a 600 caracteres y los nombres de acción a 120.

## Dependencias

Auditoría con `cargo audit` sobre `Cargo.lock` (402 paquetes, 23-12-2026):

- **Vulnerabilidades conocidas:** 0. Se corrigió RUSTSEC-2026-0592 actualizando `url` de 2.5.8 a 2.5.9 (dependencia transitiva de `webbrowser`/`eframe`); `form_urlencoded` se actualizó a 1.2.3 como consecuencia de la resolución.
- **Avisos de mantenimiento sin actualización fija:** `paste` 1.0.15, `ttf-parser` 0.25.1, `zbus_names` 4.3.5, `zvariant` 5.15.1 y `zvariant_derive` 5.15.1. Proceden de dependencias transitivas de `eframe`/`egui` y no tienen versión corregida disponible. Se revisarán cuando el ecosistema publique actualizaciones.
- **Paquetes marcados como retirados (yanked) en el registro:** `owned_ttf_parser` 0.25.1, `pin-project-lite` 0.2.17 y `serde`, `serde_core`, `serde_derive` 1.0.229. `cargo audit` los muestra como avisos, no como vulnerabilidades; `--locked` garantiza que las compilaciones usan exactamente las versiones probadas.

Características acotadas: `sysinfo` solo activa `system`, `disk` y `network` (sin sensores WMI); `windows-sys` declara únicamente las APIs nativas utilizadas. El perfil release elimina símbolos con `strip` y usa `panic = "abort"`.

## Recomendaciones de uso

- Revisa siempre la lista y la confirmación antes de eliminar archivos; la acción es permanente.
- Evita activar prioridad reducida o modo eficiencia en aplicaciones críticas para tu trabajo y restáuralos si notas lentitud.
- La prueba de velocidad envía 5 MB de descarga y 1 MB de subida a `speed.cloudflare.com`; úsala solo si aceptas ese consumo de datos. El análisis de duplicados no borra nada: revisa las carpetas antes de decidir manualmente.
- Deshabilitar una entrada de inicio no la elimina de `Run`: guarda el estado original en el respaldo y puede restaurarse desde la propia tarjeta. Si dudas, restaura los cambios antes de desinstalar o limpiar PULZEH manualmente.
- La ausencia de temperaturas de CPU/GPU o de salud SMART significa que Windows o el firmware no las exponen; no instales controladores de terceros solo para obtenerlas.
- Ejecuta `cargo audit` periódicamente y actualiza dependencias con revisión de cambios.
