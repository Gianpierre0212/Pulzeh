# PULZEH 3.1.0 para Windows x64

26 de diciembre de 2026 · Entrega local de evaluación · Sin firma digital

## Qué se entrega

La versión portable está en `C:\dev\PULZEH\output\entrega-31`. El archivo `PULZEH.exe` se puede abrir directamente. Para trasladarlo hay un ZIP con el ejecutable, la guía y las licencias. El MSI por usuario está pendiente de una instalación completa en un Windows desechable.

```powershell
& "C:\dev\PULZEH\output\entrega-31\PULZEH.exe"
```

La primera acción recomendada es abrir **Inicio** y pulsar **Optimizar ahora**. Se toman cinco muestras. Si hay presión sostenida y candidatos adecuados, se intenta reducir la memoria residente de hasta dos aplicaciones minimizadas. Puede terminar sin modificar nada. La limpieza requiere selección y confirmación independientes.

## Reconstrucción y diseño

Se conservaron los motores de Windows y se reorganizó el producto en Inicio, Optimizar, Limpieza, Rendimiento y Ajustes. El asistente local explica los datos y ofrece acciones en contexto. Se descartaron el recorte indiscriminado, los vaciados preventivos de DNS y la puntuación de salud sin mediciones. La [investigación de productos y tecnologías](REFERENCIAS-3.md) recoge las fuentes y las alternativas consideradas.

Rust, egui, winit, AccessKit, sysinfo y las API de Windows forman la aplicación. Se sustituyó el contexto OpenGL por dibujo en un búfer BGRA presentado con GDI. El prototipo con WGPU y DirectX 12 superó los 484 MB residentes. Dibujar en la CPU reduce memoria y aumenta el trabajo en algunos repintados. Las consultas de GPU, procesos y hardware se activan según la vista. El muestreo usa canales acotados y los trabajos lentos se ejecutan en segundo plano.

PULZEH sigue como nombre provisional. El [archivo de identidad](../assets/identidad.txt) define el nombre y descripción para la ventana y los recursos. La marca usa dos trazos inclinados, azules y turquesas, con navegación lateral adaptable e iconos propios. El [README](../README.md) identifica los otros elementos que hay que actualizar al cambiar de marca, incluidos los identificadores del instalador.

![Inicio en modo oscuro](v31/inicio-oscuro.png)

[Inicio claro](v31/inicio-claro.png) · [Optimizar](v31/optimizar.png) · [Limpieza](v31/limpieza.png) · [Rendimiento](v31/rendimiento.png) · [Núcleos](v31/nucleos.png) · [Internet](v31/internet.png) · [Ajustes](v31/ajustes.png) · [1024 × 600](v31/inicio-1024.png) · [2560 × 1440](v31/inicio-2560.png)

Las imágenes se capturaron desde el búfer real de la ventana de desarrollo con el código de esta entrega. Se excluyeron del informe las listas de procesos. El porcentaje del medidor corresponde a la RAM ocupada en cada instante.

## Consumo del proceso

Se compararon [la versión anterior a la reconstrucción](v3/antes.csv), [3.0](v3/nativo.csv) y [3.1](v31/medicion.csv). El recorrido de 3.1 usó una copia con la misma huella SHA-256 que el ejecutable entregado. Se midió cada 400 ms durante unos 310 s, omitiendo los tres primeros segundos. Los MB son decimales. La CPU se expresa como porcentaje de la capacidad total. La memoria residente incluye páginas compartidas. La memoria privada mide asignaciones y no se suma a la residente.

| Vista | RAM anterior / 3.0 / 3.1 (MB) | Privada 3.1 (MB) | CPU anterior / 3.0 / 3.1 (%) | Máxima CPU 3.1 (%) |
|---|---:|---:|---:|---:|
| Inicio | 130,18 / 56,03 / 36,93 | 18,45 | 0,165 / 0,313 / 0,353 | 1,473 |
| Hardware | 130,00 / 55,93 / 43,00 | 24,03 | 0,162 / 0,273 / 0,388 | 6,144 |
| Rendimiento | 131,66 / 58,30 / 45,74 | 26,26 | 0,361 / 0,406 / 0,450 | 1,828 |
| Procesos | 132,00 / 58,76 / 45,94 | 26,45 | 0,193 / 0,354 / 0,530 | 2,030 |
| Cambios | 132,39 / 58,42 / 45,56 | 26,54 | 0,119 / 0,288 / 0,379 | 1,347 |
| Minimizada | 133,52 / 51,26 / 38,38 | 19,14 | 0,126 / 0,028 / 0,032 | 1,086 |

