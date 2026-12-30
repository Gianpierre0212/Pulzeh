# PULZEH 3.2.0 para Windows x64

26 de diciembre de 2026 · Pruebas locales en Windows 11 · Versión de evaluación sin firma

**Para probar la aplicación, usa el ZIP portable.** Los dos ZIP y el ejecutable pasaron el control de integridad. Microsoft Defender no detectó amenazas en los cinco archivos analizados. El asistente local completó la instalación y desinstalación en un entorno de prueba. Quedan abiertos el ciclo del MSI, Windows 10 y la revisión de las advertencias de dependencias.

## Abrir y desinstalar

La entrega está en `C:\dev\PULZEH\output\entrega-32`. Elige una sola opción. Cierra antes cualquier versión anterior. Comparten las preferencias y el historial del usuario.

| Archivo | Cómo se usa |
|---|---|
| `PULZEH-3.2.0-Windows.zip` | Extraer en una carpeta nueva y abrir `PULZEH.exe`. No requiere herramientas de desarrollo. |
| `PULZEH-3.2.0-Instalacion.zip` | Extraer y abrir `Instalar.exe`. Requiere .NET Framework 4.8. Conservar la carpeta extraída. Para desinstalar, cerrar el programa y volver a abrir ese asistente. |
| `PULZEH-3.2.0-x64.msi` | Paquete de prueba reservado para validar Windows Installer en un Windows desechable. |
| `LEEME.txt` y `LICENCIAS.txt` | Guía de uso, privacidad, desinstalación y avisos de terceros. |
| `SHA256SUMS.txt` y `reconstruccion.bundle` | Sumas de los archivos distribuidos e historial Git local. El respaldo no es necesario para ejecutar la aplicación. |

El ejecutable de la carpeta de entrega se abre con este comando de PowerShell.

```powershell
& "C:\dev\PULZEH\output\entrega-32\PULZEH.exe"
```

En **Inicio**, pulsa **Optimizar ahora**. Se toman cinco muestras. La intervención requiere presión sostenida y procesos minimizados e inactivos que cumplan los criterios. Puede terminar sin recortar memoria. Para eliminar archivos, hay que revisarlos y confirmar el borrado permanente en **Limpieza**. La [guía](../LEEME.txt) explica el diagnóstico de Internet, cuándo se hacen consultas externas, las preferencias y las copias de seguridad.

## Reconstrucción e identidad

Se conservaron los motores de Windows y se organizaron sus acciones en Inicio, Optimizar, Limpieza, Rendimiento y Ajustes. Las recomendaciones del asistente local se basan en lecturas reales. Se descartaron las puntuaciones sin mediciones, los recortes indiscriminados y los vaciados preventivos de DNS. La [investigación](REFERENCIAS-3.md) y el [informe anterior](INFORME-31.md) documentan el punto de partida.

El núcleo usa Rust, egui, winit, AccessKit, sysinfo y las API de Windows. El prototipo WGPU con DirectX 12 superó los 484 MB residentes. La aplicación actual rasteriza bajo demanda en CPU y presenta un búfer BGRA con GDI. Esta decisión reduce la memoria y puede aumentar el coste de algunos repintados. Las consultas lentas se ejecutan en segundo plano. Los historiales de CPU y RAM mantienen hasta 60 lecturas.

En 3.2 Hardware lee el modelo de CPU sin arrancar los contadores de rendimiento. El inventario se solicita por sección. La actividad de GPU en Equipo es opcional. Al minimizar se liberan la superficie de dibujo y las fuentes adicionales. También se eliminó el registro de arrastre de archivos que la ventana no utilizaba. El asistente de instalación en C# funciona de manera independiente.

La marca provisional PULZEH usa dos trazos inclinados, azul y turquesa. La navegación lateral se compacta en ventanas estrechas. El [archivo de identidad](../assets/identidad.txt) contiene el nombre y la descripción. El [README](../README.md) identifica los demás elementos que deben cambiar al distribuir otra marca.

![Inicio en modo oscuro](v32/inicio-oscuro.png)

