# PULZEH 1.1.0 · Verificación del 30 de diciembre de 2026

**Publicación suspendida.** La revisión de tipos y Clippy terminaron correctamente. Falta generar y verificar los ejecutables de esta revisión. Ningún instalador anterior representa el código actual.

## Alcance en el código

| Área | Implementación y límites |
| --- | --- |
| Diagnóstico y CPU | Una muestra de referencia y cuatro intervalos. Clasificación de hasta cinco procesos por CPU, memoria residente, E/S y tráfico TCP disponible. Se cotejan PID y hora de inicio. La E/S de proceso no equivale al uso físico del disco. |
| Recomendaciones e interfaz | Interfaz egui con recomendaciones según mediciones. Exportación voluntaria HTML y JSON con nombres de procesos. El HTML limita el contenido activo. Los informes se crean en LOCALAPPDATA sin sobrescribir un archivo existente. |
| RAM y rendimiento | Muestra presión de memoria y usa unidades decimales. Un descenso de memoria residente no acredita por sí solo una mejora de rendimiento. Los ajustes por proceso requieren intervención. |
| Almacenamiento y limpieza | Revisión de archivos grandes, carpetas y duplicados. Se excluye Windows\Temp de la limpieza y se rechazan rutas de red, puntos de reanálisis y rutas sin conexión en las comprobaciones locales. La eliminación no dispone de reversión general. |
| Inicio y segundo plano | Lectura de eventos de arranque, revisión de entradas de inicio y respaldo de cambios compatibles. Sin desactivación general de servicios ni de tareas programadas. |
| Internet | La prueba DNS voluntaria compara el sistema, Cloudflare y Google. Mide variación y latencia. No sustituye al DNS del usuario ni mide por sí sola la velocidad de descarga. |
| Energía | Respaldo del plan previo, validación del plan solicitado y comprobación del valor activo para la restauración. Falta validar el ciclo completo en equipo de pruebas. |
| Reparación y privacidad | Accesos a herramientas de Windows. Sin reparaciones elevadas automáticas ni alteración de Defender. El ajuste de Visual Studio se realizó en el equipo de desarrollo y queda fuera del instalador. |

La aplicación usa Rust edición 2024, egui, winit, sysinfo y API de Windows. El código de la interfaz delega las operaciones prolongadas a tareas de fondo. La configuración de Cargo usa dependencias locales y rust-lld. El empaquetado previsto para el usuario actual incluye accesos directos en Inicio y el escritorio. No se ejecutó el instalador.

## Evidencia

- Se cerró VCTIP y se confirmó OptIn de Visual Studio 18 en 0 tras la intervención del usuario. La copia anterior contiene 1. Respaldo en output/archivo-local/VS18-SQM-antes.reg, SHA-256 036B044B51B27B24429D1857DB2255543B3D8495C881DC300EF8A30EE154A27C. Importarlo con privilegios de administrador restaura la preferencia anterior.
- La revisión automática bloqueó una conexión a dc.services.visualstudio.com con contenido desconocido incluso después del cambio. No se identificó el proceso originario. La búsqueda literal del destino en el código revisado no dio coincidencias. No se puede inferir que todo el equipo carezca de telemetría.
- Cargo check con todos los objetivos pasó en 4,70 s y Clippy con advertencias tratadas como errores en 5,44 s. Son tiempos de revisión incremental. El formato de los módulos seleccionados y la sintaxis de los cuatro scripts revisados pasaron.
- El registro de una suite previa contiene 84 resultados correctos de 110 anunciados. Quedó incompleto. La nueva preparación de pruebas se interrumpió antes de producir el binario. No existe conteo final de aprobados y fallidos de esta revisión.
- Compilaciones de desarrollo y de distribución sin resultado completo verificable. Sin MSI, prueba de instalación, firma del editor ni examen de Defender de binarios finales.
- Defender completó el examen de target/Fuentes-110.zip sin alertas. Sus 70 entradas se compararon con el árbol local. SHA-256 FB412A472B94CB23BD4ECB40554AAFCE9BAD2B07A12BB77F848797ADA8F51D23. Este resultado no resuelve el origen de la alerta histórica de 3.3.0, que sigue retirada.
- De 308 paquetes de registro en Cargo.lock se cotejaron los SHA-256 de 145 archivos disponibles y coincidieron los 145. Los otros 163 faltaban en caché. El archivo de bloqueo también incluye objetivos diferentes de Windows. Sin auditoría completa de vulnerabilidades.
- No se usó Boost. No hay comparación actual válida de consumo sostenido, tiempos de respuesta, RAM, FPS o latencia. Tampoco se verificaron los objetivos de tiempos de interfaz.

