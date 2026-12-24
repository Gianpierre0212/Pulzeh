# PLAN MAESTRO — PULZEH 2.0

## Revisión de PULZEH 2.0.0 hasta 451abd4

Las marcas antiguas documentan entregas anteriores. Para esta revisión, el estado se basa en el código, las pruebas y la medición de RENDIMIENTO.md.

| Área | Implementado | Alcance pendiente de validación o ampliación |
|---|---|---|
| Hardware y rendimiento | Inventario compartido, batería asíncrona, SMBIOS, protección contra consultas repetidas | Carga total de Windows en varias máquinas, RAM por debajo de 100 MB y prueba prolongada |
| Optimización | Cinco muestras, siete revisiones por perfil, comparación entre revisiones, RAM individual o por selección, prioridad y eficiencia | Plan guiado con controles individuales. No hay una ejecución global desatendida |
| Red | Pruebas de router y DNS, Wi-Fi, UDP local y bytes TCP disponibles | Medición de bytes UDP, conexiones con EStats inactivo y cambio automático reversible de servidores DNS |
| Almacenamiento | Doce categorías, cancelación entre archivos y eliminación individual de duplicados verificados | Prueba manual con carpetas redirigidas, perfiles secundarios de navegadores y distintas unidades |
| Asistente y sensores | Reglas locales, tendencias y proveedores opcionales | Compatibilidad con equipos sin sensores publicados y validación en más modelos |
| Entrega | Ejecutable local, revisión estática, pruebas unitarias, auditoría y recorrido de consumo | Matriz visual completa por escala y tema, pruebas autorizadas sobre configuración real, firma y distribución |

## Referencia histórica anterior a esta revisión

Documento vivo para reanudar el trabajo. Todas las cifras son mediciones reales de esta máquina de desarrollo (Windows 11 26300, AMD Ryzen 7 170, 8 núcleos / 16 lógicos, 16 GB RAM, 125 % de escala). El ejecutable base es `target/release/PULZEH.exe` (versión 1.0.0, commit 43aee3b).

## FASE 0 — Inventario, análisis y mediciones iniciales ✅

### Estado inicial del repositorio
- Rama `main`, árbol limpio, 16 commits locales por delante de `origin/main` (último `43aee3b`).
- 18 archivos en `src/`; `src/interfaz/panel_principal.rs` (76 KB) y `src/interfaz/panel_principal/inicio.rs` (58 KB) concentran la mayoría de la interfaz.
- Dependencias: eframe 0.33 (Glow por defecto), egui_plot 0.34, sysinfo 0.37 (system, disk, network, component), windows-sys 0.61.
- `build.rs` incrusta icono y recursos con `rc.exe`; logotipos originales en `assets/logos`.
- Pruebas iniciales: 13 superadas, 1 ignorada (`auxiliar_ram`). Aviso de compilación en la suite de pruebas (revisado en Fase 13).

### Mediciones iniciales (release, 16 hilos lógicos, % de capacidad total)
| Escenario | PULZEH CPU media / máx / p95 | CPU sistema media / máx | CPU PowerShell+WMI media / máx | RAM residente media / máx | Memoria privada media | Hilos máx | Handles máx |
|---|---|---|---|---|---|---|---|
| Inicio (20 s) | 0,21 % / 2,73 % / 1,56 % | 3,3 % / 9,7 % | 0,59 % / 1,95 % | 134,4 / 137,9 MB | 110,4 MB | 20 | 417 |
| Hardware (60 s) | 0,15 % / 2,34 % / 1,17 % | 4,1 % / 27,5 % | 2,30 % / **42,19 %** | 133,0 / 133,6 MB | 106,3 MB | 18 | 432 |
| Inicio enfocado (animación 60 FPS) | 0,98 % / 1,95 % / 1,56 % | 3,3 % / 6,3 % | 0,54 % / 0,78 % | 134,8 / 135,0 MB | 112,8 MB | 12 | 414 |
| Cambios repetidos de vista | 1,01 % / 1,95 % / 1,95 % | 3,3 % / 7,7 % | 0,54 % / 0,78 % | 135,2 / 135,2 MB | 113,6 MB | 12 | 414 |

