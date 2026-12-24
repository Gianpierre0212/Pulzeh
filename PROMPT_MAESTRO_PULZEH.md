# PULZEH · Prompt maestro de cierre para OpenCode y Codex

Trabaja como responsable de producto, diseño de interfaces para Windows e ingeniería Rust. Te autorizo a modificar directamente el proyecto PULZEH en C:\dev\PULZEH, compilarlo, probarlo y guardar avances en Git local. Habla conmigo en español. Mantén en español la interfaz, los comentarios útiles, los nombres nuevos del dominio y la documentación. Respeta los identificadores externos y las convenciones de Rust.

**Tu encargo es entregar una versión candidata que pueda usar a diario.** Quiero un rediseño completo, un diagnóstico fácil de entender, mantenimiento con efectos comprobables y bajo consumo. El diseño actual no me convence. Puedes sustituir su composición por completo. Conserva la identidad PULZEH, mis logotipos, la funcionalidad útil y la compatibilidad con mis preferencias y respaldos.

Trabaja hasta implementar y verificar el alcance obligatorio. Una propuesta o una maqueta son pasos intermedios. Si algún punto está bloqueado, resuelve el resto y explica el impedimento exacto. Respeta los permisos del entorno. No esperes mi aprobación para decisiones ordinarias de diseño o programación.

## 1. Evita repetir trabajo

- Lee las instrucciones del repositorio. Examina git status, los commits recientes, Cargo.toml, src, pruebas y las secciones vigentes de PLAN_MAESTRO.md, RENDIMIENTO.md, SEGURIDAD.md y PRUEBAS.md. Los informes históricos contienen afirmaciones desactualizadas. Comprueba el código y ejecuta la aplicación.
- Si ya existe un registro de avance de este encargo, retómalo. Usa una única tabla breve en PLAN_MAESTRO.md con requisito, estado, evidencia y siguiente acción. Identifica qué cambió desde el último commit revisado. Conserva el trabajo del usuario y del otro agente. Si detectas edición simultánea de un archivo, evita sobrescribirla.
- Mantén Rust, egui y eframe en esta entrega. Evita migraciones, servicios residentes, dependencias pesadas y reescrituras sin un problema medido. Conserva la versión actual hasta validar la candidata. No publiques ni hagas push.
- Antes de modificar, compila en release con Cargo.lock y registra consumo, versión, tamaño y capturas de las pantallas principales si tienes acceso visual. Limita la exploración inicial a los problemas que afecten a los criterios de cierre.

## 2. Investiga mediante ingeniería inversa de comportamiento

Estudia cómo resuelven otras aplicaciones las tareas más importantes. Dedica una sola ronda de investigación a estas referencias y pasa a implementar.

