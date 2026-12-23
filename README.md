# PULZEH 2.0.0

Monitor local de rendimiento, diagnóstico y mantenimiento para Windows 10 y 11 de 64 bits, desarrollado en Rust con `eframe`/`egui`, `egui_plot`, `sysinfo` y APIs nativas de Windows.

PULZEH muestra solo métricas reales: cuando Windows o el firmware no exponen un dato, aparece «No disponible» en lugar de una estimación. No incluye telemetría, no se eleva a administrador y no instala controladores.

## Novedades principales de 2.0.0

- **Hardware sin PowerShell ni WMI:** adaptadores gráficos desde el registro de Windows, discos físicos y temperaturas de almacenamiento mediante IOCTL nativo. El pico periódico de CPU de la versión 1.0.0 desaparece.
- **Menos recursos:** ejecutable un 25,7 % más pequeño que en 1.0.0, historiales acotados, refresco de discos cada 10 s, tabla de procesos liberada fuera de sus vistas, motor GPU en pausa cuando no se ve y animación de Inicio limitada a 20 FPS.
- **Concurrencia acotada:** cola fija de tres trabajadores para acciones largas y canales de capacidad uno para el monitor y la GPU.
- **Nuevas funciones:** inventario de solo lectura de aplicaciones de inicio, modo eficiencia EcoQoS, caché de miniaturas en la limpieza, resumen de almacenamiento por tipo de archivo, diagnóstico de red con ICMP real y evidencia medida en el asistente.
- **Interfaz accesible:** navegación agrupada y compacta, atajos `Alt+1`…`Alt+7`, foco visible, activación por teclado, estados vacíos unificados y contraste WCAG AA en temas claro y oscuro.
- **Auditoría:** 0 vulnerabilidades en `cargo audit`; `url` actualizada a 2.5.9.

El detalle está en [REGISTRO_DE_CAMBIOS.md](REGISTRO_DE_CAMBIOS.md) y las mediciones reales en [RENDIMIENTO.md](RENDIMIENTO.md).

## Requisitos y compilación

- Windows 10 u 11 de 64 bits.
- Rust estable con objetivo MSVC x64 y el SDK de Windows 10/11 (para `rc.exe`).
- No requiere conexión a Internet para funcionar; solo para compilar dependencias o actualizar la auditoría.

```powershell
cargo run --release --locked
cargo test --locked
cargo build --release --locked
```

El ejecutable queda en `target/release/PULZEH.exe`. Para la cadena completa de calidad:

```powershell
cargo fmt --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo audit
cargo build --release --locked
```

`build.rs` incrusta el icono y los recursos de Windows con `rc.exe`.

## Vistas

| Vista | Atajo | Qué ofrece |
|---|---|---|
| **Inicio** | `Alt+1` | Portada animada, revisión de cinco muestras de CPU/RAM/espacio, tarjetas en vivo, herramientas y asistente local con evidencia medida. |
| **Rendimiento** | `Alt+2` | CPU y RAM con estado, últimas 60 muestras y gráficas, tráfico de red y detalle de adaptadores. |
| **Hardware** | `Alt+3` | Procesador y núcleos lógicos, RAM, sistema operativo, gráficos del registro, volúmenes, discos físicos, sensores y batería en portátiles. |
| **Procesos** | `Alt+4` | Búsqueda por nombre o PID, filtro TCP, orden por columnas, orden estable, detalle con ruta bajo demanda, prioridad reducida y modo eficiencia. |
| **Almacenamiento** | `Alt+5` | Unidades, archivos grandes por umbral y carpeta, resumen por tipo y acceso a Configuración y papelera. |
| **Herramientas** | `Alt+6` | Accesos a Configuración de Windows, aplicaciones de inicio de solo lectura y estado de batería. |
| **Preferencias** | `Alt+7` | Tema, movimiento reducido, intervalo 1 s/3 s, umbral de alerta, historial de alertas y copia de muestras. |

La barra lateral se agrupa en **Principal** (Inicio, Rendimiento), **Equipo** (Hardware, Procesos, Almacenamiento) y **Gestión** (Herramientas, Preferencias). En ventanas de menos de 670 px de alto se compacta sin ocultar accesos. `Alt+1`…`Alt+7` se desactivan con un diálogo modal abierto.