[Inicio claro](v32/inicio-claro.png) · [Optimizar](v32/optimizar.png) · [Limpieza](v32/limpieza.png) · [Rendimiento](v32/rendimiento.png) · [Equipo](v32/equipo.png) · [Núcleos](v32/nucleos.png) · [Internet](v32/internet.png) · [Ajustes](v32/ajustes.png)

Se revisaron 24 capturas del búfer de la ventana de desarrollo. Se excluyeron las listas de procesos. El ensayo cambió la escala de la aplicación sin modificar la configuración del escritorio. Las vistas compactas permiten desplazarse para ver los accesos inferiores. La inspección visual no cubre todas las combinaciones posibles de monitor, escala y contenido.

[1024 × 600 al 100 %](v32/inicio-1024.png) · [1280 × 720 al 125 %](v32/inicio-1280.png) · [1366 × 768 al 100 %](v32/inicio-1366.png) · [1600 × 900 al 150 %](v32/inicio-1600.png) · [1920 × 1080 al 150 %](v32/inicio-1920.png) · [2560 × 1440 al 200 %](v32/inicio-2560.png)

## Dos recorridos con el ejecutable entregado

Se registraron 711 y 709 muestras durante dos recorridos de unos 310 segundos. El mayor intervalo entre lecturas fue de 0,54 s. Se excluyeron los tres segundos iniciales. La ejecución cortada a los 92,64 s se descartó. Los ensayos compartieron el equipo con otros procesos y con la prueba de resistencia. Los valores sirven para este equipo y estas cargas. Las fases se asignan por tiempo desde el lanzamiento e incluyen la transición entre vistas.

| Vista | RAM 2.0 (MB) | RAM 3.1 (MB) | RAM 3.2 A / B (MB) | Privada 3.2 A / B (MB) | CPU media 3.2 A / B |
|---|---:|---:|---:|---:|---:|
| Inicio | 130,18 | 36,93 | 36,18 / 33,59 | 18,26 / 18,51 | 0,290 % / 0,356 % |
| Hardware | 130,00 | 43,00 | 35,81 / 33,21 | 17,87 / 18,03 | 0,245 % / 0,308 % |
| Rendimiento | 131,66 | 45,74 | 44,51 / 42,25 | 25,73 / 26,16 | 0,689 % / 0,610 % |
| Procesos | 132,00 | 45,94 | 44,82 / 42,49 | 26,01 / 26,30 | 0,483 % / 0,476 % |
| Cambios | 132,39 | 45,56 | 44,55 / 42,14 | 26,00 / 26,14 | 0,350 % / 0,289 % |
| Minimizada | 133,52 | 38,38 | 30,08 / 27,95 | 11,44 / 11,86 | 0,006 % / 0,016 % |

Los MB son decimales. La memoria residente incluye páginas compartidas. La privada comprometida mide asignaciones y no se suma a la residente. La CPU es un porcentaje de la capacidad total. En Inicio se midió un 72,2 % y un 74,2 % menos de RAM que antes de la reconstrucción. La media minimizada del primer recorrido superó la meta de 30 MB por 0,08 MB. Las últimas lecturas fueron 29,82 y 27,39 MB.

El máximo de CPU de Hardware bajó del 6,144 % en 3.1 al 1,164 % y 1,337 %. Parte del trabajo se desplazó a Rendimiento, cuyos máximos fueron 7,656 % y 7,759 %. Los máximos de CPU son muestras por intervalo y no descartan picos más breves.

[Datos iniciales](v3/antes.csv) · [3.0](v3/nativo.csv) · [3.1](v31/medicion.csv) · [Ambos recorridos de 3.2](v32/medicion.csv)

## Ventana e interacción

En [tres ciclos](v32/ventana.csv) y [una repetición posterior](v32/ventana-revision.csv), la ventana apareció en 132, 90, 138 y 138 ms. Se comprobaron maximización, restauración, minimización y segunda restauración. Al minimizar desde Inicio, se midieron 22,91, 23,16, 22,93 y 20,39 MB residentes y un 0 % de CPU durante los intervalos observados. El recorrido por todas las vistas carga recursos adicionales.

