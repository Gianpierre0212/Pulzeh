> Histórico de versiones anteriores. Para 3.0.0 consulta el [informe vigente](docs/INFORME-3.md) y la [guía](README.md).

# Arquitectura de PULZEH 2.0.0

## Revisión de PULZEH 2.0.0 hasta 451abd4

El hilo de interfaz conserva una sola consulta de inventario pendiente y reutiliza los resultados durante 15 segundos al alternar vistas. Las lecturas de disco se comparten con Temperaturas. La consulta de batería se programa aparte. El módulo proveedores.rs solo interroga WMI por petición del usuario.

La vista Optimizar usa una serie de cinco muestras y el perfil elegido. Cada entrada dirige a una herramienta con sus propias comprobaciones. Internet usa conectividad.rs para Wi-Fi, router, puertos UDP y DNS. Los contadores TCP disponibles se asocian a PID, creación del proceso y extremos de la conexión. Solo se calcula una tasa al obtener dos muestras compatibles con tiempo positivo y contadores crecientes.

La interfaz de duplicados conserva las rutas hasta que se confirme. El trabajador valida la carpeta, comprueba los dos identificadores abiertos en exclusiva y compara de nuevo. El borrado usa el mismo identificador y mantiene abierto el original.

## Referencia histórica anterior a esta revisión

PULZEH es una aplicación nativa de escritorio para Windows 10 y 11 de 64 bits. Mantiene el mismo lenguaje y motor gráfico de la versión 1.0.0 —Rust (edición 2024), `eframe`/`egui` 0.33 con el renderizador Glow— y concentra las operaciones costosas fuera del hilo que dibuja la interfaz.

## Capas

```text
src/main.rs                 arranque de eframe, icono y tamaño de ventana
src/aplicacion.rs           estado de la aplicación y bucle de actualización
src/modelos/mod.rs          Centro (preferencias, alertas, tablas) y orden estable
src/interfaz/               tema visual, componentes y paneles
  estilos.rs                paleta claro/oscuro, fuentes y contraste
  componentes.rs            barras, estados y colores de estado
  panel_principal.rs        navegación, Rendimiento, Hardware, Procesos, Preferencias
  panel_principal/inicio.rs Inicio, asistente local y herramientas modales
  panel_principal/utilidades.rs Almacenamiento y Herramientas
src/sistema/                captura de datos, acciones y trabajos en segundo plano
  muestreo.rs               hilo único de monitorización y canal de pedidos
  cpu.rs, memoria.rs        lecturas de CPU y RAM
  red.rs                    tráfico, interfaces, conexiones TCP, ICMP (jitter y pérdida) y adaptadores detallados
  hardware.rs, sensores.rs  registro de Windows e IOCTL de almacenamiento
  energia.rs                batería y estado de alimentación
  inicio.rs                 inventario de inicio y gestión reversible de HKCU\Run
  procesos.rs               detalle de proceso bajo demanda, firma WinVerifyTrust y tiempo de arranque
  rendimiento.rs            GPU (PDH), prioridad y modo eficiencia
  perfiles.rs               perfiles de uso que solo afectan a PULZEH
  historial.rs              historial local de acciones y exportación CSV/JSON
  duplicados.rs             búsqueda exacta de duplicados y enlaces duros (solo lectura)
  seguridad.rs              diagnóstico defensivo de solo lectura (Defender, firewall, UAC)
  velocidad.rs              prueba de velocidad WinHTTP contra speed.cloudflare.com
  trabajos.rs               cola acotada de trabajadores
  asistente.rs              revisión, diagnóstico, planes de energía y temporales
  mantenimiento.rs          impulso de RAM, limpieza segura y diagnóstico de red
  utilidades.rs             búsqueda de archivos grandes, tipos, carpetas y estado de duplicados/inicio
```

La interfaz depende de `modelos` y `sistema`, pero las consultas y acciones no bloquean el repintado: se piden por canales y se recogen cuando hay resultado.

## Flujo de datos

