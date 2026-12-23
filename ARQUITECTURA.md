# Arquitectura de PULZEH 2.0.0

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
  red.rs                    tráfico, interfaces, conexiones TCP e ICMP
  hardware.rs, sensores.rs  registro de Windows e IOCTL de almacenamiento
  energia.rs                batería y estado de alimentación
  inicio.rs                 inventario de solo lectura de aplicaciones de inicio
  procesos.rs               ruta del ejecutable bajo demanda
  rendimiento.rs            GPU (PDH), prioridad y modo eficiencia
  trabajos.rs               cola acotada de trabajadores
  asistente.rs              revisión, diagnóstico, planes de energía y temporales
  mantenimiento.rs          impulso de RAM, limpieza segura y diagnóstico de red
  utilidades.rs             búsqueda de archivos grandes y clasificación por tipo
```

La interfaz depende de `modelos` y `sistema`, pero las consultas y acciones no bloquean el repintado: se piden por canales y se recogen cuando hay resultado.

## Flujo de datos

1. `main.rs` carga la fuente Segoe UI del sistema e inicia `AplicacionPulzeh`.
2. `AplicacionPulzeh::nueva` lee las preferencias locales, el estado de batería (solo si Windows confirma que existe) y crea el primer `System`, `Networks` y `Disks`.
3. El hilo de monitorización (`sistema/muestreo.rs`) recibe `Pedido` por un `sync_channel(1)` y devuelve `Muestra` por otro `sync_channel(1)`. La capacidad de uno impide acumular trabajo cuando la ventana se minimiza o el equipo se suspende.
4. La interfaz dibuja con los últimos datos recibidos y solicita el siguiente repintado tras el intervalo activo (1 s en modo normal, 3 s en modo ahorro).
5. Las acciones largas o que pueden fallar se envían a la cola de trabajos o a un hilo propio con resultado por canal.

### Qué se refresca y cuándo

| Dato | Frecuencia | Condición |
|---|---|---|
| CPU y RAM globales, red | 1 s o 3 s (modo ahorro) | Siempre |
| Tabla de procesos | 1 s o 3 s | Procesos, Preferencias, Rendimiento, herramientas de RAM/limpieza o consulta pendiente del asistente |
| Conexiones TCP por proceso | 1 s o 3 s | Procesos y Rendimiento |
| Frecuencia de CPU y refresco de discos | Como máximo cada 10 s | Hardware, Almacenamiento o petición explícita |
| Inventario de hardware (registro e IOCTL) | Una vez por entrada en Hardware | Fuera del hilo gráfico |
| Sensores de almacenamiento | Como máximo cada 15 s | Hardware o herramienta Temperaturas |
| Batería | Como máximo cada 5 s | Solo si `CallNtPowerInformation` devuelve `BatteryPresent` |
| Motor GPU (PDH) | Continua mientras sea visible | Hilo propio; se pausa y descarta el intervalo si la ventana se minimiza o la vista no lo muestra |
| Aplicaciones de inicio | Una vez al abrir Herramientas | Cola de trabajos |
| Búsqueda de archivos grandes | Bajo demanda | Hilo propio con cancelación; 100 000 entradas o 15 s |

La tabla de procesos se libera al salir de las vistas que la usan para devolver identificadores y memoria al sistema. Los historiales de CPU, RAM, GPU y red son `VecDeque` acotados a 60 muestras.

## Concurrencia

- **Hilo gráfico:** solo dibuja, atiende eventos y coordina peticiones. Las únicas consultas directas son la ruta del ejecutable seleccionado (una vez al abrir su detalle) y la lectura de batería ya cacheada.
- **Monitor:** un único hilo propietario de `System`, `Networks` y `Disks`. Evita consultas WMI y no crea procesos auxiliares.
- **GPU:** un hilo con consulta PDH que escribe el último resultado en un canal; se pausa con un `AtomicBool` cuando no hace falta.
- **Cola de trabajos (`sistema/trabajos.rs`):** tres trabajadores fijos creados una sola vez. Atiende inventario de hardware, inicio de aplicaciones, sensores, planes de energía, impulso de RAM, limpieza, diagnóstico de red, inventario de temporales y escaneo del asistente. Cada trabajo devuelve el resultado por un `Receiver` que la interfaz consulta con `try_recv`.
- **Búsqueda de archivos grandes:** un hilo por búsqueda iniciada, cancelable con `AtomicBool` y unido al terminar. La vista desactiva el botón mientras está ocupado y al cambiar de sección se libera el estado.
- **Temporizadores de interfaz:** la animación de Inicio se limita a 20 FPS (50 ms) y solo se solicita cuando la ventana está enfocada, visible, sin movimiento reducido ni modo ahorro y sin una herramienta modal abierta. Las tareas activas solicitan repintados a 150–250 ms para recoger resultados.

## Módulos del sistema

- **`hardware.rs`:** adaptadores gráficos desde el registro de Windows (`DriverDesc`/`DriverVersion`) y discos físicos mediante `IOCTL_STORAGE_QUERY_PROPERTY`, `IOCTL_STORAGE_PREDICT_FAILURE` y consultas de capacidad. No usa PowerShell, CIM ni WMI.
- **`sensores.rs`:** temperaturas de almacenamiento con IOCTL nativo; cada lectura indica su origen. CPU y GPU se muestran como «No disponible» cuando Windows no las expone.
- **`energia.rs`:** detección de portátil con `CallNtPowerInformation(SystemBatteryState)` y lectura ampliada (`CM_Get_Device_Interface_List*`, `IOCTL_BATTERY_QUERY_TAG`, `IOCTL_BATTERY_QUERY_INFORMATION`) para diseño, carga llena, restante, ciclos y salud estimada.
- **`rendimiento.rs`:** vigilancia de GPU con PDH agrupada por motor físico; `Prioridad` y `Eficiencia` (EcoQoS) con validación de PID, instante de creación, sesión y proceso crítico, y restauración automática en `Drop`.
- **`mantenimiento.rs`:** impulso de RAM con `K32EmptyWorkingSet` sobre procesos validados; limpieza con apertura exclusiva y eliminación por identificador; diagnóstico DNS/TCP/ICMP y vaciado explícito de DNS.
- **`utilidades.rs`:** búsqueda de solo lectura en cinco carpetas del perfil, con pila limitada a 48 niveles, omisión de enlaces y atributos sin conexión, y tope de 100 resultados.
- **`inicio.rs`:** lectura acotada a 256 entradas de claves `Run` y carpetas Startup; nunca modifica el registro ni archivos.
- **`asistente.rs`:** revisión de cinco muestras de CPU/RAM y espacio libre, comparación con la revisión anterior, inventario de temporales acotado a 50 000 entradas u 8 s, y consulta/activación de planes de energía con `powercfg.exe`.

## Interfaz

La navegación lateral se agrupa en **Principal** (Inicio y Rendimiento), **Equipo** (Hardware, Procesos y Almacenamiento) y **Gestión** (Herramientas y Preferencias). En ventanas de menos de 670 px de alto se usa el modo compacto, que oculta el logotipo grande y las etiquetas de grupo sin perder accesos. Los atajos `Alt+1`…`Alt+7` cambian de sección y se desactivan mientras hay una herramienta modal abierta.

El estilo se concentra en `interfaz/estilos.rs`: paleta clara y oscura con tokens semánticos, Segoe UI del sistema con respaldo integrado y una prueba automática de contraste WCAG AA (≥ 4,5:1) sobre los tres fondos. Las tarjetas, barras, insignias y estados vacíos se comparten entre pantallas.

## Compilación y empaquetado

- `Cargo.toml` declara `eframe = "0.33"`, `egui_plot = "0.34"`, `sysinfo = "0.37"` con solo las características `system`, `disk` y `network`, y `windows-sys = "0.61"` con las características de Windows necesarias.
- El perfil `release` usa `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"` y `strip = true`.
- `build.rs` incrusta icono y recursos con `rc.exe` del Windows SDK en compilaciones `windows-msvc`.
- No hay telemetría ni servicios externos. Las preferencias se guardan en `%LOCALAPPDATA%\Pulzeh-preferencias.txt` con cuatro valores separados por espacios.