Se obtuvieron 712 muestras válidas. En Inicio la memoria residente bajó un 71,6 % frente a la versión anterior a 3.0. En Hardware se registró un pico del 6,144 % al entrar. Pasados los primeros cinco segundos de esa sección, la CPU media fue del 0,258 %. La reducción de memoria tiene un coste de CPU en varias vistas frente a la versión inicial.

En la prueba independiente de ventana, la primera aparición se detectó a los 554 ms. Se verificaron maximización, restauración, minimización y segunda restauración. En esa ejecución se midieron 51,54 MB en Inicio y 43,69 MB minimizada. Los objetivos de 50 y 30 MB, respectivamente, no se alcanzan de forma uniforme. Una medición de apertura no permite establecer un promedio de arranque en frío.

En 1575 × 950 se descartaron los 20 primeros cuadros y se midieron 180 repintados de Inicio. La media fue 7,100 ms, la mediana 6,592 ms, el percentil 95 fue 11,275 ms y el máximo 19,074 ms. En una segunda ejecución la media fue de 9,630 ms y el percentil 95 de 13,656 ms. El percentil 95 de ambos ensayos entra en el presupuesto de 16,67 ms de 60 Hz. Es tiempo de procesamiento y presentación de cada cuadro. No mide la frecuencia efectiva del monitor ni garantiza 60 FPS en todas las interacciones.

Las ejecuciones compartieron el equipo con otras tareas y pruebas. El costo al entrar por primera vez a Hardware incluye la inicialización de contadores e inventario. No se ha probado estabilidad durante horas ni se afirma superar a otra herramienta.

## Qué hace cada intervención y cómo se probó

- **RAM.** El modo inteligente requiere menos de una octava parte de la RAM disponible, con tope de 2 GB, y vuelve a comprobar la presión. Se consideran aplicaciones minimizadas de la sesión, con al menos 96 MB, antigüedad mínima de tres minutos, CPU baja y sin actividad de disco en las muestras de selección. Se validan identidad, permisos y criticidad. La intervención automática es opcional. El seguimiento usa la primera lectura disponible a partir de 30 y 180 s del resultado. Esa variación incluye otras aplicaciones.
- **Prueba de RAM.** El conjunto residente del auxiliar pasó de 42.332.160 bytes a 0 en la lectura inmediata y a los 2 s. Se midieron 229.376 bytes a los 30 s y 1.609.728 a los 180 s. El recorte tardó 4,88 ms. La CPU del auxiliar estaba por debajo de 0,001 % antes y se registró 0 % después. Esta prueba de la operación de Windows usó un auxiliar propio inactivo, por debajo del umbral del modo inteligente. No demuestra una mejora de velocidad, una reducción permanente de memoria privada ni el beneficio de recortar una aplicación en uso. En otra prueba se pulsó el botón principal y se verificó que tras cinco lecturas sin presión no se aplicara ningún recorte.
- **CPU.** Se comprobó con una ventana auxiliar que la prioridad bajase de normal a inferior y se restaurase al volver a mostrarla. También se rechazaron ambos ajustes con la ventana visible. La prueba de transición y comprobación tardó 26,30 ms con prioridad y 25,78 ms con EcoQoS. En uso normal la retirada se inicia al detectarse el cambio en el siguiente muestreo. La restauración depende de Windows y del cierre normal del programa.
- **Disco.** Las 12 categorías distinguen cachés, temporales, registros, volcados, informes y miniaturas. Las recomendadas se limitan a cachés. Al borrar se abre en exclusiva y se comprueban volumen, identificador, ruta final, atributos, enlaces, tamaño y fechas. En un perfil desechable se eliminó un archivo de 1.000.000 bytes y se omitieron dos en 2,22 ms. El incremento observado de espacio libre fue 1.003.520 bytes, sujeto a asignación del sistema de archivos y actividad concurrente. Se validó el rechazo de enlaces duros e identidades cambiadas. No se usaron archivos personales. Las funciones de Windows como la papelera y la limpieza del sistema se delegan a Windows.
- **Internet.** El vaciado de la caché DNS requiere dos fallos de resolución y acceso IP. La comparación voluntaria alterna el orden de Windows, Cloudflare y Google en tres rondas. Solo destaca una opción con series completas y separadas. Se probaron las reglas con datos controlados. No se modificaron servidores, VPN ni adaptadores. No se ejecutaron reparaciones ni pruebas de velocidad sobre la conexión personal.
- **Inicio de Windows.** El editor declarado se obtiene de recursos locales cuando la ruta es inequívoca. Se probó con un archivo de Windows y rutas rechazadas. No se presenta como firma ni se estima un impacto de arranque desconocido. Las entradas de usuario compatibles usan confirmación y respaldo. No se hicieron cambios reales de inicio durante estas pruebas.
- **Avisos.** La detección local evalúa carga sostenida, espacio, enlace y actividad de procesos cuando hay muestras. En equipos compatibles analiza la descarga de batería en intervalos de cinco minutos. Los avisos no borran archivos. Los sensores y las métricas de red por aplicación dependen de permisos, controladores y equipo.