1. `main.rs` carga la fuente Segoe UI del sistema e inicia `AplicacionPulzeh`.
2. `AplicacionPulzeh::nueva` lee las preferencias locales (incluido el perfil), el historial local de acciones, el estado de batería (solo si Windows confirma que existe) y crea el primer `System`, `Networks` y `Disks`. En el primer fotograma registra el tiempo real desde la creación del proceso con `GetProcessTimes`.
3. El hilo de monitorización (`sistema/muestreo.rs`) recibe `Pedido` por un `sync_channel(1)` y devuelve `Muestra` por otro `sync_channel(1)`. La capacidad de uno impide acumular trabajo cuando la ventana se minimiza o el equipo se suspende.
4. La interfaz dibuja con los últimos datos recibidos y solicita el siguiente repintado tras el intervalo activo (1 s normal, 3 s con Ahorro o perfil Ahorro de batería). El perfil solo cambia el intervalo y si se pausa la animación de Inicio.
5. Las acciones largas o que pueden fallar se envían a la cola de trabajos o a un hilo propio con resultado por canal. Cada acción completada se registra en el historial local con su duración real.

### Qué se refresca y cuándo

| Dato | Frecuencia | Condición |
|---|---|---|
| CPU y RAM globales, red | 1 s o 3 s (Ahorro o perfil Ahorro de batería) | Siempre |
| Tabla de procesos | 1 s o 3 s | Procesos, Preferencias, Rendimiento, herramientas de RAM/limpieza o consulta pendiente del asistente |
| Conexiones TCP por proceso | 1 s o 3 s | Procesos y Rendimiento |
| Frecuencia de CPU y refresco de discos | Como máximo cada 10 s | Hardware, Almacenamiento o petición explícita |
| Inventario de hardware (registro e IOCTL) | Una vez por entrada en Hardware | Fuera del hilo gráfico |
| Sensores de almacenamiento | Como máximo cada 15 s | Hardware o herramienta Temperaturas |
| Batería | Como máximo cada 5 s | Solo si `CallNtPowerInformation` devuelve `BatteryPresent` |
| Motor GPU (PDH) | Continua mientras sea visible | Hilo propio; se pausa y descarta el intervalo si la ventana se minimiza o la vista no lo muestra |
| Aplicaciones de inicio | Una vez al abrir Herramientas | Cola de trabajos; el respaldo se lee una vez y se cachea |
| Búsqueda de archivos grandes | Bajo demanda | Hilo propio con cancelación; 100 000 entradas o 15 s |
| Duplicados exactos | Bajo demanda | Cola de trabajos con cancelación; 120 000 entradas, 8 000 candidatos, 256 MiB comparados o 15 s |
| Adaptadores detallados (IP, DNS, puerta de enlace) | Bajo demanda | Cola de trabajos |
| Diagnóstico de seguridad (solo lectura) | Bajo demanda | Cola de trabajos |
| Prueba de velocidad WinHTTP | Solo al pulsar el botón | Cola de trabajos; 5 MB descarga y 1 MB subida |
| Detalle de proceso (ruta, firma, hilos, handles, memoria) | Una vez al abrir la ficha | Hilo gráfico bajo demanda; se cachea por PID e instante |
| Historial de batería de la sesión | Máximo un punto por cambio, cada 5 s | Solo portátiles; hasta 240 puntos |

La tabla de procesos se libera al salir de las vistas que la usan para devolver identificadores y memoria al sistema. Los historiales de CPU, RAM, GPU y red son `VecDeque` acotados a 60 muestras.

## Concurrencia

