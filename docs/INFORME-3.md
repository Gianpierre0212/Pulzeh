# Informe de reconstrucción de PULZEH 3.0.0

25 de diciembre de 2026 · Windows 11 x64 · compilación local sin firmar

## Resultado

La versión se puede probar en local. El cambio más importante fue retirar el contexto OpenGL. La memoria residente de Inicio se redujo un 57 % en el recorrido comparativo. El dibujo en CPU aumentó el uso medio del procesador. Los resultados no prueban una mejora de velocidad de otras aplicaciones.

Se conservaron el inventario de Windows, el historial, los perfiles y los motores de mantenimiento. Las nueve vistas se reorganizaron en cinco secciones. Se sustituyeron el acceso que solo abría otro menú, el ajuste de memoria basado únicamente en tamaño y el vaciado incondicional de DNS. No se incluye ningún servicio de inicio, controlador o motor de IA remoto.

Se usó PULZEH como marca provisional. El nombre y la descripción de la ventana y los recursos del ejecutable se configuran en [identidad.txt](../assets/identidad.txt). La guía técnica del [README](../README.md) enumera los identificadores que requieren adaptación antes de cambiar de marca.

## Mediciones

Dos recorridos de aproximadamente 310 segundos sobre el mismo equipo, con perfil de prueba independiente. Muestreo externo cada 400 ms, omitiendo los tres primeros segundos. CPU como fracción de la capacidad total, MB decimales. La memoria residente incluye páginas compartidas y la privada mide asignaciones privadas, por lo que no se restan. El recorrido tuvo actividad de compilación concurrente. Es una comparación orientativa, sin control de toda la carga del equipo.

| Vista | Residente antes → ahora (MB) | Privada antes → ahora (MB) | CPU antes → ahora (%) |
|---|---:|---:|---:|
| Inicio | 130,18 → 56,03 | 106,58 → 26,86 | 0,165 → 0,313 |
| Hardware | 130,01 → 55,93 | 102,85 → 26,65 | 0,162 → 0,273 |
| Rendimiento | 131,66 → 58,30 | 109,91 → 28,92 | 0,361 → 0,406 |
| Procesos | 132,00 → 58,76 | 111,06 → 29,33 | 0,193 → 0,354 |
| Alternar Inicio y Hardware | 132,39 → 58,42 | 112,33 → 29,34 | 0,119 → 0,288 |
| Minimizada | 133,52 → 51,26 | 113,60 → 22,05 | 0,126 → 0,028 |

[Datos anteriores](v3/antes.csv) y [datos con el motor nativo](v3/nativo.csv), incluidos muestras, hilos, identificadores y máximos. La medición larga se hizo antes de los últimos ajustes en degradados opacos, DPI de la galería y personalización del nombre. El máximo observado con el motor nuevo fue 60,58 MB. Se cumplieron los objetivos de uso habitual y CPU media. No se llegó a menos de 50 MB en Inicio ni a menos de 30 MB al minimizar en el recorrido. El renderizador descarta su búfer al minimizar y pausa el muestreo de GPU. No recorta la memoria del propio proceso.

## Pruebas reproducibles

- Formato, compilación con bloqueo de dependencias, Clippy con advertencias como errores y 68 pruebas superadas. Dos pruebas marcadas para ejecución separada corresponden al auxiliar y al seguimiento largo. Ambas se ejecutaron durante la validación.
- Un clic generado en la prueba de egui activó el botón de Inicio. Se verificó que la revisión finalizara en cinco muestras sin intervención en un escenario de uso normal.
- En el auxiliar inactivo de prueba, EcoQoS se aplicó y restauró. El conjunto residente pasó de 41.193.472 bytes a 0 en la lectura inmediata y a los 2 s, 454.656 bytes a los 30 s y 798.720 bytes a los 180 s. La operación tardó 3,11 ms. CPU del auxiliar prácticamente nula antes y después. La prueba aisló la API de recorte, sin aplicar la selección automática ni intervenir en aplicaciones personales. Se reproduce con `cargo test --locked seguimiento_aislado -- --ignored --nocapture`.
- Perfil desechable de limpieza con tres archivos. La cancelación previa dejó los tres intactos. Al continuar se eliminó 1.000.000 de bytes y se omitieron el archivo modificado y el excluido. Duración de 7,82 ms, variación libre del volumen de +1.003.520 bytes, que incluye otras escrituras del sistema. También se comprobó el rechazo de enlaces duros.
- Galería con 24 capturas del propio búfer de dibujo. Nueve vistas en ambos temas y seis tamaños de Inicio, desde 1024 × 600 hasta 2560 × 1440, con escala interna de 100, 125, 150 y 200 %. No se modificó el escalado de Windows. Se revisó y corrigió el tamaño físico solicitado por la galería. Las capturas de la tabla de procesos quedan fuera del paquete.
- [Inicio oscuro](v3/inicio-oscuro.png) · [Inicio claro](v3/inicio-claro.png) · [Optimizar](v3/optimizar.png) · [Limpieza](v3/limpieza.png) · [Rendimiento](v3/rendimiento.png) · [Ajustes](v3/ajustes.png) · [1024 × 600](v3/inicio-1024.png) · [2560 × 1440](v3/inicio-2560.png).

