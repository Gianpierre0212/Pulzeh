# PULZEH 2.0.0

Monitor local de rendimiento, diagnóstico y mantenimiento para Windows 10 y 11 de 64 bits, desarrollado en Rust con `eframe`/`egui`, `sysinfo` y APIs nativas de Windows.

PULZEH muestra solo métricas reales: cuando Windows o el firmware no exponen un dato, aparece «No disponible» en lugar de una estimación. No incluye telemetría, no se eleva a administrador y no instala controladores.

[Inicio](docs/panorama/inicio.png) · [Optimizar](docs/panorama/optimizar.png) · [Modo claro](docs/panorama/claro.png)

## Novedades principales de 2.0.0

- **Hardware** reutiliza el inventario y comparte la lectura de discos cada 15 segundos. La consulta opcional de proveedores WMI se inicia a petición.
- **Procesos** permite agrupar por aplicación, ver GPU por PID cuando hay contadores y pedir el cierre normal de una ventana con confirmación.
- **Concurrencia acotada:** cola fija de tres trabajadores para acciones largas y canales de capacidad uno para el monitor y la GPU.
- **Nuevas funciones:** inventario de aplicaciones de inicio con gestión reversible de entradas propias, modo eficiencia EcoQoS, caché de miniaturas en la limpieza, resumen de almacenamiento por tipo de archivo, diagnóstico de red ampliado y evidencia medida en el asistente.
- **Alcance ampliado:** perfiles de uso (Equilibrado, Juegos, Trabajo y desarrollo, Ahorro de batería y Personalizado) que ajustan el muestreo y la animación de PULZEH; historial local de acciones con exportación CSV/JSON; mapa de bloques y desglose por carpetas; búsqueda de duplicados exactos por contenido con enlaces duros contabilizados aparte; adaptadores con IP, puerta de enlace, DNS, MTU, MAC y enlace negociado; jitter y pérdida ICMP; prueba de velocidad WinHTTP a `speed.cloudflare.com` solo bajo pulsación; detalle de proceso con firma WinVerifyTrust, prioridad, hilos, handles, memoria privada/trabajo y tiempo de CPU; tiempo real de arranque y evolución de batería en la sesión; diagnóstico de seguridad de solo lectura (Defender, firewall y UAC) y más palabras clave en el asistente.
- **Interfaz accesible:** navegación agrupada y compacta, atajos `Alt+1`…`Alt+9`, foco visible, activación por teclado, estados vacíos unificados y temas claro y oscuro.
- **Auditoría:** Cargo audit informó de diez avisos y ninguna vulnerabilidad conocida. Consulta SEGURIDAD.md.

El detalle está en [REGISTRO_DE_CAMBIOS.md](REGISTRO_DE_CAMBIOS.md) y las mediciones reales en [RENDIMIENTO.md](RENDIMIENTO.md).

## Paquete local

En PowerShell, ejecuta `.\pruebas\empaquetar.ps1` para compilar y crear el ZIP en target, junto con su SHA-256. El script vuelve a leer los dos archivos comprimidos y compara sus hashes con los originales. Extrae el ZIP, lee LEEME.txt y abre PULZEH.exe. La compilación local carece de firma digital.

## Requisitos y compilación

- Windows 10 u 11 de 64 bits.
- Rust estable con objetivo MSVC x64 y el SDK de Windows 10/11 (para `rc.exe`).
- No requiere conexión a Internet para funcionar; las pruebas de red y la prueba de velocidad son opcionales y solo se ejecutan al pulsarlas. Internet solo es necesario para compilar dependencias o actualizar la auditoría.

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
| **Inicio** | `Alt+1` | Panorama del sistema, revisión opcional de cinco muestras de CPU/RAM/espacio, tarjetas en vivo, herramientas y asistente local con evidencia medida. |
| **Rendimiento** | `Alt+2` | CPU y RAM con estado, últimas 60 muestras y gráficas, tráfico de red y detalle de adaptadores. |
| **Hardware** | `Alt+3` | Procesador y núcleos lógicos, RAM, sistema operativo, gráficos del registro, volúmenes, discos físicos, sensores y batería en portátiles. |
| **Procesos** | `Alt+4` | Búsqueda por nombre o PID, filtro TCP, orden por columnas, orden estable, detalle con ruta, firma digital, prioridad, hilos, handles, memoria y CPU bajo demanda, prioridad reducida y modo eficiencia. |
| **Almacenamiento** | `Alt+5` | Unidades, archivos grandes por umbral y carpeta, desglose por tipo con mapa de bloques, carpetas con más peso, duplicados exactos con eliminación individual confirmada y acceso a Configuración y papelera. |
| **Herramientas** | `Alt+6` | Accesos a Configuración de Windows, aplicaciones de inicio con gestión reversible de entradas del usuario y estado de batería. |
| **Preferencias** | `Alt+7` | Tema, movimiento reducido, perfil de uso, intervalo 1 s/3 s, umbral de alerta, arranque medido, evolución de batería, historial de alertas, seguridad de solo lectura, historial de acciones con exportación y copia de muestras. |
| **Optimizar** | `Alt+8` | Acciones directas de RAM y DNS, limpieza selectiva y eficiencia de CPU reversible. |
| **Internet** | `Alt+9` | Wi-Fi, latencia al router, UDP local, TCP por proceso y comparación DNS bajo demanda. |

## Primer recorrido

