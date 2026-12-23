# Registro de cambios — PULZEH 2.0.0

Fecha: 23 de diciembre de 2026. Versión anterior: 1.0.0 (commit base local `43aee3b`). Todos los commits de esta versión son locales; no se ha publicado nada en GitHub.

## Rendimiento y recursos

- **Hardware sin procesos auxiliares:** eliminados PowerShell, CIM y WMI de la consulta de gráficos, temperaturas y discos. Los adaptadores gráficos se leen del registro de Windows; los discos físicos y sus temperaturas/estado se consultan con IOCTL nativo en `sistema/hardware.rs` y `sistema/sensores.rs`.
- **Pico de CPU eliminado:** desaparece el pico periódico de la versión 1.0.0 (hasta 42,19 % de CPU externa y 5 procesos `powershell.exe` + 5 `conhost.exe` por minuto en Hardware).
- **Refresco acotado:** discos cada 10 s y solo en Hardware/Almacenamiento; frecuencia de CPU cada 10 s en Hardware; sensores cada 15 s; sensores WMI retirados del hilo de muestreo.
- **Memoria:** historiales de CPU, RAM, GPU y red en `VecDeque` limitado a 60 muestras; tabla de procesos liberada al salir de las vistas que la usan; inventario de hardware cacheado; miniaturas y rutas de proceso bajo demanda.
- **GPU:** hilo de PDH pausado y descartado cuando la ventana está minimizada o la vista no muestra el motor; límite del atlas de texturas a 2048.
- **Animación:** portada de Inicio limitada a 20 FPS (50 ms) y pausada con movimiento reducido, modo ahorro, ventana minimizada, sin foco o con herramienta abierta. Se ajustó de 30 a 20 FPS tras comprobar que 30 FPS en la interfaz final consumía 1,8 % de media en VueltaInicio; a 20 FPS la tanda final queda en 1,02 %, en línea con la base de 1.0.0 (0,98 %).
- **Perfil release:** `lto = true`, `codegen-units = 1`, `panic = "abort"` y `strip = true`. El ejecutable pasa de 6 711 296 bytes (1.0.0) a 4 987 392 bytes (2.0.0), un 25,7 % menos.
- **Concurrencia:** nueva cola `sistema/trabajos.rs` con tres trabajadores fijos; canales de monitor y GPU con capacidad uno; búsqueda de archivos grandes con cancelación y límites de entradas/tiempo.

## Funcionalidades nuevas y mejoradas

- **Energía y batería:** detección de portátil con `CallNtPowerInformation`; lectura ampliada con API nativa de batería para capacidad de diseño, capacidad llena actual, carga restante, ciclos y salud estimada. En escritorios no se consulta ni muestra batería. Refresco cacheado cada 5 s.
- **Sensores:** estructura con origen explícito; CPU/GPU muestran «No disponible» si Windows no los expone. Sin proveedores WMI de terceros.
- **Procesos:** ruta del ejecutable consultada una sola vez al abrir el detalle; modo eficiencia EcoQoS con consulta previa y restauración; prioridad reducida con restauración automática; salvaguardas de PID, sesión, instante de creación y proceso crítico.
- **Limpieza:** nueva categoría de caché de miniaturas (`thumbcache_*.db`, `iconcache_*.db`); validación del archivo abierto en exclusiva, tamaño, fechas, atributos, enlaces y ruta final; eliminación por identificador.
- **Almacenamiento:** resumen de bytes y archivos por ocho tipos con barras de proporción reales, además de los 100 archivos más grandes.
- **Red:** diagnóstico con DNS, TCP a Microsoft e ICMP real a `1.1.1.1`; conexiones TCP agrupadas por aplicación y filtro «Solo TCP».
- **Inicio:** inventario de solo lectura de aplicaciones de inicio desde claves `Run` y carpetas Startup, con ámbito, origen y comando; nunca modifica el registro.
- **Asistente:** adjunta evidencia real de la sesión (picos, medias, correlación de Pearson con al menos seis muestras y variación, coincidencias, procesos destacados, red y batería); completa la respuesta al llegar una muestra con procesos; indica honestamente cuando faltan datos.
- **Preferencias:** alertas independientes de CPU y RAM con histéresis y confirmación en tres lecturas; copia de muestras; preferencias guardadas en `%LOCALAPPDATA%\Pulzeh-preferencias.txt`.

## Interfaz y accesibilidad

- Barra lateral agrupada en **Principal**, **Equipo** y **Gestión**, con modo compacto en ventanas bajas.
- Rediseño de Inicio con portada animada, revisión comparativa de cinco muestras y tarjetas de herramientas.
- Atajos `Alt+1`…`Alt+7` desactivados con diálogos modales abiertos.
- Foco visible y activación con `Enter`/`Espacio` en navegación, tarjetas de herramientas y filas de procesos; información accesible en filas.
- Estados vacíos unificados para discos físicos, procesos sin coincidencias, adaptadores, conexiones TCP, alertas y otras listas.
- Paleta clara/oscuro con tokens semánticos; prueba automática de contraste WCAG AA (≥ 4,5:1) sobre los tres fondos en ambos temas.
- Logotipos originales conservados en la barra lateral y en el icono de la aplicación.

## Seguridad y dependencias

- Corregida la vulnerabilidad RUSTSEC-2026-0592 actualizando `url` de 2.5.8 a 2.5.9 (y `form_urlencoded` a 1.2.3). `cargo audit` queda con 0 vulnerabilidades sobre 402 paquetes.
- Avisos residuales documentados en `SEGURIDAD.md`: paquetes sin actualización fija (`paste`, `ttf-parser`, `zbus_names`, `zvariant`, `zvariant_derive`) y paquetes yanked (`owned_ttf_parser`, `pin-project-lite`, `serde`, `serde_core`, `serde_derive` 1.0.229).
- Auditoría de `unsafe` con comentarios `SAFETY`, revisión de `unwrap`/`expect` y de comandos externos; eliminado un `unwrap` en el gráfico de Inicio y validado `%SystemRoot%` antes de abrir `cleanmgr.exe` para no intentar una ruta relativa si falta la variable.
- `sysinfo` y `windows-sys` limitados a las características necesarias; sin shell, PowerShell ni WMI en producción.

## Pruebas y documentación

- Suite ampliada a 34 pruebas (33 superadas, 1 ignorada por diseño `auxiliar_ram`) con nueva prueba de formato decimal de almacenamiento y red.
- Verificación de calidad: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo audit` y `cargo build --release --locked`.
- Nuevas guías: `README.md` actualizado, `ARQUITECTURA.md`, `RENDIMIENTO.md`, `SEGURIDAD.md`, `FUNCIONALIDADES.md`, `PRUEBAS.md`, además de este registro y `PLAN_MAESTRO.md`.
- Medición final de diez ciclos y capturas en tamaños y temas variados documentadas en `RENDIMIENTO.md` y `PRUEBAS.md`.

## Compatibilidad

- Se mantiene Rust con `eframe`/`egui` (Glow) y `windows-sys`; no se cambia de lenguaje ni de motor gráfico.
- Windows 10 y 11 de 64 bits. Los sensores y datos de firmware dependen de lo que exponga cada equipo; cuando faltan se muestra «No disponible».