## Herramientas de Inicio

- **Limpiar disco:** inventario de solo lectura de temporales y cachés del perfil local, con categorías, filtro, selección por archivo, confirmación por páginas y eliminación segura de archivos que no hayan cambiado. Incluye caché de miniaturas (`thumbcache_*.db` e `iconcache_*.db`).
- **Impulso de RAM:** reduce páginas residentes de hasta 25 procesos elegidos sin cerrarlos y muestra el cambio medido a los dos segundos, sin garantizar mejoras.
- **Reparar DNS:** mide resolución DNS, conexión TCP a `www.microsoft.com:443` e ICMP real a `1.1.1.1`; el vaciado de DNS es explícito y muestra antes y después.
- **Temperaturas:** sensores de almacenamiento por IOCTL con origen visible; CPU y GPU solo si Windows las expone.
- **Plan de energía:** lista y cambia planes con `powercfg.exe`, valida el identificador y permite volver al plan anterior durante la sesión.
- **Aplicaciones de inicio:** lee claves `Run` y carpetas Startup sin modificarlas y abre la pantalla de inicio de Windows.

## Seguridad y privacidad

- Las operaciones dañinas están acotadas por rutas canónicas, validación del archivo abierto y confirmación explícita; la eliminación es permanente y los archivos en uso se omiten.
- Prioridad reducida y EcoQoS rechazan procesos críticos, propios, de otra sesión o con PID reutilizado, y restauran el estado al salir.
- Los únicos comandos externos son utilidades de Windows (`explorer.exe`, `powercfg.exe`, `ipconfig.exe`, `cleanmgr.exe`) con argumentos fijos o validados y sin intérprete de comandos.
- Las únicas conexiones de red las inicia el usuario al pulsar una prueba de diagnóstico.
- Las preferencias se guardan en `%LOCALAPPDATA%\Pulzeh-preferencias.txt`; el resto de datos vive en memoria.

Consulta [SEGURIDAD.md](SEGURIDAD.md) para el detalle de salvaguardas y avisos de dependencias.

## Documentación

- [PLAN_MAESTRO.md](PLAN_MAESTRO.md): estado y decisiones del proyecto fase por fase.
- [ARQUITECTURA.md](ARQUITECTURA.md): capas, hilos, canales, módulos y frecuencias de refresco.
- [FUNCIONALIDADES.md](FUNCIONALIDADES.md): guía completa de cada vista, herramienta y límite.
- [RENDIMIENTO.md](RENDIMIENTO.md): metodología y comparativa medida entre 1.0.0 y 2.0.0.
- [SEGURIDAD.md](SEGURIDAD.md): modelo de seguridad, operaciones sensibles y auditoría de dependencias.
- [PRUEBAS.md](PRUEBAS.md): pruebas automáticas, funcionales, visuales y de rendimiento.
- [REGISTRO_DE_CAMBIOS.md](REGISTRO_DE_CAMBIOS.md): cambios de la versión 2.0.0.

## Límites conocidos

- Las temperaturas de CPU/GPU y el estado SMART dependen de lo que exponga el firmware o Windows; en esta máquina ACPI no publica zonas térmicas y PULZEH muestra «No disponible».
- Las conexiones por aplicación cuentan conexiones TCP activas, no bytes ni UDP.
- El análisis de archivos grandes cubre cinco carpetas del perfil y devuelve hasta 100 resultados; las carpetas redirigidas pueden no estar disponibles.
- La búsqueda de archivos grandes y los temporales tienen límites de entradas y tiempo para no bloquear el equipo; si se alcanzan, se marca el resultado como parcial.

## Desarrollo

Todas las cifras de los documentos son mediciones reales de la máquina de desarrollo (Windows 11, AMD Ryzen 7 170, 8 núcleos / 16 lógicos, 16 GB de RAM, pantalla 1920×1080 al 125 %). Las pruebas y mediciones se ejecutaron sobre `target/release/PULZEH.exe` con `--locked` y los cambios están confirmados en commits locales en español; no se ha publicado nada en GitHub.