- Tamaño del ejecutable base: 6 711 296 bytes (6,71 MB).
- Tiempo de inicio: pendiente de medir con precisión (se medirá en Fase 2/14).
- Durante 60 s en Hardware se lanzaron 5 procesos `powershell.exe` nuevos y 5 `conhost.exe`.
- Picos periódicos cada ~18 s (15 s tras terminar la consulta anterior) con CPU externa de 16,8 % del total (≈ 2,7 núcleos) durante ~2 s.

### Causa raíz identificada (Fase 1)
1. `src/sistema/mantenimiento.rs::temperaturas()` lanzaba `powershell.exe` cada 15 s mientras Hardware o la herramienta Temperaturas estaban visibles. El script ejecutaba 5 consultas CIM/WMI: proveedores `LibreHardwareMonitor`/`OpenHardwareMonitor`, `MSAcpi_ThermalZoneTemperature`, `Win32_PerfFormattedData_Counters_ThermalZoneInformation` y `Get-PhysicalDisk | Get-StorageReliabilityCounter`. Medición aislada en esta máquina: `Get-PhysicalDisk` + contador de fiabilidad = 1 529 ms; el resto 27–385 ms; a ello se suma el arranque de PowerShell y `conhost`.
2. Al entrar por primera vez en Hardware se lanzaba otro `powershell.exe` con `Get-CimInstance Win32_VideoController`.
3. `src/sistema/muestreo.rs` creaba un nuevo `Components::new_with_refreshed_list()` (consulta WMI `MSAcpi_ThermalZoneTemperature` con conexión COM nueva) y un nuevo `Disks::new_with_refreshed_list()` cada 3 s mientras Hardware estaba visible, además de `refresh_cpu_frequency()`.
4. La animación decorativa de Inicio repintaba a 60 FPS siempre que la ventana tenía foco, consumiendo ~1 % de CPU total (≈ 16 % de un núcleo) en reposo.

## FASE 1 — Corregir consumo de CPU al entrar en Hardware ✅
- [x] Medición inicial, instrumentación por fases y causa raíz.
- [x] Retirar PowerShell/CIM de GPU, temperaturas y disco; usar registro de Windows y APIs nativas (IOCTL de almacenamiento).
  - Nuevo `src/sistema/hardware.rs`: adaptadores gráficos desde el registro (`DriverDesc`/`DriverVersion`, 0 ms) y discos físicos por `IOCTL_STORAGE_QUERY_PROPERTY` (modelo, bus NVMe/SATA, SSD/HDD, temperatura 40–41 °C real, salud cuando Windows la expone). Capacidad física puede no estar disponible sin permisos de lectura; los volúmenes lógicos sí muestran capacidad.
  - Nuevo `src/sistema/sensores.rs`: temperaturas nativas de almacenamiento; sin PowerShell ni WMI. CPU/GPU se muestran como "No disponible" si Windows no las expone.
  - Eliminado `Components` (WMI `MSAcpi_ThermalZoneTemperature` con `WBEM_INFINITE`) del hilo de muestreo y del estado de la aplicación; función `component` retirada de sysinfo.
  - `Disks` se refresca como máximo cada 10 s y solo en Hardware/Almacenamiento (o bajo petición); frecuencia de CPU cada 10 s en Hardware.
- [x] Medición posterior (60 s en Hardware, release):
  - PULZEH CPU media 0,16 % / máx 2,73 % / p95 0,78 %; RAM residente 120,8 MB; hilos 18; handles 414.
  - CPU sistema media 2,8 % / máx 13,6 %; CPU PowerShell+WMI media 0,54 % / máx 1,95 % (sin procesos nuevos de PULZEH).
  - Frente al pico base de 42,19 % de CPU externa y 5 PowerShell + 5 conhost por minuto, desaparece el pico periódico.