Ejecuta `cargo run --release --locked`. En Inicio u Optimizar pulsa Liberar RAM o Vaciar DNS para ejecutar la acción. En Optimizar también puedes activar el modo de eficiencia para la aplicación minimizada que indica el botón y restaurarlo después. Revisa el resultado de cada acción antes de decidir si necesitas la siguiente. En Preferencias puedes consultar el historial. El recorte de memoria puede ser temporal y aumentar las lecturas de disco al volver a abrir la aplicación.

## Herramientas de Inicio

- **Limpiar disco:** inventario de solo lectura de temporales y cachés del perfil y temporales antiguos de Windows, con categorías, filtro, selección por archivo, un botón de borrado definitivo para la selección de todas las páginas y eliminación segura de archivos que no hayan cambiado. Incluye caché de miniaturas (`thumbcache_*.db` e `iconcache_*.db`).
- **Impulso de RAM:** el acceso directo recorta páginas residentes de hasta cuatro aplicaciones minimizadas con al menos 32 MB sin cerrarlas y muestra el cambio medido a los dos segundos, sin garantizar mejoras.
- **Reparar DNS y red:** mide resolución DNS, conexión TCP a `www.microsoft.com:443` e ICMP real a `1.1.1.1` con pérdida y jitter; permite leer adaptadores con `GetAdaptersAddresses` (IPv4, IPv6, puerta de enlace, DNS, MTU, MAC y enlace negociado). «Iniciar prueba de velocidad» usa WinHTTP nativo y, solo al pulsar, descarga 5 MB y sube 1 MB a `speed.cloudflare.com`; el vaciado de DNS es explícito y muestra antes y después.
- **Temperaturas:** sensores de almacenamiento por IOCTL con origen visible; CPU y GPU según Windows o proveedores compatibles en ejecución.
- **Plan de energía:** lista y cambia planes con `powercfg.exe`, valida el identificador y permite volver al plan anterior durante la sesión.
- **Aplicaciones de inicio:** lee claves `Run`, `StartupApproved` y carpetas Startup con su estado de aprobación. Solo permite deshabilitar o rehabilitar entradas del usuario en `HKCU\...\Run`, siempre con confirmación y respaldo previo en `%LOCALAPPDATA%\Pulzeh-inicio-respaldo.tsv`; las entradas del equipo y las carpetas Startup son de solo lectura. También abre la pantalla de inicio de Windows.

## Seguridad y privacidad

- Las operaciones dañinas están acotadas por rutas canónicas, validación del archivo abierto y confirmación explícita; la eliminación es permanente y los archivos en uso se omiten.
- Prioridad reducida y EcoQoS rechazan procesos críticos, propios, de otra sesión o con PID reutilizado, y restauran el estado al salir.
- Los únicos comandos externos son utilidades de Windows (`explorer.exe`, `powercfg.exe`, `ipconfig.exe`, `cleanmgr.exe`) con argumentos fijos o validados y sin intérprete de comandos.
- Las conexiones de red las inicia el usuario al pulsar una prueba de diagnóstico o la prueba de velocidad explícita contra `speed.cloudflare.com` (5 MB de descarga y 1 MB de subida). No hay telemetría.
- Las preferencias se guardan en `%LOCALAPPDATA%\Pulzeh-preferencias.txt`, el historial de acciones en `%LOCALAPPDATA%\Pulzeh-historial.tsv` (máximo 100 entradas; exportable a CSV/JSON) y el respaldo de cambios de inicio en `%LOCALAPPDATA%\Pulzeh-inicio-respaldo.tsv`. El resto de datos vive en memoria.
- El diagnóstico de seguridad de Preferencias es de solo lectura (servicios, registro y consulta de antivirus en SecurityCenter2); PULZEH nunca desactiva Defender, firewall, UAC ni servicios.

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
- Internet lee bytes TCP de conexiones abiertas cuando Windows proporciona EStats. La cobertura puede ser parcial. Los puertos UDP indican actividad potencial y no cuantifican tráfico. Comparar DNS consulta www.microsoft.com mediante Windows, Google y Cloudflare sin cambiar la configuración.
- El análisis de archivos grandes cubre cinco carpetas del perfil y devuelve hasta 100 resultados; las carpetas redirigidas pueden no estar disponibles.
- La búsqueda de archivos grandes y los temporales tienen límites de entradas y tiempo para no bloquear el equipo; si se alcanzan, se marca el resultado como parcial.
- Eliminar una copia es permanente y requiere confirmación. La búsqueda compara contenido exacto con límites de 120 000 entradas, 8 000 candidatos, 256 MiB comparados y 15 s, y marca el resultado como parcial si se alcanzan. Los enlaces duros al mismo archivo físico se informan aparte.
- La prueba de velocidad solo mide un instante contra `speed.cloudflare.com`; no se ejecutó durante las pruebas automáticas ni la verificación final para no enviar datos externos y está cubierta por una prueba unitaria de formato. Los perfiles solo afectan a PULZEH y no cambian energía, servicios ni red de Windows.
- Se puede consultar el antivirus registrado mediante SecurityCenter2. Su presencia no acredita que el equipo esté libre de malware.
- La gestión de inicio solo alcanza entradas del usuario en `HKCU\...\Run`; el cambio se aplica al iniciar sesión de nuevo. Las entradas del equipo, las de 32 bits y las carpetas Startup se muestran sin modificar.

## Desarrollo

Todas las cifras de los documentos son mediciones reales de la máquina de desarrollo (Windows 11, AMD Ryzen 7 170, 8 núcleos / 16 lógicos, 16 GB de RAM, pantalla 1920×1080 al 125 %). Las pruebas y mediciones se ejecutaron sobre `target/release/PULZEH.exe` con `--locked` y los cambios están confirmados en commits locales en español; no se ha publicado nada en GitHub.
