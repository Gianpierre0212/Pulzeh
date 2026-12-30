# 3.2.0 · 26 de diciembre de 2026

- Hardware carga los datos por sección. La actividad de GPU es opcional en Equipo y los contadores detallados se abren al necesitarlos.
- Al minimizar, la ventana libera el búfer de dibujo y las fuentes adicionales. Se optimizó el dibujo de texto y se retiró el registro de arrastre de archivos sin uso.
- El asistente local permite instalar y quitar la aplicación sin privilegios administrativos. Valida la copia y protege archivos ajenos, modificados y en uso.
- El empaquetador comprueba el contenido de los dos ZIP y del MSI y admite un certificado real de firma de código. La entrega local sigue sin firmar.
- Se añadieron pruebas de interacción, ciclos de ventana, resistencia y validación del MSI en una máquina desechable.
- [Mediciones, capturas y límites de la entrega](docs/INFORME-32.md).

# 3.1.0 — 26 de diciembre de 2026

- Inicio pospone los contadores de GPU y núcleos. Hardware espera a tener un intervalo medido.
- El aviso de carga diferencia un pico reciente de una condición sostenida. Se comprueban el enlace de red, espacio, batería y uso por proceso cuando existen datos.
- Memoria comprometida, caché del sistema y seguimiento del espacio de RAM disponible 30 y 180 segundos después de un recorte.
- Prioridad y EcoQoS se retiran al detectar que la aplicación vuelve a estar visible. Se conserva el estado de otros ajustes energéticos.
- La limpieza vuelve a verificar el volumen y el identificador de archivo bajo apertura exclusiva. Explica el riesgo de cada categoría.
- Comparación voluntaria de DNS en tres rondas y editor declarado de programas de inicio en rutas locales compatibles.
- El MSI usa carpeta, componente y acceso propios. Se coteja el gabinete leído del paquete con los tres archivos de origen.
- [Resultados y restricciones de la validación](docs/INFORME-31.md).

# 3.0.0 · 25 de diciembre de 2026

- Navegación en cinco secciones, modo de Windows, iconos y estado principal medido.
- Revisión con cinco muestras, protección de aplicaciones activas y opción de intervención ante presión sostenida.
- Limpieza cancelable, exclusión de enlaces duros y verificación DNS previa a cualquier vaciado.
- Presentación con GDI y egui-winit. Se prescinde del contexto OpenGL y de eframe.
- Paquetes portable y MSI x64 por usuario con comprobación de contenidos. [Pruebas y límites](docs/INFORME-3.md).

# Registro de cambios — PULZEH 2.0.0

## Revisión de PULZEH 2.0.0 hasta 451abd4

- 404a57d protege las operaciones de inicio y procesos y evita repetir el inventario al navegar.
- 5af9445 añade Optimizar e Internet, perfiles con recomendaciones, SMBIOS y agrupación de aplicaciones.
- 4c6b887 incorpora diagnóstico TCP, Wi-Fi y DNS, GPU por PID, proveedores opcionales, limpieza ampliada y eliminación de duplicados comprobada. Incluye un recorrido de rendimiento reproducible.

- 451abd4 conserva el resultado de la eliminación al cambiar de vista y registra una sola vez el desenlace sin las rutas.

## Referencia histórica anterior a esta revisión

Fecha: 23 de diciembre de 2026. Versión anterior: 1.0.0 (commit base local `43aee3b`). Todos los commits de esta versión son locales; no se ha publicado nada en GitHub.

## Rendimiento y recursos

- **Hardware sin procesos auxiliares:** eliminados PowerShell, CIM y WMI de la consulta de gráficos, temperaturas y discos. Los adaptadores gráficos se leen del registro de Windows; los discos físicos y sus temperaturas/estado se consultan con IOCTL nativo en `sistema/hardware.rs` y `sistema/sensores.rs`.
- **Pico de CPU eliminado:** desaparece el pico periódico de la versión 1.0.0 (hasta 42,19 % de CPU externa y 5 procesos `powershell.exe` + 5 `conhost.exe` por minuto en Hardware).
- **Refresco acotado:** discos cada 10 s y solo en Hardware/Almacenamiento; frecuencia de CPU cada 10 s en Hardware; sensores cada 15 s; sensores WMI retirados del hilo de muestreo.
- **Memoria:** historiales de CPU, RAM, GPU y red en `VecDeque` limitado a 60 muestras; tabla de procesos liberada al salir de las vistas que la usan; inventario de hardware cacheado; miniaturas y rutas de proceso bajo demanda.
- **GPU:** hilo de PDH pausado y descartado cuando la ventana está minimizada o la vista no muestra el motor; límite del atlas de texturas a 2048.
- **Animación:** portada de Inicio limitada a 20 FPS (50 ms) y pausada con movimiento reducido, modo ahorro, perfil Ahorro de batería, ventana minimizada, sin foco o con herramienta abierta. Se ajustó de 30 a 20 FPS tras comprobar que 30 FPS en la interfaz final consumía 1,8 % de media en VueltaInicio; a 20 FPS la tanda final queda en 1,02 %, en línea con la base de 1.0.0 (0,98 %).
- **Perfil release:** `lto = true`, `codegen-units = 1`, `panic = "abort"` y `strip = true`. El ejecutable final con el alcance ampliado mide 5 192 192 bytes (frente a 6 711 296 bytes de 1.0.0, un 22,6 % menos).
- **Concurrencia:** nueva cola `sistema/trabajos.rs` con tres trabajadores fijos; canales de monitor y GPU con capacidad uno; búsqueda de archivos grandes con cancelación y límites de entradas/tiempo.

## Funcionalidades nuevas y mejoradas