- [x] Repetir la medición ≥ 10 veces en Fase 14 para la tabla comparativa final: 10 ciclos, Hardware SYS 2,2 % / máx 14,4 %; EXT 0,84 % / máx 2,34 %; sin procesos auxiliares nuevos; detalles en `RENDIMIENTO.md`.

## FASE 2 — Reducir consumo de CPU, GPU y RAM ✅
- [x] Detección de portátil con `CallNtPowerInformation(SystemBatteryState)`: la batería solo se consulta y muestra con `BatteryPresent`. Nuevo `src/sistema/energia.rs` con porcentaje, carga/descarga, tiempo restante y capacidades en mWh (solo si Windows las expone). El script `medir.ps1` registra energía únicamente si detecta batería.
- [x] `Vec::remove(0)` sustituido por `VecDeque` acotado en historiales de CPU, RAM y GPU.
- [x] Animación decorativa de Inicio limitada inicialmente a 30 FPS (33 ms) y ajustada a 20 FPS (50 ms) tras las mediciones de Fase 14; pausada al perder foco, minimizar, reducir movimiento o modo ahorro.
- [x] Hilo de GPU pausado cuando la ventana está minimizada o la vista no muestra el motor gráfico; al reanudar descarta el intervalo pausado.
- [x] Perfil `release`: `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
- [x] Medición tras Fase 2 (laptop, AC 88 % cargando):
  - Ejecutable: **4 874 240 bytes (4,87 MB)** frente a 6 711 296 bytes iniciales (**−27,4 %**).
  - Inicio (20 s): PULZEH CPU 0,21 % / máx 2,73 %; WS 112,9 MB; Priv 101,4 MB; hilos 18; handles 415. SYS 3,2 % / 8,2 %.
  - Hardware (30 s): PULZEH CPU 0,19 % / máx 2,34 % / p95 1,17 %; WS 113,2 MB; Priv 99,5 MB; hilos 17; handles 418. SYS 3,4 % / 9,2 %.
  - Cambios repetidos de vista: PULZEH CPU 0,17 % / máx 2,34 %; SYS 2,8 % / 5,8 %; sin procesos auxiliares nuevos.

## FASE 3 — Arquitectura, estabilidad y concurrencia ✅
- [x] Nuevos módulos `sistema/hardware.rs`, `sistema/sensores.rs` y `sistema/energia.rs` (nativos y testeables).
- [x] Cola compartida `sistema/trabajos.rs` con 3 trabajadores fijos y resultado por canal: limpieza, impulso de RAM, diagnóstico de red, planes de energía, escaneo de temporales e inventario de hardware ya no crean un hilo por operación. Los canales de muestreo siguen acotados a 1 y las pantallas evitan duplicar trabajos; al cerrar la app los hilos de monitorización y GPU terminan al cerrarse sus canales.
- [x] Todos los bloques `unsafe` (hardware, sensores de energía, red, rendimiento, mantenimiento) llevan comentario `SAFETY` con la justificación de validez, tamaños y liberación de recursos. Pruebas nuevas de la cola de trabajos: 21 superadas, 1 ignorada (`auxiliar_ram`).

## FASE 4 — Monitorización y precisión de datos ✅
- [x] Hardware: CPU y núcleos lógicos, RAM, GPU desde registro de Windows, volúmenes lógicos, discos físicos con interfaz, tipo, **capacidad explícita como "No disponible"** si Windows no la expone, temperatura y salud con "No disponible" cuando faltan, y batería en portátiles.
- [x] Sensores: nueva estructura `Sensor { origen, nombre, valor }`; la interfaz muestra el origen explícito ("Almacenamiento · IOCTL nativo") y distingue "No disponible" para CPU/GPU si Windows no los expone.
- [x] Batería cacheada en `Centro` y refrescada cada 5 s solo si `CallNtPowerInformation` confirma batería; la interfaz ya no llama a APIs de energía en cada repintado.
- [x] Procesos: nuevo `sistema/procesos.rs::ruta_ejecutable` con `QueryFullProcessImageNameW`; la ruta se consulta una sola vez al abrir el detalle del proceso seleccionado y se cachea por PID e instante de inicio, sin coste por muestra. Pruebas: 23 superadas, 1 ignorada.

## FASE 5 — Optimización avanzada de RAM y procesos ✅
- [x] Salvaguardas revisadas: `recortar`, prioridad y modo eficiencia exigen PID distinto del propio y del sistema, misma sesión, instante de creación coincidente y proceso no crítico (`IsProcessCritical`). Los handles se mantienen abiertos para no actuar sobre otro proceso que reutilice el PID y se cierran siempre.
- [x] Modo eficiencia (EcoQoS) con `SetProcessInformation(ProcessPowerThrottling, EXECUTION_SPEED)`: consulta el estado previo con `GetProcessInformation`, lo restaura al desactivar o cerrar PULZEH y rechaza procesos protegidos o sin permisos. Botón en el detalle del proceso, incompatible mientras la prioridad esté reducida. Pruebas de rechazo de autocambio y cambio de instante de inicio añadidas.

## FASE 6 — Limpieza profunda y almacenamiento ✅
- [x] Nueva categoría segura "Caché de miniaturas" (`%LOCALAPPDATA%\Microsoft\Windows\Explorer`, solo `thumbcache_*.db` e `iconcache_*.db`), con validación de ruta, atributos, tamaño, fechas y enlaces antes de eliminar; los archivos en uso se omiten.
- [x] Análisis de almacenamiento del perfil: el escaneo de solo lectura contabiliza archivos y bytes por tipo (documentos, imágenes, vídeos, audio, comprimidos, instaladores, código/datos y otros) y muestra barras de proporción reales junto a los archivos grandes. Pruebas de clasificación y composición añadidas: 25 superadas, 1 ignorada.

## FASE 7 — Internet y red ✅
- [x] Diagnóstico de conexión ampliado con datos reales: dirección IP y tiempo de resolución DNS, latencia TCP al puerto 443 de Microsoft y latencia ICMP a 1.1.1.1 con `IcmpSendEcho` (si el firewall bloquea ICMP se indica, sin estimar). El vaciado de DNS sigue siendo acción explícita con `ipconfig /flushdns` y se muestra el antes/después.
- [x] Consumo por aplicación limitado a lo verificable: conexiones TCP activas por proceso (no bytes, indicado en la interfaz), agrupadas y ordenadas de mayor a menor número de conexiones. Pruebas de cálculo de velocidades y de interfaces nuevas añadidas: 27 superadas, 1 ignorada.

## FASE 8 — Hardware, temperaturas, batería y energía ✅
- [x] Batería ampliada con la interfaz nativa de batería (`CM_Get_Device_Interface_List_SizeW`/`ListW` + `IOCTL_BATTERY_QUERY_TAG`/`IOCTL_BATTERY_QUERY_INFORMATION`): capacidad de diseño, capacidad llena actual, carga restante, ciclos y salud estimada por capacidad, con aviso de que Windows puede limitar la carga máxima.
- [x] Verificación real en esta laptop: diseño 63 041 mWh, máximo actual 58 247 mWh, restante 54 471 mWh, 73 ciclos, 94 % cargando. Si el firmware no expone diseño/ciclos se muestra "no disponibles". Pruebas: 28 superadas, 1 ignorada.

## FASE 9 — Inicio y herramientas adicionales ✅
- [x] Nuevo `sistema/inicio.rs`: inventario de solo lectura de aplicaciones de inicio desde claves `Run` (usuario, equipo y 32 bits) y carpetas Startup del menú Inicio, con límite de 256 entradas y lectura asíncrona en la cola de trabajos.
- [x] Tarjeta "Aplicaciones de inicio" en Herramientas con nombre, ámbito, origen y comando; botón para administrarlas en Configuración de Windows (`ms-settings:startupapps`) y volver a leer. PULZEH no modifica entradas del registro ni archivos de inicio. Pruebas: 29 superadas, 1 ignorada.

## FASE 10 — Asistente inteligente y diagnóstico general ✅
- [x] Cada respuesta del asistente adjunta evidencia real de la muestra: picos de CPU/RAM, correlación de Pearson entre ambos solo con ≥ 6 muestras y variación, coincidencias sobre el umbral, proceso con más CPU (normalizado por núcleos lógicos) y con más RAM, estado de red y batería con su salud cuando existe. Sin datos suficientes se indica explícitamente en lugar de estimar.
- [x] En Inicio, si la consulta se hace sin muestra de procesos, se solicita una muestra con procesos y la respuesta se completa automáticamente al llegar (caduca a los 10 s). Pruebas de evidencia, correlación y ausencia honesta de datos añadidas: 32 superadas, 1 ignorada.

## FASE 11 — Rediseño integral de interfaz ✅
- [x] Barra lateral con navegación agrupada en tres secciones etiquetadas: Principal (Inicio, Rendimiento), Equipo (Hardware, Procesos, Almacenamiento) y Gestión (Herramientas, Preferencias). En ventanas bajas el modo compacto oculta las etiquetas sin perder los accesos.
- [x] Estado vacío unificado (`estado_vacio`) para listas sin resultados o sin datos: discos físicos no expuestos, búsqueda de procesos sin coincidencias, adaptadores de red, conexiones TCP e historial de alertas.
- [x] Modo claro/oscuro revisado en todos los widgets personalizados: no quedan colores de texto fijos fuera de la paleta; el botón de acción destructiva es rojo con texto blanco en ambos temas y la prueba de contraste WCAG AA (≥ 4,5:1) cubre texto y acentos sobre los tres fondos en ambos temas. Pruebas: 32 superadas, 1 ignorada.

## FASE 12 — Animaciones, fluidez y accesibilidad ✅
- [x] Animación de Inicio limitada a 20 FPS (50 ms) y en pausa con movimiento reducido, modo ahorro, ventana minimizada o sin foco; transiciones de tarjetas desactivadas con \"Reducir movimiento\".
- [x] Accesibilidad: atajos de teclado Alt+1…Alt+7 para cambiar de sección (desactivados mientras hay un modal abierto), activación con Enter/Espacio y anillo de foco visible en navegación lateral, tarjetas de herramientas y filas de procesos; información accesible (`widget_info`) en filas de procesos y tooltips con el atajo en cada sección. Pruebas: 32 superadas, 1 ignorada.

## FASE 13 — Auditoría de seguridad y dependencias ✅
- [x] `cargo audit`: corregida la vulnerabilidad RUSTSEC-2026-0592 (`url` 2.5.8 → 2.5.9, arrastrada por `webbrowser`/`eframe`); quedan solo avisos de mantenimiento/yanked en dependencias transitivas sin versión corregida disponible (`paste`, `ttf-parser`, `zbus_names`, `zvariant`, `owned_ttf_parser`, `pin-project-lite`, `serde` 1.0.229), documentados en `SEGURIDAD.md`.
- [x] Revisados `unsafe` (todos con comentario `SAFETY`), `unwrap`/`expect` (solo queda `expect` sobre PNG incrustados al iniciar y se eliminó un `unwrap` en el gráfico de Inicio), comandos externos (rutas absolutas de Windows con argumentos fijos, sin shell ni entrada del usuario) y características acotadas de `sysinfo`/`windows-sys`. `cargo clippy --locked --all-targets -- -D warnings` limpio. Pruebas: 32 superadas, 1 ignorada.

## FASE 14 — Pruebas funcionales, visuales y de rendimiento ✅
- [x] Pruebas unitarias e integración: 33 superadas, 1 ignorada por diseño (`auxiliar_ram`), 0 fallidas; nuevas pruebas de formato decimal y ruta del proceso propio. Cadena completa superada: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo audit` (0 vulnerabilidades, 10 avisos documentados) y `cargo build --release --locked`.
- [x] Capturas reales con `PrintWindow` en temas claro y oscuro, tamaños 1260×760, 1360×800 y 1024×620 lógicos (escala 125 %) en `docs/capturas/`: Inicio claro, Hardware oscuro, Inicio oscuro en modo compacto, Procesos claro y Preferencias oscuro. Se corrigió el script para ajustar al área de cliente lógica y se repitieron todas.
- [x] Medición final de 10 ciclos completos (1 670 muestras): Hardware PULZEH 0,20 %, SYS 2,2 % / máx 14,4 %, EXT 0,84 % / máx 2,34 %, WS 111,7 MB, Priv 99,9 MB, 19 hilos, 418 handles; sin procesos `powershell`/`pwsh`/`WMIC`/`conhost` nuevos en Hardware. Base 1.0.0: SYS 4,1 % / máx 27,5 %, EXT 2,30 % / máx 42,19 %, WS 133,0 MB, Priv 106,3 MB, 18 hilos, 432 handles.
- [x] Ajuste tras medición: la animación de Inicio a 30 FPS consumía 1,8 % en VueltaInicio (base 0,98 %); se fijó a 20 FPS (50 ms) y la tanda final dio 1,02 % en VueltaInicio y 1,03 % en TrasCambios (base 0,98 % y 1,01 %). Prueba directa de sensibilidad: 1,39 % / 0,86 % / 0,61 % / 0,38 % con 33 / 50 / 66 / 100 ms.
- [x] Ejecutable final: 4 987 392 bytes (base 6 711 296; −25,7 %). Validación de `%SystemRoot%` antes de lanzar `cleanmgr.exe`; pruebas ejecutadas sobre el release final.