## Calidad, seguridad y distribución

Se ejecutaron `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` y `cargo build --release --locked`. Pasaron 77 pruebas ordinarias. Las tres marcadas para ejecución separada corresponden al auxiliar y los dos ensayos adicionales de memoria y ventana, ejecutados aparte. Se probaron los nueve atajos, la selección y deselección de cachés, el estado vacío, la confirmación visible, el cierre del diálogo y el descarte de un resultado de error. Los datos controlados son exclusivos de las pruebas.

Se revisaron 24 capturas de la ventana y tres estados adicionales del banco de pruebas. Se verificaron 1024 × 600, 1280 × 720, 1366 × 768, 1600 × 900, 1920 × 1080 y 2560 × 1440. Se usaron escalas de interfaz del 100, 125, 150 y 200 % sin cambiar el escritorio. Queda pendiente comprobar varios monitores con DPI físico distinto y Windows 10.

Microsoft Defender analizó por separado el EXE, el ZIP y el MSI finales el 26 de diciembre. Los tres devolvieron código 0 sin detecciones. Es un resultado puntual. El EXE y el MSI carecen de firma Authenticode.

`cargo audit --no-fetch` revisó 309 dependencias con la base local RustSec del 23 de diciembre de 2026, con 1.691 avisos. La actualización en línea falló por conectividad restringida. La copia local no informó vulnerabilidades conocidas. Hubo nueve advertencias. Cuatro paquetes figuraban sin mantenimiento (ttf-parser, zbus_names, zvariant y zvariant_derive) y cinco versiones retiradas (owned_ttf_parser, pin-project-lite, serde, serde_core y serde_derive). De estos, el árbol Windows x64 incluye ttf-parser, owned_ttf_parser y pin-project-lite. Sigue pendiente revisar sustituciones con acceso actualizado al registro. Los avisos de terceros se incluyen en `LICENCIAS.txt`.

Se verificaron los tres archivos del ZIP y se leyó el gabinete incrustado directamente del MSI. Se compararon sus bytes y los hashes de los tres archivos extraídos. Se comprobaron propiedades, destino, acceso directo, botones y acciones de instalación y retirada en las tablas del paquete. Windows Installer devolvió 1603 en el ensayo administrativo, con acceso denegado a `inprogressinstallinfo.ipi` y errores 2503 y 2502. No se elevaron permisos. No había Windows Sandbox ni una máquina virtual disponible para probar instalación y desinstalación. Por ello se recomienda el portable. La carpeta prevista para el MSI es `%LOCALAPPDATA%\PULZEH31`. 3.0 y 3.1 comparten las preferencias. Cierra la versión previa antes de iniciar la siguiente.

## Historial y reproducción

La rama `reconstruccion-31` parte de `2266dcb`. El directorio Git original está restringido a lectura. Se guardó el historial local independiente en `target/historial-3` y en `output/entrega-31/reconstruccion.bundle`. No hubo publicación en GitHub.

| Commit | Avance |
|---|---|
| cff97b8 | Arranque, seguimiento de memoria, protección de ventanas y archivos |
| 08edfe5 | Diagnóstico contextual, comparación DNS y editor de inicio |
| d5ded1a | Primera muestra de CPU y pruebas de interacción y restauración |
| 21d3ed1 | Identidad de instalación y validación del gabinete |
| 9b55ffe | Capturas, documentación y comprobación de la entrega |

El commit que incorpora este informe figura en la cabecera de la rama incluida en el bundle. Para reproducir los ensayos consulta el [README](../README.md). En esta sesión PowerShell no pudo capturar la salida de Cargo mediante tuberías durante el empaquetado. Se guardaron los mismos metadatos y el árbol de licencias en archivos temporales y se pasaron al empaquetador local. Se cotejaron de nuevo los resultados. El manifiesto `SHA256SUMS.txt` se comprueba con `.\pruebas\comprobar-entrega.ps1`. Las sumas permiten comprobar integridad frente a una copia de confianza y no acreditan la identidad del editor.
