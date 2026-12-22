# PULZEH 1.0.0

Monitor local de rendimiento para Windows 10 y 11 de 64 bits, desarrollado en Rust con egui y sysinfo.

## Abrir la aplicación

Desde la carpeta del proyecto con Rust MSVC x64 y el SDK de Windows 10/11 instaladas, ejecuta `cargo run --release --locked`. El ejecutable queda en `target/release/PULZEH.exe`.

## Guía rápida

- **Resumen** muestra CPU, RAM, las últimas 60 muestras y el tráfico de los adaptadores. Los acumulados proceden del sistema. El resumen prioriza Ethernet y Wi-Fi conectados marcados como hardware sin filtro. El agregado de respaldo puede duplicar tráfico. Si no hay coincidencias se suman todas las interfaces.
- **Hardware** permite revisar cada procesador lógico, volúmenes, sensores disponibles y nombres de adaptadores gráficos. La consulta de gráficos utiliza PowerShell y CIM una vez al abrir. La temperatura puede corresponder al equipo en general.
- **Procesos** permite buscar por nombre o PID exacto e invertir el orden de las columnas. Despliega un nombre para consultar su proceso padre, duración y conexiones TCP. El porcentaje de CPU se calcula sobre la capacidad lógica total. La lista TCP no mide bytes por aplicación ni incluye UDP.
- **Diagnóstico** muestra máximos y medias recientes y hasta 50 cambios de alerta durante la sesión. La alerta se activa cuando CPU o RAM alcanzan el umbral. El modo ahorro amplía el intervalo de 1 a 3 segundos. Guarda tus preferencias en `%LOCALAPPDATA%/Pulzeh-preferencias.txt`. Los botones de optimización abren opciones de Windows para que decidas qué cambiar.

## Rendimiento y control

La lectura de GPU indica el motor más ocupado entre los adaptadores disponibles. Los sensores y discos se actualizan en Hardware. En Diagnóstico puedes copiar las últimas 60 muestras en formato delimitado por punto y coma. Las tasas de red del informe se expresan en bytes por segundo.

En Procesos puedes reducir la prioridad de un proceso normal para dejar más tiempo de CPU a las demás tareas cuando compiten por recursos. Solo se ajusta un proceso a la vez. Usa Restaurar prioridad para deshacerlo. PULZEH intenta restaurarla al salir normalmente. Si fuerzas el cierre, el ajuste puede durar hasta que termine el proceso seleccionado.

## Desarrollo

Usa `cargo fmt --check` y `cargo clippy --locked -- -D warnings` antes de integrar cambios. Para consultar avisos de dependencias usa `cargo audit` con cargo-audit instalado.