## FASE 15 — Documentación y versión estable ✅
- [x] `README.md` actualizado a 2.0.0; nuevos `ARQUITECTURA.md`, `RENDIMIENTO.md`, `SEGURIDAD.md`, `FUNCIONALIDADES.md`, `PRUEBAS.md`, `REGISTRO_DE_CAMBIOS.md` y este plan actualizado.
- [x] Versión `2.0.0` en `Cargo.toml` y `Cargo.lock`; commits locales en español, sin publicar en GitHub. Árbol de trabajo revisado y estado final documentado.

## FASE 16 — Perfiles de uso ✅
- [x] Nuevo `sistema/perfiles.rs` con `Perfil` (Equilibrado, Juegos, Trabajo y desarrollo, Ahorro de batería, Personalizado), índice reversible y descripciones honestas. Solo ajustan el intervalo de muestreo (1 s o 3 s) y la pausa de la animación de Inicio; no modifican servicios, registro, energía ni red de Windows.
- [x] Selector en Preferencias y quinto valor persistido en `Pulzeh-preferencias.txt`. La animación de Inicio respeta el perfil. Pruebas de índice, límites, intervalo y pausa.

## FASE 17 — Historial local de acciones ✅
- [x] Nuevo `sistema/historial.rs`: hasta 100 entradas en `%LOCALAPPDATA%\Pulzeh-historial.tsv` con fecha UTC, acción, resultado, estado anterior/posterior, duración real en ms y marca de reversible. Carga, guardado, limpieza, exportación CSV/JSON con escapado y validación de ruta absoluta.
- [x] Registro automático de limpieza (duración real del trabajo), diagnóstico/vaciado DNS (duración real), impulso de RAM (duración real), prueba de velocidad (duración real de WinHTTP), prioridad y eficiencia (activar y restaurar) y cambios/restauración de inicio. Tarjeta en Preferencias con exportación CSV/JSON y vaciado.