En la última repetición, Windows registró 3,37 MB de páginas propias, 16,99 MB compartidas, 4,96 MB de compromiso privado, 10 hilos y 242 identificadores al minimizar. La medición usa QueryWorkingSet y no fuerza un recorte de PULZEH.

La prueba de dibujo usó 1575 × 950, descartó 20 cuadros de calentamiento y midió 180 repintados estáticos y 600 con puntero y desplazamiento sintéticos por repetición. En las cuatro series, **2.397 de 2.400 cuadros interactivos** se procesaron en 16,67 ms o menos. El percentil 95 osciló entre 7,21 y 7,85 ms. El máximo fue 27,41 ms. Se midió el trabajo de la aplicación. La frecuencia de presentación real del monitor queda sin confirmar. [Detalle por serie](v32/dibujo.csv).

## Resistencia

La primera ejecución se interrumpió a los 642,61 s y quedó fuera del análisis. El ejecutable entregado completó otra ejecución de **900,35 segundos** sin errores. Se recogieron 1.999 muestras y el intervalo más largo fue de 0,59 s. El [resumen por minuto](v32/resistencia.csv) incluye las lecturas anteriores a los 900 segundos. Las muestras de cierre solo se incluyen en los agregados generales.

Cada minuto se recorrieron Inicio, cuatro secciones de Hardware, Rendimiento, Procesos, Optimizar y Limpieza, con regreso a Inicio. No se realizaron intervenciones automáticas. La CPU media fue del 0,389 %, con un máximo del 6,191 %. La RAM residente media fue de 59,68 MB con un máximo de 65,88 MB. La memoria privada media fue de 31,40 MB y alcanzó 37,64 MB. Los máximos fueron 17 hilos y 680 identificadores.

| Regreso a Inicio | RAM (MB) | Privada (MB) | Hilos medios | Identificadores medios |
|---|---:|---:|---:|---:|
| Minuto 1 | 57,43 | 29,09 | 15,86 | 517,43 |
| Minuto 6 | 57,48 | 29,23 | 13 | 508,07 |
| Minuto 7 | 61,73 | 33,43 | 12 | 510 |
| Minuto 15 | 62,03 | 33,73 | 12 | 508 |

Entre el sexto y el séptimo regreso la RAM aumentó 4,25 MB. Entre el séptimo y el último, 0,31 MB. En los cinco últimos regresos se observaron 12 hilos, de 506 a 508 identificadores y de 61,93 a 62,08 MB residentes. La memoria tras este recorrido intensivo superó el objetivo de reposo de 50 MB y se mantuvo por debajo de la meta de uso habitual de 80 MB. No se identificó la causa del aumento. Quince minutos no permiten descartar una fuga lenta.

## Pruebas funcionales

Las comprobaciones de formato, compilación, Clippy con advertencias como errores y compilación release con bloqueo de versiones finalizaron correctamente. Se repitieron las 78 pruebas habituales y las tres adicionales por separado. Las 81 pasaron sin fallos.

- **RAM.** Un proceso propio de prueba pasó de 42.344.448 bytes residentes a 0 inmediatamente después del recorte de 3,84 ms. A los 2 segundos seguía en 0, a los 30 segundos registraba 217.088 bytes y a los 180 segundos, 602.112 bytes. Su CPU pasó de una lectura prácticamente nula a cero. La vuelta de páginas ilustra que el efecto es temporal. El ensayo no demuestra que otras aplicaciones vayan a responder más rápido.
- **Procesos.** En una ventana auxiliar propia se redujo y restauró la prioridad en 26,20 ms. EcoQoS se retiró al recuperar la ventana en 25,80 ms.
- **Limpieza.** Se eliminó un archivo de ensayo de 1.000.000 de bytes y se omitieron dos en 2,61 ms. El espacio libre observado pasó de 317.296.095.232 a 317.297.098.752 bytes. La diferencia de 1.003.520 bytes mide el volumen completo.
- **Protección de datos.** Las pruebas cubren, entre otros casos, cambios de identidad de archivos, conservación del original al tratar duplicados, enlaces duros y reutilización de identificadores de proceso. No se borraron archivos personales ni se cerraron otras aplicaciones. No se modificaron ajustes permanentes de red. La presión real de memoria, los distintos adaptadores, sensores y permisos requieren pruebas adicionales en otros equipos.