- [Microsoft PC Manager](https://pcmanager.microsoft.com/en-us) para la revisión del equipo, el acceso al mantenimiento y la comunicación de resultados.
- [PowerToys](https://github.com/microsoft/PowerToys) para organizar herramientas y preferencias. Consulta código abierto cuando sea útil y respeta sus licencias.
- [Process Explorer](https://learn.microsoft.com/en-us/sysinternals/downloads/process-explorer) para la jerarquía, la densidad de información y el detalle de procesos.
- [Diseño de aplicaciones Windows](https://learn.microsoft.com/en-us/windows/apps/design/basics/app-silhouette) y [NavigationView](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/navigationview) para composición, navegación, selección y adaptación al tamaño.

Analiza tres recorridos concretos. El primero es averiguar por qué el equipo va lento. El segundo es liberar espacio sabiendo qué se perderá. El tercero es identificar la aplicación que consume recursos. Para cada uno registra número de pasos, qué evidencia muestra la herramienta, qué cambia realmente y cómo se vuelve atrás. Identifica una ventaja verificable que PULZEH pueda ofrecer en ese recorrido.

Usa documentación pública, capturas oficiales, código con licencia compatible y observación de caja negra autorizada. Si están disponibles, [Process Monitor](https://learn.microsoft.com/en-us/sysinternals/downloads/procmon) y [Windows Performance Recorder](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/windows-performance-recorder) pueden ayudar a estudiar actividad de archivos, registro y CPU. Para operaciones que alteren el sistema utiliza una máquina virtual desechable con datos ficticios y estado restaurable. Limita las trazas al ensayo, mantenlas locales y exclúyelas de Git. Si faltan herramientas, usa las mediciones propias y declara las limitaciones.

Distingue observación, hipótesis y conclusión. No atribuyas algoritmos internos a un competidor por cómo se ve una pantalla. Implementa soluciones propias con APIs documentadas. Respeta licencias, controles de acceso y privacidad. No extraigas recursos propietarios ni copies la interfaz literalmente. Si no dispones del producto de referencia, identifica la comparación como documental. Solo afirma superioridad en métricas comparadas bajo condiciones equivalentes.

## 3. Alcance obligatorio, en orden

### A. Fiabilidad y consumo

Reproduce primero el problema de CPU al entrar en Hardware. Mide la CPU del proceso y del sistema por separado. Comprueba entradas repetidas, desplazamiento, movimiento del ratón, cambio de vista, pérdida de foco y minimización. Investiga consultas repetitivas, esperas en el hilo gráfico, creación de hilos, muestras obsoletas, repintados, texturas y memoria retenida. Corrige las causas demostrables.

Separa muestreo y dibujo. Comparte inventarios, limita colas e historiales, evita duplicar tareas y pausa gráficos y animaciones invisibles. Las lecturas lentas deben ejecutarse fuera del hilo gráfico. El historial debe reflejar el tiempo real con los perfiles de 1 y 3 segundos. Estabiliza el orden de procesos mientras el usuario lee o selecciona. Aplica duración mínima, histéresis y enfriamiento a las alertas. Un pico aislado de un núcleo no debe repetir una alerta cada segundo.

### B. Rediseño visual integral

Diseña una herramienta de escritorio sobria, rápida y reconocible. El usuario debe entender en cinco segundos el estado del equipo, la causa más relevante y la acción que puede tomar. Construye dos composiciones sencillas de Inicio, elige la más clara según legibilidad, espacio y pasos necesarios, y lleva esa dirección a todas las pantallas. No emplees más de una ronda en elegir.

**Dirección visual propuesta**

- Usa una barra lateral compacta con el logo proporcional, grupos claros y una única selección activa. Alinea estado en vivo y versión en el pie. Conserva las rutas y atajos actuales al reorganizar la navegación.
- En Inicio coloca un diagnóstico breve con una acción principal, un gráfico histórico útil con selector de recurso y un resumen de CPU, memoria, disco y red. Debajo presenta hasta tres hallazgos ordenados por impacto. Si todo está bien, explica qué se comprobó. Evita inventar una puntuación de salud.
- Haz que Optimizar sea un flujo de revisión, selección, confirmación y resultado. En Procesos y Almacenamiento prioriza tablas alineadas, búsquedas, unidades consistentes y un panel de detalle. En Hardware agrupa inventario y sensores. En Internet separa conexión, tráfico y diagnóstico. Presenta el asistente como una consulta contextual breve con evidencia y acción. Aplica el mismo lenguaje visual a Herramientas, Preferencias, estados vacíos, errores y diálogos.
- Define en un solo módulo colores semánticos, tipografía, espaciado, radios, iconos, foco y estados. Como punto de partida usa fondo grafito azulado #0D141C, superficie #16212D, texto #EFF5FA, turquesa #37D6BE y azul #82AEFF. En claro prueba #F4F7FA, blanco, #142234, #006F65 y #235CAC. Ajusta tras medir contraste. Reserva ámbar y rojo para avisos. Evita colorear cada bloque, repetir tarjetas idénticas, adornos grandes o animaciones continuas que no aportan datos.
- Usa una escala de espaciado de 4, 8, 12, 16 y 24 puntos. Favorece etiquetas legibles, cifras alineadas e iconos coherentes. Revisa logo transparente en claro y oscuro, icono de ventana, separadores, texto truncado, márgenes del scroll y áreas de pulsación. Mantén navegación por teclado, foco visible, contraste mínimo 4,5 a 1 en texto normal y movimiento reducido.
- La rueda debe desplazar la página sin mover ejes de CPU o RAM. Mantén escala de 0 a 100 %, etiquetas dentro del gráfico e identificadores estables y únicos. Usa transiciones breves de 120 a 180 ms solo mientras exista movimiento. No interpolar números como si fueran muestras reales.

### C. Mantenimiento real y seguro

Completa un recorrido de principio a fin. El usuario pulsa Revisar equipo, recibe un diagnóstico basado en las muestras, elige acciones compatibles, revisa su impacto y pulsa Aplicar selección. Ejecuta las acciones aprobadas en orden, con progreso, cancelación entre pasos y resultados individuales. Revalida los objetivos justo antes de actuar. Una tarea fallida debe conservar los resultados anteriores. Evita acciones vacías, dobles ejecuciones y mensajes de éxito prematuros.

- **RAM y procesos.** Identifica presión sostenida y aplicaciones relevantes. Permite elegir procesos elegibles en segundo plano. Explica recarga de páginas y posibles costes. Verifica PID, creación, sesión, ruta y criticidad. Excluye procesos del sistema, seguridad, el propio monitor y objetivos dudosos. Compara memoria de trabajo y memoria disponible antes y después, incluida otra lectura posterior. No llames mejora persistente a una caída transitoria. Nunca recortes la memoria de PULZEH para maquillar las mediciones.
- **Disco.** Aprovecha las doce categorías existentes. Prioriza exactitud, vista previa, ruta, antigüedad, volumen, selección y exclusiones. Mantén el borrado desmarcado por defecto y exige confirmación específica con número, tamaño y consecuencias. Revalida archivos, rechaza enlaces y elementos cambiados o en uso. Conserva la comprobación final de duplicados con el original abierto. Distingue bytes procesados y espacio libre observado. Nunca borres documentos, credenciales, cookies, sesiones, descargas ni componentes de Windows como limpieza automática.
- **Internet.** Integra señal, adaptador, tráfico, latencia al router, DNS y acceso externo. Explica dónde parece estar la incidencia y ofrece una acción pertinente. Identifica destinos y consumo de pruebas externas antes de iniciarlas. Si se vacía la caché DNS, pide confirmación y comprueba el resultado. Muestra la cobertura de TCP por aplicación. Distingue conexión, puerto y bytes medidos. No prometas aumentar el ancho de banda contratado.
- **Asistente.** Por cada hallazgo muestra dato, periodo observado, interpretación, siguiente paso y forma de comprobar el resultado. Si faltan datos, dilo. Usa las reglas locales existentes. No añadas una suscripción, un servicio remoto ni un modelo pesado.

Durante el desarrollo prueba las operaciones con adaptadores simulados, archivos temporales propios y procesos auxiliares. Mi autorización para desarrollar no autoriza borrar mis archivos, cerrar mis programas, cambiar mis DNS, registro, energía, inicio o protecciones, instalar controladores ni elevar privilegios. Pide permiso específico si resulta imprescindible intervenir en mi equipo. Mantén desactivadas las acciones peligrosas cuando la identidad o el respaldo sean inciertos.

## 4. Validación y criterios de cierre

1. Ejecuta cargo fmt --check, cargo check --locked, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked, cargo audit y cargo build --release --locked. Documenta fallos, pruebas omitidas y avisos. Una auditoría de dependencias no equivale a un análisis antivirus.
2. Añade pruebas para alertas repetidas, selección estable, métricas ausentes, contadores reiniciados, PID reutilizado, archivos modificados, cancelación, fallos parciales, resultados sin duplicar y restauración. Prueba al menos un recorrido de mantenimiento completo con datos ficticios.
3. Ejecuta el binario final. Verifica todas las vistas en ambos temas. Comprueba el tamaño mínimo admitido, 1366×768 y 1920×1080, incluyendo escala del 125 % y una escala alta disponible. Prueba teclado, scroll, diálogos, cambio rápido de vista y reducción de movimiento. Captura antes y después con datos ficticios o anonimizados. Si no puedes ver una pantalla, marca esa comprobación como pendiente.
4. Usa pruebas/medir.ps1 y pruebas/resumir.ps1 en PowerShell. Realiza dos recorridos completos comparables del ejecutable final sin compilaciones simultáneas. Descarta interrupciones. Registra equipo, versión, hash, CPU media, p95 y máximo, consumo global, memoria residente y privada, hilos y handles. Comprueba estabilidad durante 30 minutos si el entorno lo permite. Compara con la línea base propia. La referencia histórica de Hardware fue 0,188 % de CPU media y 124,14 MB residentes en 4c6b887.
5. Objetivos para el equipo de referencia en reposo y sin análisis manuales: Hardware por debajo del 1 % de CPU media y del 3 % en p95, minimizada por debajo del 0,5 % de media, sin alertas repetitivas ni crecimiento sostenido de recursos. Busca menos de 100 MB residentes. Si no se alcanza, presenta el coste medido y la mejor variante estable. Investiga por separado cualquier pico del sistema. No ocultes datos ni sacrifiques precisión para cumplir una cifra.
6. Verifica que ningún ajuste real se ejecute sin autorización y que los errores sean visibles. Un riesgo de pérdida de datos, un bloqueo reproducible, una regresión grave o una medición inventada impiden declarar estable la versión. Corrige y repite las pruebas afectadas.

## 5. Límite del proyecto y entrega

Congela el alcance al empezar. Deja para otra versión la captura exhaustiva de bytes UDP, el cambio automático de servidores DNS, los controladores propios, soporte universal de sensores, IA generativa, migración de framework, firma comercial, instalador y actualización automática. No agregues módulos fuera de este encargo. No elimines capacidades existentes para reducir la lista de pendientes.

Haz un commit local en español por avance verificado. Usa git diff --check y revisa lo que vas a incluir. Excluye archivos personales, trazas, secretos y binarios de Git. Mantén una lista única de pendientes. Si OpenCode o Codex retoman la tarea, deben poder continuar desde el último commit y la evidencia existente.

Aplica como máximo dos rondas de pulido visual y dos de optimización de rendimiento. Si quedan objetivos secundarios incumplidos, documenta la diferencia y cierra la candidata. Si una operación sigue siendo insegura, desactívala y señala el bloqueo. No reinicies el proyecto ni abras otra fase por una idea opcional.

Entrega el ejecutable y el ZIP mediante pruebas/empaquetar.ps1, verifica su contenido y hash, y actualiza la documentación relevante. En tu respuesta incluye el comando cargo run --release --locked, rutas, mejoras visibles, cifras antes y después, pruebas, commits y un máximo de cinco pendientes priorizados. Indica qué se verificó con datos reales, qué se simuló y qué quedó bloqueado. No declares «100 % terminado» sin evidencia. Si el entorno solo permite revisar, describe con precisión qué acceso falta.

Empieza ahora por comprobar la versión actual y establecer la línea base. Continúa con el código, las pruebas y la entrega sin pedirme que pegue archivos o elija detalles rutinarios.