- **Hilo gráfico:** solo dibuja, atiende eventos y coordina peticiones. Las únicas consultas directas son el detalle del proceso seleccionado (una vez al abrir su ficha), el registro rápido de historial al completar una acción y la lectura de batería ya cacheada.
- **Monitor:** un único hilo propietario de `System`, `Networks` y `Disks`. Evita consultas WMI y no crea procesos auxiliares.
- **GPU:** un hilo con consulta PDH que escribe el último resultado en un canal; se pausa con un `AtomicBool` cuando no hace falta.
- **Cola de trabajos (`sistema/trabajos.rs`):** tres trabajadores fijos creados una sola vez. Atiende inventario de hardware, inicio de aplicaciones, sensores, planes de energía, impulso de RAM, limpieza, diagnóstico de red, adaptadores detallados, seguridad de solo lectura, duplicados, prueba de velocidad, inventario de temporales y escaneo del asistente. Cada trabajo devuelve el resultado por un `Receiver` que la interfaz consulta con `try_recv`. La búsqueda de duplicados tiene cancelación propia (`AtomicBool`) y límites estrictos de entradas, candidatos, bytes y tiempo.
- **Búsqueda de archivos grandes:** un hilo por búsqueda iniciada, cancelable con `AtomicBool` y unido al terminar. La vista desactiva el botón mientras está ocupado y al cambiar de sección se libera el estado.
- **Temporizadores de interfaz:** la animación de Inicio se limita a 20 FPS (50 ms) y solo se solicita cuando la ventana está enfocada, visible, sin movimiento reducido ni modo ahorro y sin una herramienta modal abierta. Las tareas activas solicitan repintados a 150–250 ms para recoger resultados.

## Módulos del sistema

- **`hardware.rs`:** adaptadores gráficos desde el registro de Windows (`DriverDesc`/`DriverVersion`) y discos físicos mediante `IOCTL_STORAGE_QUERY_PROPERTY`, `IOCTL_STORAGE_PREDICT_FAILURE` y consultas de capacidad. No usa PowerShell, CIM ni WMI.
- **`sensores.rs`:** temperaturas de almacenamiento con IOCTL nativo; cada lectura indica su origen. CPU y GPU se muestran como «No disponible» cuando Windows no las expone.
- **`energia.rs`:** detección de portátil con `CallNtPowerInformation(SystemBatteryState)` y lectura ampliada (`CM_Get_Device_Interface_List*`, `IOCTL_BATTERY_QUERY_TAG`, `IOCTL_BATTERY_QUERY_INFORMATION`) para diseño, carga llena, restante, ciclos y salud estimada.
- **`rendimiento.rs`:** vigilancia de GPU con PDH agrupada por motor físico; `Prioridad` y `Eficiencia` (EcoQoS) con validación de PID, instante de creación, sesión y proceso crítico, y restauración automática en `Drop`.
- **`mantenimiento.rs`:** impulso de RAM con `K32EmptyWorkingSet` sobre procesos validados; limpieza con apertura exclusiva y eliminación por identificador; diagnóstico DNS/TCP/ICMP y vaciado explícito de DNS.
- **`utilidades.rs`:** búsqueda de solo lectura en cinco carpetas del perfil, con pila limitada a 48 niveles, omisión de enlaces y atributos sin conexión, tope de 100 resultados, reparto de bytes por tipo y por carpeta de primer nivel (12 mayores). Mantiene el estado de los trabajos de duplicados e inicio.
- **`duplicados.rs`:** recorre la carpeta elegida sin modificar archivos, agrupa por tamaño, compara un prefijo de 64 KiB con huella FNV-1a y confirma cada grupo comparando byte a byte hasta el final. Identifica enlaces duros con `CreateFileW` + `GetFileInformationByHandle` (volumen e índice) y los contabiliza aparte. Límites: 120 000 entradas, 8 000 candidatos, 256 MiB de bytes comparados y 15 s; omite enlaces, puntos de unión, archivos sin conexión y del sistema, y descarta archivos vacíos.
- **`inicio.rs`:** lectura acotada a 256 entradas de claves `Run` (usuario, equipo y 32 bits), `StartupApproved` y carpetas Startup. Solo las entradas de usuario en `HKCU\...\Run` son editables: antes de escribir comprueba que el nombre sea válido y que la entrada siga existiendo, guarda el valor binario original en `%LOCALAPPDATA%\Pulzeh-inicio-respaldo.tsv` y deshabilita escribiendo el byte 3 (o habilita borrando el valor). «Restaurar cambios» devuelve todos los valores originales y elimina el respaldo. Las entradas del equipo y las carpetas no se modifican.
- **`red.rs` (ampliación):** `muestrear_icmp` realiza hasta 6 intentos con `IcmpSendEcho`; `jitter_ms` calcula la diferencia media absoluta entre RTT consecutivos y `MuestraIcmp::perdida_porcentaje` la pérdida. `adaptadores_detallados` usa `GetAdaptersAddresses` bajo demanda para leer IPv4/IPv6, puerta de enlace, DNS, MTU, MAC, estado y velocidad de enlace.
- **`velocidad.rs`:** WinHTTP nativo sin proxy, con HTTPS y tiempos de espera (5/5/10/15 s); descarga 5 MB con `GET /__down?bytes=5000000` y sube 1 MB con `POST /__up` a `speed.cloudflare.com`. Los handles se liberan con RAII (`Drop`). Si falla una mitad se muestra «no disponible» en esa mitad y el error real, sin estimar.
- **`seguridad.rs`:** consulta de solo lectura de los servicios `WinDefend` y `mpssvc` (Administrador de servicios), valores de registro de protección en tiempo real, exclusiones de Defender, firewall por perfiles y UAC. Nunca escribe ni modifica protecciones; no interroga antivirus/firewall de terceros por COM.
- **`perfiles.rs`:** cinco perfiles que solo ajustan el intervalo de muestreo (1 s o 3 s) y la pausa de la animación de Inicio; no cambian servicios, registro, energía ni red de Windows.
- **`historial.rs`:** hasta 100 entradas en `%LOCALAPPDATA%\Pulzeh-historial.tsv` (fecha UTC, acción, resultado, estado anterior/posterior, duración real en ms y carácter reversible), exportación a CSV/JSON en `%LOCALAPPDATA%` con escapado y validación de ruta absoluta.
- **`procesos.rs` (ampliación):** el detalle incluye ruta, firma con `WinVerifyTrust` (caché local, sin comprobación de revocación en línea), prioridad, hilos con instantánea ToolHelp, handles, memoria privada y de trabajo (`K32GetProcessMemoryInfo`) y tiempo de CPU (`GetProcessTimes`); `tiempo_desde_arranque_ms` calcula el tiempo real desde la creación del proceso actual.
- **`asistente.rs`:** revisión de cinco muestras de CPU/RAM y espacio libre, comparación con la revisión anterior, inventario de temporales acotado a 50 000 entradas u 8 s, y consulta/activación de planes de energía con `powercfg.exe`. Reconoce además consultas de red/velocidad, seguridad, inicio/duplicados, energía/perfil y prioridad/eficiencia.

