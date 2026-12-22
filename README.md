# PULZEH 1.0.0

Monitor local de rendimiento para Windows 10 y 11 de 64 bits, desarrollado en Rust con egui y sysinfo.

## Abrir la aplicación

Desde la carpeta del proyecto con Rust MSVC x64 y el SDK de Windows 10/11 instaladas, ejecuta `cargo run --release --locked`. El ejecutable queda en `target/release/PULZEH.exe`.

## Almacenamiento y herramientas

**Almacenamiento** muestra las unidades y permite buscar archivos grandes en las carpetas locales del perfil. El análisis consulta metadatos, omite enlaces y archivos sin conexión y conserva hasta 100 resultados. Se detiene al salir de la vista, alcanzar 100 000 entradas o superar 15 segundos entre consultas. Las carpetas redirigidas pueden no estar disponibles. **Ver carpeta** abre el Explorador sin eliminar archivos.

**Herramientas** muestra la alimentación del equipo y abre paneles de Windows para administrar el inicio, las aplicaciones, la seguridad, las actualizaciones y la conectividad. Las opciones disponibles dependen de Windows.

## Asistente local

En Inicio, pulsa **Iniciar revisión**. Las medias corresponden a cinco muestras de CPU y RAM. El espacio libre se consulta al terminar. **Volver a medir** compara las medias en puntos porcentuales. Otras aplicaciones pueden influir en el resultado.

Puedes escribir un síntoma o elegir una consulta rápida. El historial conserva las cinco últimas consultas en memoria hasta cerrar la aplicación o limpiar el historial. El asistente usa reglas locales. El inventario de limpieza se genera al abrir la herramienta y se libera al cerrarla. Permite elegir entre 24 horas, 7 días (predeterminado) y 30 días sin modificaciones, limita el recorrido a 50 000 entradas u ocho segundos y omite puntos de unión. El análisis no borra nada. En **Limpiar disco** se pueden seleccionar categorías enteras o filtrar y marcar archivos individuales de Temp, CrashDumps, D3DSCache e informes archivados de Windows en el perfil local. Fuera de Temp solo se admiten extensiones previstas para cada carpeta. Los volcados e informes sirven para diagnosticar errores. Las cachés pueden volver a generarse. La confirmación muestra todas las páginas seleccionadas y elimina de forma permanente. Revisa los nombres antes de confirmar. Los archivos en uso, modificados o protegidos se omiten. Para otras cachés y la papelera, abre el liberador de Windows.

**Impulso de RAM** permite seleccionar varios procesos de la sesión entre los 25 candidatos con mayor uso. Actualizar la lista reinicia la selección. **Aplicar impulso** pide a Windows reducir las páginas residentes sin cerrar las aplicaciones. El resultado distingue el cambio inmediato de los procesos y la variación de memoria disponible del equipo a los dos segundos. Las páginas compartidas y otras tareas afectan estas cifras. Esto puede causar recargas y no garantiza una mejora. **Reparar DNS** permite probar DNS y TCP con www.microsoft.com:443. La opción **Vaciar DNS y verificar** repite la prueba después de vaciar la caché de Windows. La prueba contacta con Microsoft solo al pulsar el botón.

**Temperaturas** consulta sensores disponibles, zonas térmicas, discos y proveedores WMI compatibles mientras se muestra la vista. La disponibilidad depende de permisos y controladores. Los tamaños usan MB y GB decimales.

En Energía aparecen los planes que Windows ofrece. El cambio es para todo el sistema y persiste tras salir. Puedes volver al plan anterior durante la sesión. Si solo existe un plan, no se ofrecen alternativas falsas.

## Guía rápida

- **Rendimiento** muestra CPU, RAM, las últimas 60 muestras y el tráfico de los adaptadores. Los acumulados proceden del sistema. El resumen prioriza Ethernet y Wi-Fi conectados marcados como hardware sin filtro. El agregado de respaldo puede duplicar tráfico. Si no hay coincidencias se suman todas las interfaces.
- **Hardware** permite revisar cada procesador lógico, volúmenes, sensores disponibles y nombres de adaptadores gráficos. La consulta de gráficos utiliza PowerShell y CIM al entrar por primera vez en Hardware. La temperatura puede corresponder al equipo en general.
- **Procesos** permite buscar por nombre o PID exacto y ordenar pulsando una columna. Las filas se reordenan automáticamente cada cinco segundos salvo cuando el puntero está sobre ellas. **Fijar orden** mantiene la posición relativa de los procesos activos mientras se actualizan las cifras. **Reordenar** aplica el orden en ese momento. Despliega un nombre para consultar su proceso padre, duración y conexiones TCP. El porcentaje de CPU se calcula sobre la capacidad lógica total. La lista TCP no mide bytes por aplicación ni incluye UDP.
- **Preferencias** permite elegir tema claro u oscuro y reducir el movimiento. Pulsa **Guardar preferencias** para conservar los cambios. La animación se pausa en modo ahorro, en segundo plano y al abrir herramientas. Esta pantalla muestra máximos y medias recientes y hasta 50 cambios de alerta durante la sesión. La alerta se activa cuando CPU o RAM alcanzan el umbral. El modo ahorro amplía el intervalo de 1 a 3 segundos. Guarda tus preferencias en `%LOCALAPPDATA%/Pulzeh-preferencias.txt`. Los botones de optimización abren opciones de Windows para que decidas qué cambiar.

## Rendimiento y control

La tabla de procesos y las conexiones TCP solo se consultan en las vistas que las necesitan. Al abrirlas, la primera medición puede tardar un intervalo. La lectura de GPU indica el motor más ocupado entre los adaptadores disponibles. Los sensores y discos se actualizan en Hardware. En Preferencias puedes copiar las últimas 60 muestras en formato delimitado por punto y coma. Las tasas de red del informe se expresan en bytes por segundo.

En Procesos puedes reducir la prioridad de un proceso normal para dejar más tiempo de CPU a las demás tareas cuando compiten por recursos. Solo se ajusta un proceso a la vez. Usa Restaurar prioridad para deshacerlo. PULZEH intenta restaurarla al salir normalmente. Si fuerzas el cierre, el ajuste puede durar hasta que termine el proceso seleccionado.

## Desarrollo

Usa `cargo fmt --check` y `cargo clippy --locked -- -D warnings` antes de integrar cambios. Para consultar avisos de dependencias usa `cargo audit` con cargo-audit instalado.
