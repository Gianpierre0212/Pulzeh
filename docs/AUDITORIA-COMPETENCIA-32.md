# PULZEH 3.2.0 frente a las 14 referencias del encargo

26 de diciembre de 2026 · Windows x64 · Código revisado en `8db443c`

**PULZEH implementa funciones reales de mantenimiento, pero la cobertura es parcial.** Las coincidencias más claras son la revisión del equipo, la gestión de procesos, la limpieza con confirmación, el diagnóstico de red y el seguimiento de recursos. Las mayores diferencias están en el alcance de la limpieza, la atribución del consumo a cada aplicación y la profundidad del diagnóstico.

El apartado 4 pide estudiar 14 referencias y desarrollar una solución original. Los apartados 9 a 13 especifican qué debe hacer el producto. El apartado 15 exige protecciones y el 17 exige resultados medidos. El encargo permite descartar funciones que introduzcan riesgo o complejidad. La ausencia de un editor de teclado o un desfragmentador, por ejemplo, no constituye por sí sola un incumplimiento.

## Cómo se comprobó

- Se cotejó el texto original con los controles de la interfaz, las funciones a las que llaman, la implementación en Windows y las pruebas de la entrega. Se revisaron las páginas oficiales enlazadas en la tabla.
- Se repitió `cargo test --locked --offline` en la revisión. Pasaron 78 pruebas, sin fallos. Las tres pruebas excluidas de la ejecución normal constan como superadas por separado en el [informe 3.2](INFORME-32.md). Las 81 pruebas incluyen formato de métricas, interfaz y reglas internas. No son 81 funciones competitivas validadas.
- La huella del ejecutable coincide con la del informe de entrega. No se instalaron competidores ni se midieron en paralelo. No se cambiaron los servidores DNS, el arranque ni los planes de energía del usuario. Esta auditoría no modifica la aplicación.
- **Probado** indica que se ejercitó el comportamiento descrito en una prueba concreta. **Implementado** indica que hay código y una ruta desde la interfaz. **Delegado** indica que Windows realiza el trabajo al abrir su propia herramienta. **Pendiente** identifica una carencia o una comprobación que falta. No se asigna un porcentaje de paridad porque las funciones tienen alcances y riesgos distintos.

## Comparación por producto

La primera columna enlaza la fuente de cada referencia. La última columna distingue el límite de PULZEH de la funcionalidad comparable. Las capacidades comerciales descritas por los fabricantes pueden depender de la edición.