- **Energía y batería:** detección de portátil con `CallNtPowerInformation`; lectura ampliada con API nativa de batería para capacidad de diseño, capacidad llena actual, carga restante, ciclos y salud estimada. En escritorios no se consulta ni muestra batería. Refresco cacheado cada 5 s.
- **Sensores:** estructura con origen explícito; CPU/GPU muestran «No disponible» si Windows no los expone. Sin proveedores WMI de terceros.
- **Procesos:** ruta del ejecutable consultada una sola vez al abrir el detalle; modo eficiencia EcoQoS con consulta previa y restauración; prioridad reducida con restauración automática; salvaguardas de PID, sesión, instante de creación y proceso crítico.
- **Limpieza:** nueva categoría de caché de miniaturas (`thumbcache_*.db`, `iconcache_*.db`); validación del archivo abierto en exclusiva, tamaño, fechas, atributos, enlaces y ruta final; eliminación por identificador.
- **Almacenamiento:** resumen de bytes y archivos por ocho tipos con barras de proporción reales, además de los 100 archivos más grandes.
- **Red:** diagnóstico con DNS, TCP a Microsoft e ICMP real a `1.1.1.1`; conexiones TCP agrupadas por aplicación y filtro «Solo TCP».
- **Inicio:** inventario de aplicaciones de inicio desde claves `Run`, estado `StartupApproved` y carpetas Startup, con ámbito, origen, comando y estado de aprobación; solo las entradas del usuario en `HKCU\...\Run` pueden deshabilitarse o habilitarse con confirmación y respaldo (ver alcance ampliado).
- **Asistente:** adjunta evidencia real de la sesión (picos, medias, correlación de Pearson con al menos seis muestras y variación, coincidencias, procesos destacados, red y batería); completa la respuesta al llegar una muestra con procesos; indica honestamente cuando faltan datos.
- **Preferencias:** alertas independientes de CPU y RAM con histéresis y confirmación en tres lecturas; copia de muestras; preferencias guardadas en `%LOCALAPPDATA%\Pulzeh-preferencias.txt` (cinco valores, incluido el perfil).

## Alcance ampliado (misma versión 2.0.0)

- **Perfiles de uso:** Equilibrado, Juegos, Trabajo y desarrollo, Ahorro de batería y Personalizado en Preferencias; solo ajustan muestreo (1 s/3 s) y pausa de la animación de Inicio de PULZEH.
- **Historial de acciones:** 100 entradas en `%LOCALAPPDATA%\Pulzeh-historial.tsv` con fecha UTC, acción, resultado, antes/después, duración real y marca de reversible; exportación CSV/JSON y tarjeta con vaciado. Registra limpieza, diagnóstico/vaciado DNS, impulso de RAM, prueba de velocidad, prioridad/eficiencia y gestión de inicio.
- **Almacenamiento avanzado:** treemap proporcional por tipo, desglose por carpetas con más peso y búsqueda de duplicados exactos por comparación byte a byte con enlaces duros separados y límites estrictos; solo lectura, nunca borra.
- **Red ampliada:** adaptadores con IPv4/IPv6, puerta de enlace, DNS, MTU, MAC y enlace negociado; ICMP con pérdida y jitter; prueba de velocidad WinHTTP nativa a `speed.cloudflare.com` (5 MB descarga / 1 MB subida) solo al pulsar el botón, con aviso de consumo de datos.
- **Procesos y arranque:** ficha con firma `WinVerifyTrust` en caché local, prioridad, hilos, handles, memoria privada/trabajo y tiempo de CPU; tiempo real desde la creación del proceso hasta el primer fotograma.
- **Inicio reversible:** solo `HKCU\...\Run`, con confirmación por cambio, validación de nombre/existencia, respaldo en `%LOCALAPPDATA%\Pulzeh-inicio-respaldo.tsv` y restauración completa; cambios aplicados en el siguiente inicio de sesión.
- **Batería, seguridad y asistente:** serie de batería de sesión (máx. 240 puntos, solo portátiles), diagnóstico de seguridad de solo lectura (Defender, firewall, UAC) y palabras clave ampliadas para red, seguridad, inicio, energía y rendimiento.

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
- Nuevos `unsafe` revisados y documentados en `inicio.rs`, `seguridad.rs`, `duplicados.rs`, `velocidad.rs`, `procesos.rs` y `red.rs`; handles WinHTTP liberados con RAII, `WinVerifyTrust` sin tráfico de red y ningún cambio en protecciones de Windows. El único servicio externo es `speed.cloudflare.com` bajo acción explícita.

## Pruebas y documentación

- Suite ampliada a 52 pruebas (51 superadas, 1 ignorada por diseño `auxiliar_ram`) con pruebas de perfiles, historial, duplicados, seguridad, velocidad, inicio reversible, red ampliada, detalle de proceso y arranque real.
- Verificación de calidad: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo audit` y `cargo build --release --locked`.
- Nuevas guías: `README.md` actualizado, `ARQUITECTURA.md`, `RENDIMIENTO.md`, `SEGURIDAD.md`, `FUNCIONALIDADES.md`, `PRUEBAS.md`, además de este registro y `PLAN_MAESTRO.md`.
- Medición final de diez ciclos y capturas en tamaños y temas variados documentadas en `RENDIMIENTO.md` y `PRUEBAS.md`.

## Compatibilidad

- Se mantiene Rust con `eframe`/`egui` (Glow) y `windows-sys`; no se cambia de lenguaje ni de motor gráfico.
- Windows 10 y 11 de 64 bits. Los sensores y datos de firmware dependen de lo que exponga cada equipo; cuando faltan se muestra «No disponible».