## FASE 18 — Almacenamiento avanzado y duplicados ✅
- [x] `sistema/utilidades.rs`: reparto de bytes por tipo y por carpeta de primer nivel (12 mayores), además de archivos grandes.
- [x] Interfaz de Almacenamiento con treemap proporcional por tipo y lista de carpetas con más peso.
- [x] Nuevo `sistema/duplicados.rs`: detección exacta por tamaño, prefijo de 64 KiB con huella FNV-1a, confirmación byte a byte y presupuesto de 256 MiB; enlaces duros separados con `CreateFileW` + `GetFileInformationByHandle`; límites 120 000 entradas / 8 000 candidatos / 15 s, pila 64, omisión de enlaces, puntos de unión, offline y sistema, exclusión de vacíos y cancelación. Nunca borra archivos. Tarjeta en Almacenamiento con hasta 50 grupos, recuento de enlaces duros/omitidos y «Ver carpeta». Pruebas con archivos temporales propios (idénticos, prefijo distinto, enlaces duros, cancelación y raíz inexistente).

## FASE 19 — Red ampliada y prueba de velocidad ✅
- [x] `sistema/red.rs`: `MuestraIcmp` con 6 intentos, pérdida porcentual y jitter (diferencia media absoluta entre RTT consecutivos); `AdaptadorDetallado` con IPv4, IPv6, puerta de enlace, DNS, MTU, MAC, estado, tipo y velocidad negociada mediante `GetAdaptersAddresses` bajo demanda (hasta 128 adaptadores).
- [x] Interfaz de Reparar DNS y red con lectura explícita de adaptadores y aviso de los datos mostrados.
- [x] Nuevo `sistema/velocidad.rs`: prueba WinHTTP nativa a `speed.cloudflare.com` (HTTPS sin proxy, timeouts 5/5/10/15 s, `GET /__down?bytes=5000000`, `POST /__up` de 1 MB) con handles RAII y resultado honesto si falla una mitad. Botón explícito con aviso de consumo de datos; es el único servicio externo. Prueba unitaria de formato del resumen; no se ha ejecutado de extremo a extremo en las pruebas automáticas.

