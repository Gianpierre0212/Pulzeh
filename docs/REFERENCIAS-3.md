# Referencias funcionales y decisiones de PULZEH 3

Consulta del 25 de diciembre de 2026. Se revisaron las descripciones públicas y la documentación de los productos y las API. Las comparaciones de recursos solo corresponden a las compilaciones propias que se ejecutaron en este equipo. No se inspeccionaron binarios de terceros ni se incorporaron sus recursos.

| Referencia | Qué se tomó en cuenta y qué se decidió |
|---|---|
| [PC Manager](https://pcmanager.microsoft.com/en-US) | Acción inmediata y gestión del almacenamiento. El impulso aquí conserva archivos y separa la intervención del borrado. |
| [PC Assist](https://pcassist.microsoft.com/pcassist) | Diagnóstico guiado. Las explicaciones de PULZEH usan reglas locales con muestras del equipo. |
| [PowerToys](https://learn.microsoft.com/windows-insider/apps/powertoys) | Utilidades modulares. Se conservan accesos por teclado y se agrupan las tareas secundarias. |
| [Administrador de tareas](https://learn.microsoft.com/en-us/troubleshoot/windows-server/support-tools/support-tools-task-manager) | Uso por proceso, gráficas y arranque. El orden se mantiene estable durante la selección. |
| [Monitor de recursos](https://learn.microsoft.com/en-us/answers/questions/1136605/what-are-hard-faults-sec-in-resource-monitor) | Los fallos de página aislados no prueban escasez de RAM. Se exige poca memoria disponible y actividad baja del candidato. |
| [Process Explorer](https://learn.microsoft.com/en-us/sysinternals/downloads/process-explorer?redirectedfrom=MSDN) | Detalle bajo demanda de los procesos. No se instala ningún controlador para ampliar privilegios. |
| [RAMMap](https://learn.microsoft.com/en-us/sysinternals/downloads/RAMMAP) | La memoria residente y la disponible describen fenómenos distintos. No se vacía la lista de espera del sistema. |
| [System Informer](https://github.com/winsiderss/systeminformer/blob/master/SystemInformer/procprv.c) | Separación entre el proveedor de procesos y la interfaz. La muestra se entrega mediante un canal acotado. |
| [BleachBit](https://docs.bleachbit.org/doc/command-line-interface/index.html) | Vista previa antes del borrado. La lista se vuelve a validar al abrir cada archivo en exclusiva. |
| [CCleaner](https://www.ccleaner.com/ccleaner/health-check) | La revisión conjunta reduce pasos. No se usa una puntuación opaca ni se promete acelerar el equipo. |
| [Wise Disk Cleaner](https://www.wisecleaner.com/help/wisediskcleaner/how-to-use/common-cleaner.html) | Selección por categorías y revisión de cada archivo. Los registros y volcados no forman parte de la selección rápida. |
| [HWiNFO](https://www.hwinfo.com/about-software/) | Inventario y sensores por proveedor. Los datos ausentes permanecen sin lectura y WMI es opcional. |
| [Glary Utilities](https://www.glarysoft.com/support/computer-system-utilities.php) | El mantenimiento en una acción resulta práctico. Se excluyen las modificaciones generales al registro. |
| [Sensor de almacenamiento](https://support.microsoft.com/en-us/windows/experience/storage-filemanagement/manage-drive-space-with-storage-sense) | Windows conserva la responsabilidad sobre sus componentes y Windows Update. La aplicación abre el panel correspondiente. |

## Mecanismos de Windows

[Working set](https://learn.microsoft.com/en-us/windows/win32/memory/working-set) y [EmptyWorkingSet](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-emptyworkingset) explican el alcance del recorte. Retirar páginas residentes puede aumentar las recargas. No cambia la memoria comprometida de la aplicación ni acredita velocidad. Los candidatos deben estar minimizados, llevar al menos 180 segundos en ejecución y permanecer dos intervalos con CPU inferior al 1 % de un núcleo y sin E/S de disco registrada. El mínimo es de 96 MB. La condición de presión exige menos de un octavo de la RAM disponible y menos de 2 GB. Los umbrales son decisiones de producto y no límites de Windows.

[SetProcessInformation](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation) y [QoS](https://learn.microsoft.com/en-us/windows/win32/procthread/quality-of-service) permiten solicitar eficiencia y comprobar el estado anterior por identificador. La recomendación espera tres muestras con actividad. La gestión de [aplicaciones de inicio](https://support.microsoft.com/en-us/windows/experience/startup-boot/configure-startup-applications-in-windows) es parcial. Se conservan las entradas no compatibles en modo consulta.

El [diagnóstico de DNS](https://learn.microsoft.com/es-es/windows-server/networking/dns/troubleshoot/troubleshoot-dns-client) distingue la resolución del acceso IP. Una comparación puntual no justifica modificar el servidor, especialmente con una VPN o directivas de empresa. No hay intercambio automático de proveedores. La pérdida ICMP puede reflejar filtrado.

## Interfaz y mantenimiento

[Fluent](https://learn.microsoft.com/windows/apps/design/controls/navigationview) y [Apple](https://developer.apple.com/design/human-interface-guidelines/sidebars) sirvieron para estudiar la jerarquía de una barra lateral. [Linear](https://linear.app/changelog/2026-03-12-ui-refresh), [Raycast](https://manual.raycast.com/action-panel), [Arc](https://arc.net/farewell) y [CleanMyMac](https://macpaw.com/app-cleaner) se consideraron para explorar navegación y acciones contextuales. [Designer](https://designer.microsoft.com/FAQ.pdf#page=1), [Dribbble](https://dribbble.com/shots/14561614-A-Customized-System-Monitor-Desktop-Widget), [Behance](https://www.behance.net/search/projects/pc%20monitor), [Mobbin](https://mobbin.com/glossary/sidebar) y [Awwwards](https://pwa-book.awwwards.com/chapter-5) se consultaron como referencias visuales, sin reutilizar logotipos ni interfaces. Se eligieron dos trazos inclinados sobre una base, tipografía Segoe UI del equipo y contraste medido en ambos temas.

Se mantuvo [egui](https://github.com/emilk/egui/blob/main/crates/eframe/README.md) con integración directa de winit y AccessKit. [Slint](https://github.com/slint-ui/slint) e [Iced](https://docs.iced.rs/iced_core/backend/enum.Backend.html) eran opciones para una capa declarativa, con el coste de reescribir vistas y pruebas. [GPUI](https://github.com/zed-industries/gpui/blob/main/README.md) orienta el dibujo a GPU. [WinUI 3 y Windows App SDK](https://learn.microsoft.com/en-us/windows/apps/winui) ofrecían controles nativos, con otra cadena de despliegue y una capa adicional de integración. No se midieron esos cuatro entornos. La prueba local de egui con WGPU y DirectX 12 superó 484 MB residentes. El diseño elegido evita el contexto 3D y sus búferes mediante un rasterizador propio. El coste se traslada a la CPU al redibujar, en particular con pantallas grandes.


## Comprobaciones adicionales de la versión 3.1

- [GetSystemTimes](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes) y [GetPerformanceInfo](https://learn.microsoft.com/windows/win32/api/psapi/nf-psapi-getperformanceinfo) para las muestras globales de CPU y memoria.
- [GetFileInformationByHandle](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getfileinformationbyhandle) para la comprobación de identidad al abrir el archivo en exclusiva.
- [VerQueryValueW](https://learn.microsoft.com/windows/win32/api/winver/nf-winver-verqueryvaluew) para leer el campo de empresa de los programas de inicio. El dato no acredita la firma del editor.
- [DnsQuery_W](https://learn.microsoft.com/windows/win32/api/windns/nf-windns-dnsquery_w) para la comparación voluntaria de tiempos de resolución.
- [Record.ReadStream](https://learn.microsoft.com/windows/win32/msi/record-readstream) y [AdminExecuteSequence](https://learn.microsoft.com/windows/win32/msi/suggested-adminexecutesequence) para inspeccionar el contenido y probar la extracción administrativa de Windows Installer.

## Comprobaciones adicionales de la versión 3.2

- [PSAPI_WORKING_SET_BLOCK](https://learn.microsoft.com/windows/win32/api/psapi/ns-psapi-psapi_working_set_block) para distinguir páginas exclusivas y compartidas en la prueba de ventana.
- [Installer.OpenPackage](https://learn.microsoft.com/windows/win32/msi/installer-openpackage) para abrir el MSI y consultar el destino y coste sin ejecutar la instalación.
- [RustSec 2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html) para el estado de mantenimiento de ttf-parser.