## Distribución y seguridad

El asistente verifica por SHA-256 el ejecutable, la guía y las licencias antes de copiar. El destino normal es `%LOCALAPPDATA%\Programs\Pulzeh32Local`. Crea un acceso en Inicio y no añade una entrada en Aplicaciones instaladas. Se usaron rutas aisladas dentro del proyecto para probar la instalación (470 ms) y la retirada (25 ms). Se comprobó también la clase del propio `Instalar.exe` y la apertura, el dibujo y el cierre del ejecutable instalado. El asistente rechazó archivos alterados o en uso, accesos ajenos y contenido adicional. [Instalación](v32/instalar.png) · [Desinstalación](v32/quitar.png).

El MSI conserva su propio destino `%LOCALAPPDATA%\PULZEH32`. Se cotejaron los tres archivos del gabinete incrustado, las tablas, el ámbito por usuario, los botones y el cálculo de coste. La extracción administrativa devolvió 1603. El registro indicó 2203 con acceso denegado a `C:\Windows\Installer\inprogressinstallinfo.ipi` y luego 2503 y 2502. La validación previa de `pruebas/validacion-vm.ps1` pasó sin instalar el producto. No había un Windows desechable ni un entorno Windows 10 disponible para el ciclo completo.

El 26 de diciembre, Microsoft Defender, motor 1.1.26110.10 y firmas 1.467.173.0, analizó individualmente el EXE principal, el asistente, los dos ZIP definitivos y el MSI. Los cinco análisis devolvieron código 0 sin detecciones. Esto se limita a los archivos y las firmas indicados. El ejecutable principal, el asistente y el MSI figuran como `NotSigned`. No había certificado de firma de código disponible. El manifiesto permite cotejar una copia con las sumas conocidas y no acredita al editor.

- SHA-256 de `PULZEH.exe` · `27078724A013BEAC806CC752D91C75EC6CAEF2BA5EFE713713C4EAAB13DB3586`
- SHA-256 de `Instalar.exe` dentro del ZIP · `508E4FBD9E2B32B8CBCA78FD31729372F26B1A0DA7EF6AA9C401858964E9418E`

La actualización de RustSec fue rechazada por la conexión (10061). La auditoría con la base local del 23 de diciembre, 1.691 avisos y el índice local revisó 309 dependencias. No informó vulnerabilidades conocidas en esa copia. Persisten **nueve advertencias**. Cuatro paquetes figuran sin mantenimiento (`ttf-parser`, `zbus_names`, `zvariant` y `zvariant_derive`) y cinco versiones fueron retiradas (`owned_ttf_parser`, `pin-project-lite`, `serde`, `serde_core` y `serde_derive`). En el árbol Windows x64 aparecen `ttf-parser`, `owned_ttf_parser` y `pin-project-lite`. En una copia de prueba faltaban paquetes de sustitución en la caché local. Se mantuvo el archivo de versiones compilable y las advertencias visibles.

## Historial y reproducción

La rama local `reconstruccion-32` parte de `ea7d6d2`. El repositorio original solo permite lectura de los metadatos Git en esta sesión. El historial independiente está en `target/historial-3` y el respaldo en `output/entrega-32/reconstruccion.bundle`. No se publicó nada en GitHub.

| Commit | Contenido |
|---|---|
| `d453533` | Consumo en segundo plano, ventana minimizada e interacción |
| `fdf3228` | Asistente reversible, guía, firma opcional y pruebas de distribución |
| Cabecera de la rama | Informe, tablas, capturas e instrucciones de reproducción |

El [README](../README.md) recoge los comandos para repetir los ensayos. Los resultados corresponden a esta máquina y no permiten afirmar superioridad frente a otros productos.