| Referencia | Función comparable en PULZEH | Diferencia comprobable |
|---|---|---|
| [Microsoft PC Manager](https://pcmanager.microsoft.com/en-US) | Inicio revisa CPU, RAM y disco. Hay impulso de RAM, análisis de archivos grandes, limpieza y accesos a herramientas. | El impulso solo interviene automáticamente sobre RAM. Seguridad presenta estado de Windows. No se integró un escaneo y eliminación de amenazas ni gestión de ventanas emergentes. |
| [Microsoft PC Assist](https://pcassist.microsoft.com/pcassist) | Recomendaciones locales, diagnóstico de red y tráfico TCP por aplicación cuando hay contadores. | Sin límites de ancho de banda por aplicación. No registra todo el uso histórico de datos ni aporta todos los asistentes de Windows. |
| [Microsoft PowerToys](https://learn.microsoft.com/en-us/windows/powertoys/) | Atajos internos, herramientas agrupadas y navegación modular. | Principalmente una referencia de diseño. No hay equivalentes a FancyZones, Keyboard Manager o File Locksmith. |
| [Administrador de tareas](https://learn.microsoft.com/en-us/troubleshoot/windows-server/support-tools/support-tools-task-manager) | Procesos agrupados o individuales, CPU, RAM, E/S, estadísticas, prioridad, eficiencia, solicitud de cierre e inicio de aplicaciones. | Se solicita un cierre normal. No hay consola completa de usuarios y servicios ni [impacto medido al arrancar](https://support.microsoft.com/en-us/windows/experience/startup-boot/configure-startup-applications-in-windows). |
| [Monitor de recursos](https://techcommunity.microsoft.com/blog/askperf/using-resource-monitor-to-troubleshoot-windows-performance-issues-part-1/375008) | Gráficas, E/S por proceso y conexiones TCP. | No hay una vista equivalente de operaciones por archivo ni de fallos de página por proceso. La E/S agregada no equivale a tráfico de disco físico. |
| [Process Explorer](https://learn.microsoft.com/en-us/sysinternals/downloads/process-explorer) | Detalle bajo demanda con PID, ruta, firma, hilos, prioridad, memoria privada y recuento de identificadores. | Contar identificadores no permite localizar quién mantiene abierto un archivo. No hay búsqueda de DLL cargadas o identificadores concretos. |
| [RAMMap](https://learn.microsoft.com/en-us/sysinternals/downloads/rammap) | Memoria disponible, comprometida, caché del sistema y memoria residente y privada por proceso. | Sin mapa de páginas físicas, listas de espera por prioridad o instantáneas comparables. El recorte de RAM tiene un propósito diferente. |
| [BleachBit](https://www.bleachbit.org/features) | Análisis previo, selección por archivo y categoría, cálculo de espacio y eliminación confirmada. | Catálogo cerrado de orígenes y perfiles. Sin reglas de limpieza extensibles. Se conservan deliberadamente las sesiones del navegador. |
| [CCleaner](https://www.ccleaner.com/ccleaner/health-check) | Revisión de recursos, cachés y programas de inicio. | No incluye actualización general de programas ni limpieza de rastreadores e historial de navegación. |
| [Wise Disk Cleaner](https://www.wisecleaner.com/wise-disk-cleaner.html) | Categorías, selección recomendada, revisión individual y filtros. | Sin programación del borrado, desfragmentación ni TRIM propios. La limpieza automática destructiva por defecto contradiría el encargo. |
| [HWiNFO](https://www.hwinfo.com/about-software/) | Equipo, núcleos, GPU, discos, firmware, batería y temperaturas disponibles. | La cobertura térmica depende de los discos y de proveedores opcionales. No hay cobertura universal de CPU, GPU, placa y ventiladores. |
| [System Informer](https://systeminformer.sourceforge.io/) | Gráficas, lista de procesos, carga por aplicación y actividad de red. | No ofrece historial forense de procesos terminados, búsqueda de archivos bloqueados ni cierre individual de conexiones. |
| [Glary Utilities](https://www.glarysoft.com/glary-utilities/) | Revisión central, limpieza, duplicados y gestión de arranque. | No ejecuta una cadena de reparaciones con un clic. Se excluyó la limpieza general del registro por el riesgo y la falta de beneficio demostrado. |
| [Mantenimiento de Windows](https://support.microsoft.com/en-us/windows/experience/storage-filemanagement/manage-drive-space-with-storage-sense) | Limpieza propia de determinados temporales y accesos a Sensor de almacenamiento, Papelera y Liberador de espacio. | Las políticas de retención, las categorías administradas por el sistema y la limpieza de Windows Update se delegan en Windows. No hay una verificación propia del resultado de esas herramientas. |

## Qué sucede al pulsar «Optimizar ahora»

1. [Inicio](../src/interfaz/panel_principal/inicio.rs) inicia una revisión. El [asistente](../src/sistema/asistente.rs) promedia cinco muestras de CPU y RAM y consulta el espacio libre.
2. El [motor de decisión](../src/modelos/mod.rs) puede iniciar el recorte si hay presión actual, uso medio de RAM de al menos el 85 %, ausencia de limpieza y sin pausa vigente. Con CPU alta o poco espacio ofrece recomendaciones. El resultado también puede indicar que no hace falta intervenir.
3. El [selector automático](../src/sistema/impulso.rs) exige memoria disponible inferior al menor de dos límites, un octavo de la memoria física o 2 GB. Revisa dos intervalos adicionales de 850 ms y elige hasta dos aplicaciones minimizadas de la misma sesión con al menos 96 MB, 180 s de antigüedad, CPU por debajo del 1 % de un núcleo y sin E/S registrada en esas muestras.
4. El [módulo de mantenimiento](../src/sistema/mantenimiento.rs) vuelve a revisar minimización, sesión, identidad, criticidad y ruta. Solicita a Windows retirar páginas residentes. Informa de procesos afectados, cambio de memoria residente y RAM disponible. El seguimiento de los 30 y 180 s corresponde al equipo completo.
5. El botón central no borra archivos, cierra programas, activa EcoQoS ni cambia DNS. Los cambios con consecuencias para el usuario siguen teniendo acciones separadas. El margen de mejora está en presentar, al final de la revisión, acciones directas con evidencia y confirmación donde corresponda.

**Diferencia importante entre rutas.** La selección manual de varias aplicaciones y el botón de RAM de un proceso llaman a `Tareas::impulsar`. Conservan comprobaciones de destino, pero no pasan por `impulso::seleccionar` ni aplican todos sus umbrales de presión, antigüedad, actividad, cantidad y enfriamiento. Conviene unificar los controles de inactividad y explicar cualquier excepción manual antes de ejecutarla. La detección de programas sensibles depende en parte de términos en el nombre o la ruta. No acredita protección exhaustiva de todas las aplicaciones de seguridad.

## Limpieza, apartado 11.3

Las **12 categorías de la interfaz** no equivalen a 12 de los 17 puntos del prompt. Algunas dividen una misma familia y otras funciones están en vistas independientes.

| Elemento solicitado | Cobertura en 3.2 |
|---|---|
| Temporales del usuario | Revisa Temp del perfil. Distingue temporales, registros y otros. No incluye todo Temp en la recomendación rápida. |
| Temporales de Windows | Selección acotada a archivos .tmp y .temp de la raíz de Windows Temp, sujetos a antigüedad y permisos. |
| Cachés de aplicaciones | Parcial. Hay ubicaciones concretas. Falta un catálogo de aplicaciones instaladas con reglas propias. |
| Cachés de navegadores | Edge, Chrome y Brave en el perfil Default, con patrones de nombres limitados. No se cubren otros perfiles ni Firefox. |
| Instaladores abandonados | El buscador de archivos grandes identifica instaladores por tipo. No determina si están abandonados o si aún se necesitan. |
| Informes de errores | Archivo local de informes WER con extensiones permitidas. |
| Volcados | CrashDumps del usuario y algunos archivos en Temp. Sin selección rápida de volcados. |
| Miniaturas | Patrones de caché de miniaturas e iconos del Explorador. |
| DirectX | Archivos compatibles de D3DSCache. |
| Cachés gráficas | Reglas para NVIDIA DXCache. Sin limpieza general de todos los fabricantes. |
| Registros obsoletos | Archivos de registro temporales por extensión y antigüedad. No identifica todos los registros obsoletos de otras aplicaciones. |
| Restos de aplicaciones | Sin detección específica que compruebe desinstalación y propiedad de directorios residuales. |
| Papelera | Delegada. Abre la Papelera de Windows. |
| Archivos grandes | Búsqueda por ubicación y tamaño con revisión de resultados. El tamaño por sí solo no autoriza a eliminar. |
| Duplicados | Agrupa por tamaño y prefijo y compara el contenido. Revalida las copias y conserva un original. |
| Windows Update | Delegado. No hay limpieza propia ni medición del espacio recuperado por Windows Update. |
| Otras categorías oficiales | Accesos a herramientas del sistema. Sin enumeración integrada de todas sus categorías. |

La selección rápida marca seis grupos de caché. Los demás requieren revisión. Hay trabajo en segundo plano, cancelación, recuento de omitidos, confirmación y control de identidad. El análisis de temporales se corta al superar 50.000 entradas o alcanzar 8 s. Duplicados tiene límites de 120.000 entradas, 8.000 candidatos, 15 s y un presupuesto de comparación de 256 MiB. Un resultado parcial no significa que el resto del disco esté limpio. Falta una clasificación explícita de riesgo y utilidad por cada categoría.

**Prueba realizada.** En el perfil desechable se eliminó un archivo de 1.000.000 bytes y se omitieron dos. Otras pruebas cubren archivos cambiados, enlaces duros y duplicados. Esto no demuestra el resultado en cada navegador, perfil y versión de Windows.

[Categorización y borrado](../src/sistema/mantenimiento.rs) · [Inventario](../src/sistema/asistente.rs) · [Duplicados](../src/sistema/duplicados.rs) · [Archivos grandes](../src/sistema/utilidades.rs) · [Accesos a Windows](../src/interfaz/panel_principal/utilidades.rs)

## CPU, red, inicio y diagnóstico

| Apartado | Implementación comprobada en el código | Alcance pendiente |
|---|---|---|
| 11.1 · RAM | Selección automática, medición inmediata y seguimiento. Un auxiliar aislado pasó de 42.344.448 bytes residentes a 0, con 602.112 bytes residentes a los 180 s. | La prueba forzó la operación en un auxiliar. No demuestra la selección automática bajo presión real, ni una mejora de velocidad al regresar al programa. Faltan mediciones de recargas y respuesta al reactivarlo. |
| 11.2 · CPU | La vista Optimizar propone una aplicación minimizada tras tres lecturas al menos al 5 % de un núcleo. EcoQoS y la reducción temporal de prioridad se probaron y restauraron sobre una ventana propia. | La decisión de EcoQoS no integra de forma conjunta la antigüedad, E/S, procesos hijos, batería, temperatura y primer plano. No se cuantificó la mejora de latencia o consumo de energía. |
| 11.4 · Conectividad | Adaptadores, señal Wi-Fi, puerta de enlace, DNS, TCP, latencia, variación de latencia, pérdida y prueba de velocidad bajo petición. La reparación solo intenta vaciar la caché tras dos fallos de resolución y evidencia de alcance IP. Luego vuelve a consultar. | Un dominio y un destino ICMP no bastan para diagnosticar al proveedor. Falta validar una avería real controlada, la recuperación y los casos de VPN y red administrada. No hay ajuste automático de colas o congestión. |
| 11.4 · Servidores DNS | Tres rondas para Windows, Cloudflare y Google. Compara medianas y dispersión. Si la ventaja no es clara, recomienda conservar la configuración. | No hay selector para aplicar servidores ni reversión de una configuración persistente. La comparación por sí sola no cambia el adaptador. El prompt pedía investigar esta opción y exigía consentimiento para cualquier cambio. |
| 11.4 · Tráfico por aplicación | Cuenta conexiones y, por separado, usa los contadores TCP disponibles. Hasta 256 conexiones por muestra. La velocidad necesita dos lecturas. | Sin EStats no hay medición por aplicación. Enumera puertos UDP, pero no mide sus bytes. No identifica necesariamente toda la carga de un navegador o una videollamada. |
| 11.5 · Inicio | Lee las claves Run de usuario y equipo y las carpetas de inicio. Muestra estado, ubicación y editor declarado si se obtiene. La edición confirmada y el respaldo se limitan a entradas compatibles del usuario. | El impacto se muestra expresamente sin medir. Las sugerencias son generales. No se demostró un ciclo de deshabilitación, reinicio y restauración sobre un Windows desechable. |
| 11.6 · Automatización | Hay alertas de CPU y RAM, poco espacio, pérdida de enlace, carga alta por proceso y descarga de batería. La intervención opcional se limita a RAM, con persistencia, control por episodio y pausa. | No hay aprendizaje de una línea base individual de cada aplicación. Algunas lecturas se suspenden al minimizar o abandonar una vista. No se debe presentar como vigilancia continua de todos los procesos. |
| 12 · Monitorización | Gráficas e historiales acotados, carga de CPU por núcleo, GPU bajo demanda, almacenamiento, red, batería y sensores compatibles. | La disponibilidad depende de Windows y los proveedores. Las temperaturas de CPU y GPU pueden requerir LibreHardwareMonitor u OpenHardwareMonitor ya activos. No se verificó la frecuencia real del monitor ni todos los equipos. |
| 13 · Asistente | Interpreta temas, contrasta lecturas, identifica procesos destacados y deriva a herramientas. La detección de descarga de batería observa un intervalo mínimo de cinco minutos. | No identifica con precisión cuánta energía gasta cada aplicación. La correlación entre CPU y RAM no establece por sí sola la causa de una lentitud. |
| 15 · Seguridad | Hay comprobaciones de identidad, sesión, rutas y archivos, confirmaciones, historial y exclusión de algunas operaciones concurrentes. La consulta de antivirus registrados es de solo lectura. | No se acreditó coordinación completa entre dos instancias. Las comprobaciones de Defender hechas al empaquetar son externas al producto. No constituyen un antivirus integrado. |

### Evidencias para reproducir la revisión

- [Reglas de RAM](../src/sistema/impulso.rs), [lógica de las cinco muestras y CPU sostenida](../src/modelos/mod.rs), [ruta manual](../src/interfaz/panel_principal/inicio.rs), [EcoQoS y prioridad](../src/sistema/rendimiento.rs) y [acciones de Optimizar](../src/interfaz/panel_principal/optimizacion.rs).
- [Red y consultas DNS](../src/sistema/conectividad.rs), [tráfico por aplicación](../src/interfaz/panel_principal/internet.rs), [mediciones ICMP](../src/sistema/red.rs) y [prueba de velocidad](../src/sistema/velocidad.rs).
- [Entradas de arranque](../src/sistema/inicio.rs), [diagnóstico](../src/sistema/diagnostico.rs), [proveedores de sensores](../src/sistema/proveedores.rs), [seguridad](../src/sistema/seguridad.rs) y [muestreo por vista](../src/aplicacion.rs).
- [Mediciones de la versión 3.2](v32/medicion.csv), [resistencia](v32/resistencia.csv) y [pruebas gráficas](v32/dibujo.csv). El descenso de memoria comunicado anteriormente compara versiones de PULZEH. No hay una medición equivalente frente a un competidor.

## Qué corregir primero

1. **Igualar las protecciones de RAM.** Comprobar desde todos los botones los casos de actividad reciente, E/S, primer plano, cambio de identidad, presión insuficiente y repetición. En un entorno aislado, medir también cuánto tarda el programa afectado en volver a responder.
2. **Hacer más útil el resultado de Inicio.** Presentar la evidencia, el beneficio observado y una acción contextual para CPU, espacio o red. Mantener la confirmación separada del borrado y de los cambios sensibles.
3. **Completar la limpieza segura.** Mostrar alcance, riesgo, perfiles incluidos y motivo de cada omisión. Diferenciar las tareas que ejecuta PULZEH de las delegadas y comprobar cambios de espacio tras volver de Windows.
4. **Medir el impacto de inicio y la cobertura de red.** Validar el ciclo de arranque con una entrada de ensayo reversible. Mostrar qué porcentaje del tráfico se puede atribuir. Probar DNS, VPN y pérdida de enlace de forma controlada.
5. **Comparar con productos reales.** Usar máquinas desechables equivalentes, versiones identificadas, las mismas cargas, cachés y archivos de prueba, y varias repeticiones. Comparar tiempo hasta el resultado, archivos correctos y omitidos, errores, tiempo de reactivación, CPU y RAM, y facilidad de reversión. Separar funciones de pago y registrar qué delega cada producto en Windows.

**Conclusión.** La evidencia respalda una aplicación de mantenimiento funcional con controles propios y límites concretos. La fase comparativa del apartado 4 queda incompleta en observación directa, ensayos reproducibles y consumo de los rivales. El informe de la entrega ya detalla los límites de Windows 10, MSI, firma y dependencias. No existe base para declarar equivalencia total o superioridad frente a las 14 referencias.