## Privacidad, seguridad y alcance

La interfaz consume lecturas de un monitor y trabajos acotados. La limpieza solo opera sobre elementos elegidos de orígenes conocidos. Se comprueban el archivo abierto, sus atributos, número de enlaces, fecha, tamaño y ruta final. El recorte valida sesión, identidad temporal, ventanas, ruta y estado crítico. Se protege una lista de componentes sensibles. Estas comprobaciones no permiten identificar todas las aplicaciones sensibles posibles. La intervención automática es opcional y viene desactivada.

La caché DNS se conserva cuando la resolución responde o no hay evidencia de conectividad IP. Las pruebas de red externas requieren interacción. La comparación de proveedores consulta Microsoft mediante Windows, Google y Cloudflare. La prueba de caudal usa speed.cloudflare.com. El historial reside en el perfil del usuario. El respaldo de inicio puede incluir las líneas de comando de las aplicaciones, por lo que no debe compartirse. Los paquetes no incluyen estos datos.

La actualización de la base RustSec falló al intentar bloquear la caché de solo lectura. Se usó la base disponible del 23 de diciembre de 2026, con 1.691 avisos, y una copia local del índice. Cargo audit revisó 309 paquetes del archivo de bloqueo, frente a 401 inicialmente. No identificó vulnerabilidades conocidas en ese corte. Indicó cuatro paquetes sin mantenimiento (ttf-parser, zbus_names, zvariant y zvariant_derive) y cinco versiones retiradas (owned_ttf_parser, pin-project-lite, serde, serde_core y serde_derive). El archivo de bloqueo incluye plataformas adicionales. Solo estaban disponibles localmente las versiones afectadas de los cinco paquetes retirados. Se requiere una auditoría actualizada antes de una publicación. No es un análisis antimalware ni una certificación.

## Límites para publicación

Faltan una instalación y desinstalación completas en un Windows desechable, Windows 10, firma de código, una prueba prolongada de fugas y una medición sostenida de FPS. No se cubrieron todas las combinaciones de diálogos, monitores, DPI, lectores de pantalla y permisos. No se probaron en la red real cambios de DNS ni ajustes de inicio, energía o cierre de aplicaciones personales. La aplicación compara servidores sin aplicar cambios persistentes. Los sensores y los contadores de red dependen del hardware y los permisos. Windows Update y la papelera se gestionan desde Windows. El asistente no atribuye a cada aplicación un consumo de batería sin datos suficientes.

Consulta [las referencias funcionales](REFERENCIAS-3.md), la [guía rápida](../LEEME.txt) y [el registro de cambios](../REGISTRO_DE_CAMBIOS.md).

## Comprobación del ejecutable entregado

En el binario definitivo la ventana apareció a los 1.086 ms. En una segunda ejecución de la copia de entrega tardó 1.057 ms. No se verificó el objetivo de menos de un segundo. La prueba de ventana observó 56,12 MB residentes y 26,92 MB privados en Inicio con 0,252 % de CPU. Maximizar, restaurar, minimizar y volver a restaurar dieron los estados solicitados. Al minimizar se midieron 48,61 MB residentes, 19,36 MB privados y 0,016 % de CPU. Al restaurar volvió a 56,20 MB residentes. Son muestras cortas del binario definitivo y complementan el recorrido anterior.

El ejecutable ocupa 4.556.800 bytes frente a 5.246.464 en la base. La guía y los avisos de terceros acompañan el ZIP y el MSI. Se contrastaron los hashes de las tres entradas del ZIP y de los archivos extraídos del gabinete de instalación. Se reabrió el MSI para comprobar el tamaño del gabinete y leer las tablas de archivos, acciones, diálogo, icono y acceso directo. No se ejecutó la instalación. El MSI está destinado al usuario actual y registra la desinstalación a través de Windows Installer.

La entrega queda en `C:\dev\PULZEH\output\entrega-3` con el ejecutable, ZIP, MSI y SHA256SUMS.txt. Para abrir la aplicación desde PowerShell se usa el comando siguiente.

```powershell
& 'C:\dev\PULZEH\output\entrega-3\PULZEH.exe'
```

## Historial y recuperación

El remoto configurado coincidió con el proyecto indicado. La carpeta .git original es de solo lectura y main sigue en 9e3d45b. La reconstrucción se guardó con un directorio Git independiente en target/historial-3, rama reconstruccion-3, y una copia local en output/entrega-3/reconstruccion.bundle. Los archivos del proyecto están modificados en el directorio de trabajo original. No hubo publicación ni cambios en el remoto.

| Commit local | Contenido |
|---|---|
| b8e69ec | Punto de recuperación, incluidas las 26 capturas previas |
| 77e4a95 | Decisión de intervención y diagnóstico DNS |
| fe20086 | Cinco secciones, marca, limpieza y temas |
| 801f325 | Ventana y dibujo nativos, pruebas de clic y limpieza |
| 21eead1 | MSI, ZIP y avisos de terceros |
| 8b41d5d | Documentación, capturas y pruebas comparativas |

El último commit del paquete Git añade este informe. Para inspeccionarlo sin cambiar el árbol principal se puede clonar el bundle en otro directorio con la selección explícita de la rama reconstruccion-3.
