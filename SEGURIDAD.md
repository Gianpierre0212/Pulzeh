# Seguridad y privacidad de PULZEH 2.0.0

## Modelo de seguridad

PULZEH se ejecuta con los privilegios del usuario actual, sin elevar permisos ni instalar servicios o controladores. Su superficie de riesgo se reduce a cuatro áreas: lectura de datos del equipo, operaciones de mantenimiento solicitadas por el usuario, ejecución de utilidades incluidas en Windows y dependencias de terceros.

No envía telemetría ni datos a Internet. Las únicas conexiones de red se inician cuando el usuario pulsa explícitamente una prueba de diagnóstico (o al abrir una herramienta que la incluye):

- Resolución DNS de `www.microsoft.com` y conexión TCP al puerto 443.
- Eco ICMP a `1.1.1.1` con `IcmpSendEcho` (si el firewall lo bloquea se informa, sin estimar).

La apertura de páginas `ms-settings:` del propio Windows mediante `explorer.exe` es local y no genera tráfico de red por sí misma.

## Datos y privacidad

- Toda la información mostrada procede de APIs locales de Windows, `sysinfo` o del propio equipo. No hay cuentas, nube ni envío de informes.
- Las preferencias (umbral, ahorro, tema y movimiento reducido) se guardan en `%LOCALAPPDATA%\Pulzeh-preferencias.txt`.
- El historial del asistente, las alertas, los sensores y los inventarios viven solo en memoria y se descartan al cerrar la aplicación.
- El análisis de almacenamiento y el inventario de temporales son de solo lectura y no modifican archivos.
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

### Otras utilidades del sistema

PULZEH no borra la papelera ni cachés ajenas; para esas tareas abre Configuración o utilidades de Windows. El vaciado de DNS es una acción explícita con `ipconfig.exe /flushdns` y muestra el antes y el después. El botón para abrir el liberador de disco usa `cleanmgr.exe` del sistema.

## Ejecución de procesos externos

No se usa `cmd.exe`, PowerShell, WMI, CIM ni intérpretes de comandos. Los únicos procesos que se lanzan en producción son utilidades incluidas en Windows, con argumentos fijos o validados y sin entrada libre del usuario:

- `explorer.exe` (por nombre, resuelto por Windows; en Almacenamiento, desde `%SystemRoot%`) con URIs `ms-settings:` o `shell:` fijas, o rutas de carpeta para mostrar en el Explorador.
- `powercfg.exe` e `ipconfig.exe` desde `%SystemRoot%\System32`, con argumentos fijos o un identificador de plan validado contra la lista actual.
- `cleanmgr.exe` desde `%SystemRoot%\System32`, abierto sin argumentos desde la interfaz. Si `%SystemRoot%` no está definido, no se lanza y se muestra un aviso con la alternativa de Almacenamiento de Windows.

Salvo `explorer.exe` (que abre la interfaz de Windows), los procesos se crean con `CREATE_NO_WINDOW` (`0x08000000`). El único proceso creado desde el propio ejecutable es el auxiliar de la prueba ignorada `auxiliar_ram` durante `cargo test`.

## Memoria y código nativo

- Los bloques `unsafe` se concentran en `hardware.rs`, `sensores.rs`, `energia.rs`, `red.rs`, `rendimiento.rs`, `mantenimiento.rs` y `procesos.rs`, y llevan un comentario `SAFETY` que justifica tamaños, validez de punteros y liberación de identificadores o tablas.
- Las tablas nativas (`GetIfTable2`, `GetAdaptersAddresses`) y los identificadores de proceso, disco, batería, ICMP y PDH se liberan en todas las rutas. Cuando una lectura falla se devuelve `None` o una lista vacía, sin pánicos.
- En código de producción en tiempo de ejecución no quedan `unwrap()`/`expect()` sobre datos externos. Los dos `expect` restantes son los PNG de icono y logotipo incrustados en tiempo de compilación, garantizados por el proceso de compilación (`build.rs` usa `expect` solo durante la compilación). El único `unwrap` sobre una colección se eliminó al revisar el gráfico de Inicio.
- Los límites de tiempo y entradas evitan recorridos sin fin en árboles de archivos: 100 000 entradas o 15 s en archivos grandes, 50 000 u 8 s en temporales, 256 entradas de inicio, 48 niveles de pila, 100 resultados grandes y 20 filas por página en Procesos.

## Dependencias

Auditoría con `cargo audit` sobre `Cargo.lock` (402 paquetes, 23-12-2026):

- **Vulnerabilidades conocidas:** 0. Se corrigió RUSTSEC-2026-0592 actualizando `url` de 2.5.8 a 2.5.9 (dependencia transitiva de `webbrowser`/`eframe`); `form_urlencoded` se actualizó a 1.2.3 como consecuencia de la resolución.
- **Avisos de mantenimiento sin actualización fija:** `paste` 1.0.15, `ttf-parser` 0.25.1, `zbus_names` 4.3.5, `zvariant` 5.15.1 y `zvariant_derive` 5.15.1. Proceden de dependencias transitivas de `eframe`/`egui` y no tienen versión corregida disponible. Se revisarán cuando el ecosistema publique actualizaciones.
- **Paquetes marcados como retirados (yanked) en el registro:** `owned_ttf_parser` 0.25.1, `pin-project-lite` 0.2.17 y `serde`, `serde_core`, `serde_derive` 1.0.229. `cargo audit` los muestra como avisos, no como vulnerabilidades; `--locked` garantiza que las compilaciones usan exactamente las versiones probadas.

Características acotadas: `sysinfo` solo activa `system`, `disk` y `network` (sin sensores WMI); `windows-sys` declara únicamente las APIs nativas utilizadas. El perfil release elimina símbolos con `strip` y usa `panic = "abort"`.

## Recomendaciones de uso

- Revisa siempre la lista y la confirmación antes de eliminar archivos; la acción es permanente.
- Evita activar prioridad reducida o modo eficiencia en aplicaciones críticas para tu trabajo y restáuralos si notas lentitud.
- La ausencia de temperaturas de CPU/GPU o de salud SMART significa que Windows o el firmware no las exponen; no instales controladores de terceros solo para obtenerlas.
- Ejecuta `cargo audit` periódicamente y actualiza dependencias con revisión de cambios.