## Alcance pendiente y pruebas en Windows 10 y 11 x64

1. Identificar el emisor de la conexión bloqueada con registros de proceso permitidos o disponer de una máquina de compilación aislada sin salida. Mantener Defender activo. Completar los pasos de README, auditar dependencias y examinar cada binario antes de ejecutarlo.
2. Validar en perfiles descartables la instalación, ubicación de los dos accesos directos, arranque sin elevación, exportación sin sobrescritura, desinstalación y ausencia de persistencia imprevista.
3. Comprobar limpieza con archivos señuelo, enlaces, archivos en uso, directorios redirigidos y permisos denegados. Cotejar los datos personales antes y después. Restaurar los cambios de inicio y energía y comprobar el resultado después del reinicio.
4. Alternar control y aplicación con igual alimentación y carga en reposo, navegación y escena gráfica sintética. Registrar CPU total, trabajo completado, memoria y tiempos de cuadro. Separar datos ausentes de ceros. No presentar como ahorro la reducción de actividad útil.
5. Quedan fuera de esta entrega los cambios autónomos de afinidad, DNS y VPN, reparaciones privilegiadas, edición masiva de privacidad, perfiles de juegos y reversión universal. Faltan validación de compatibilidad, privilegios o mecanismos de recuperación probados. Tampoco se completó la cobertura de sensores SMART, paginación y memoria en espera. Estas funciones siguen pendientes.

## Inventario

Durante la verificación inicial no se crearon commits porque el entorno restringe la escritura en .git. Para el traslado se preparó una copia Git independiente con el historial anterior y los cambios agrupados por área. Consultar git log en la copia para ver los identificadores. Este inventario compara el árbol de aplicación y empaquetado con 9e3d45b e incluye modificaciones preexistentes. M indica modificación, D eliminación y ?? archivo sin seguimiento. Este informe se añadió en docs/VERIFICACION-110.md. Los respaldos están fuera de la distribución.

     M Cargo.lock
     M Cargo.toml
     M LEEME.txt
     M README.md
     M assets/iconos/pulzeh.ico
     M assets/iconos/pulzeh_icono.png
     M assets/logos/pulzeh_logo.png
     M assets/logos/pulzeh_logo_interfaz.png
     M assets/pulzeh.rc
     M build.rs
     D pruebas/empaquetar.ps1
     M src/aplicacion.rs
     M src/galeria.rs
     M src/interfaz/componentes.rs
     M src/interfaz/estilos.rs
     M src/interfaz/panel_principal.rs
     M src/interfaz/panel_principal/inicio.rs
     M src/interfaz/panel_principal/internet.rs
     M src/interfaz/panel_principal/optimizacion.rs
     M src/interfaz/panel_principal/panorama.rs
     M src/interfaz/panel_principal/utilidades.rs
     M src/main.rs
     M src/modelos/mod.rs
     M src/sistema/asistente.rs
     M src/sistema/conectividad.rs
     M src/sistema/cpu.rs
     M src/sistema/duplicados.rs
     M src/sistema/energia.rs
     M src/sistema/hardware.rs
     M src/sistema/inicio.rs
     M src/sistema/mantenimiento.rs
     M src/sistema/memoria.rs
     M src/sistema/mod.rs
     M src/sistema/muestreo.rs
     M src/sistema/procesos.rs
     M src/sistema/red.rs
     M src/sistema/rendimiento.rs
     M src/sistema/seguridad.rs
     M src/sistema/utilidades.rs
    ?? .cargo/config.toml
    ?? assets/identidad.txt
    ?? assets/logos/marca-claro.svg
    ?? assets/logos/marca-oscuro.svg
    ?? assets/logos/simbolo.svg
    ?? pruebas/instalador-rust.ps1
    ?? pruebas/validar-rust.ps1
    ?? pruebas/verificar-defender.ps1
    ?? src/aplicacion/pruebas.rs
    ?? src/interfaz/panel_principal/consultar.rs
    ?? src/lienzo.rs
    ?? src/sistema/diagnostico.rs
    ?? src/sistema/impulso.rs
    ?? src/sistema/inicio/editor.rs
    ?? src/sistema/motores.rs
    ?? src/sistema/motores/almacen.rs
    ?? src/sistema/motores/arranque.rs
    ?? src/sistema/motores/catalogo.rs
    ?? src/sistema/motores/conexion.rs
    ?? src/sistema/motores/informe.rs
    ?? src/sistema/motores/inspeccion.rs
    ?? src/sistema/motores/revision.rs
    ?? src/sistema/motores/trafico.rs
    ?? src/ventana.rs