## FASE 20 — Detalle de proceso y arranque medido ✅
- [x] `sistema/procesos.rs`: `DetalleProceso` ampliado con ruta, firma (`WinVerifyTrust` en caché local, sin red), prioridad, hilos (ToolHelp), handles, memoria privada/trabajo (`K32GetProcessMemoryInfo`) y tiempo de CPU. `tiempo_desde_arranque_ms` mide desde la creación real del proceso con `GetProcessTimes`.
- [x] Ficha de Procesos con firma, prioridad, hilos, handles, memoria y tiempo de CPU; Preferencias muestra el tiempo real del primer fotograma. Pruebas del detalle del propio proceso y del tiempo de arranque.

## FASE 21 — Inicio reversible ✅
- [x] `sistema/inicio.rs`: inventario con estado `StartupApproved` (incluida la clave `Run32` para 32 bits). Solo las entradas de usuario en `HKCU\...\Run` son editables; validación de nombre, comprobación de existencia, respaldo del valor original en `%LOCALAPPDATA%\Pulzeh-inicio-respaldo.tsv`, deshabilitar con byte 3 y habilitar borrando el valor; restauración completa que elimina el respaldo solo si no hubo errores. Las entradas del equipo y carpetas Startup siguen siendo de solo lectura.
- [x] Interfaz con confirmación por cambio y confirmación de restauración; estado del respaldo cacheado en `Utilidades`; registro en historial con duración real. Pruebas de interpretación de bytes, nombres inválidos y rechazo de entradas inexistentes sin tocar el registro.