## Interfaz

La navegación lateral se agrupa en **Principal** (Inicio y Rendimiento), **Equipo** (Hardware, Procesos y Almacenamiento) y **Gestión** (Herramientas y Preferencias). En ventanas de menos de 670 px de alto se usa el modo compacto, que oculta el logotipo grande y las etiquetas de grupo sin perder accesos. Los atajos `Alt+1`…`Alt+7` cambian de sección y se desactivan mientras hay una herramienta modal abierta.

El estilo se concentra en `interfaz/estilos.rs`: paleta clara y oscura con tokens semánticos, Segoe UI del sistema con respaldo integrado y una prueba automática de contraste WCAG AA (≥ 4,5:1) sobre los tres fondos. Las tarjetas, barras, insignias y estados vacíos se comparten entre pantallas.

## Compilación y empaquetado

- `Cargo.toml` declara `eframe = "0.33"`, `egui_plot = "0.34"`, `sysinfo = "0.37"` con solo las características `system`, `disk` y `network`, y `windows-sys = "0.61"` con las características de Windows necesarias.
- El perfil `release` usa `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"` y `strip = true`.
- `build.rs` incrusta icono y recursos con `rc.exe` del Windows SDK en compilaciones `windows-msvc`.
- No hay telemetría. El único servicio externo es `speed.cloudflare.com`, usado solo cuando el usuario pulsa la prueba de velocidad (5 MB de descarga y 1 MB de subida). Las preferencias se guardan en `%LOCALAPPDATA%\Pulzeh-preferencias.txt` con cinco valores separados por espacios (umbral, ahorro, tema claro, movimiento reducido e índice de perfil). El historial de acciones se guarda en `%LOCALAPPDATA%\Pulzeh-historial.tsv` y el respaldo de inicio en `%LOCALAPPDATA%\Pulzeh-inicio-respaldo.tsv`.