## FASE 22 — Batería, seguridad de solo lectura y asistente ✅
- [x] Serie de batería de la sesión en `Centro` (solo portátiles, máximo 240 cambios de porcentaje/estado, muestreo cada 5 s) y tarjeta en Preferencias con estado actual, mínimo, máximo y barras.
- [x] Nuevo `sistema/seguridad.rs`: diagnóstico defensivo de solo lectura de servicios `WinDefend`/`mpssvc`, protección en tiempo real, exclusiones de Defender, firewall por perfiles y UAC; nunca modifica protecciones ni consulta terceros por COM. Tarjeta en Preferencias con origen de cada dato y «No disponible» cuando Windows lo protege. Pruebas de lectura, servicio inexistente y valor inexistente.
- [x] Asistente con palabras clave ampliadas (red/velocidad/jitter/pérdida, duplicados/inicio, energía/perfil, prioridad/eficiencia, seguridad/Defender/firewall/UAC) y orientación a la herramienta correspondiente. Se añadió `%SystemRoot%` validado para `cleanmgr.exe`.

## FASE 23 — Pulido, verificación y entrega ampliada ✅
- [x] Pulido: validación de ruta absoluta en exportación del historial, respaldo de inicio cacheado, duraciones reales en todas las acciones registradas, pruebas adicionales de prefijo distinto y perfiles.
- [x] Cadena completa superada: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (51 superadas, 1 ignorada `auxiliar_ram`, 0 fallidas), `cargo audit` (0 vulnerabilidades, 10 avisos transitivos documentados) y `cargo build --release --locked`.
- [x] Capturas actualizadas en `docs/capturas/` (5 PNG) con la interfaz ampliada y medición final de 10 ciclos con `LOCALAPPDATA` temporal; resultados reales en `RENDIMIENTO.md` y `PRUEBAS.md`.
- [x] Documentación actualizada (`README.md`, `ARQUITECTURA.md`, `FUNCIONALIDADES.md`, `SEGURIDAD.md`, `PRUEBAS.md`, `RENDIMIENTO.md`, `REGISTRO_DE_CAMBIOS.md` y este plan) y commits locales en español, sin publicar en GitHub.

## Informe de traspaso (estado al cerrar el alcance ampliado)
- Versión `2.0.0`, rama `main`, todos los cambios del alcance ampliado confirmados en commits locales en español; nada publicado en GitHub.
- Binario release final medido: `target/release/PULZEH.exe` con 5 192 192 bytes (compilado con `--locked`); base 1.0.0: 6 711 296 bytes.
- Pruebas: 52 atributos `#[test]`; ejecución normal «51 passed; 0 failed; 1 ignored» más la línea adicional «1 passed; 51 filtered out» del subproceso `auxiliar_ram`. `cargo audit`: 0 vulnerabilidades y 10 avisos transitivos permitidos y documentados.
- Mediciones finales de 10 ciclos en `RENDIMIENTO.md` (1 674 muestras, archivos temporales `ampliado_ciclo1..10.csv` fuera del repositorio, con `LOCALAPPDATA` temporal aislado): Hardware PULZEH 0,22 %, SYS 2,0 % / máx 10,9 %, EXT 0,85 % / máx 5,86 %, WS 114,1 MB, Priv 100,0 MB, 19 hilos, 420 handles, sin procesos auxiliares nuevos en Hardware (un `conhost` ajeno en Inicio del ciclo 7); VueltaInicio 0,97 % y TrasCambios 0,94 %; batería 44 % → 41 % «Descargando». En la fase Inicio la ventana estuvo enfocada en nueve ciclos (animación a 20 FPS ≈ 1 %), por lo que no es comparable con el reposo sin foco de la referencia previa.
- Verificación funcional realizada sin tocar datos personales: pruebas unitarias con archivos temporales propios, lectura real de inicio/seguridad/red/detalle de proceso, capturas con `LOCALAPPDATA` temporal y ejecutable release medido. La prueba de velocidad contra `speed.cloudflare.com` y los cambios reales de inicio en el registro del usuario NO se ejecutaron durante la verificación (la primera por privacidad/consumo de datos y los segundos para no alterar el sistema sin confirmación); están cubiertos por pruebas unitarias de formato/validación y por revisión de código.
- Limitaciones honestas: temperaturas de CPU/GPU y SMART dependen del firmware/Windows; los perfiles solo afectan a PULZEH; la seguridad no consulta terceros por COM; la gestión de inicio solo abarca `HKCU\...\Run`; los duplicados son de solo lectura y con límites; la prueba de velocidad mide un único instante y no se ejecutó en la verificación; el historial se limita a 100 entradas y puede vaciarse; el respaldo de inicio permanece hasta restaurar.
- Comandos de verificación: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo audit`, `cargo build --release --locked`.

## Limitaciones conocidas
- No hay sensores de CPU/GPU reales expuestos por ACPI en esta máquina (`MSAcpi_ThermalZoneTemperature` devuelve 0 filas). No se instalan controladores de terceros.
- Las temperaturas/estado SMART dependen del firmware y de lo que Windows exponga por IOCTL.
- No se ha publicado nada en GitHub.
