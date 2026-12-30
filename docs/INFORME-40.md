# PULZEH 4.0 · Evaluación del 27 de diciembre de 2026

## Incidente de la versión 3.3

Defender registró la ejecución de PULZEH.exe y la detección Trojan:Win32/Bearfoos.A!ml el 26 de diciembre. Confirmó la cuarentena de la copia temporal a las 16:31:09 y de los ejecutables de entrega y compilación a las 16:33:40. Al examinar los paquetes, también identificó el ejecutable en el portable, el ZIP de instalación y el MSI. Hubo diez registros de cuarentena de PULZEH con código de operación cero, incluidas copias intermedias. Son diez acciones del antivirus, no diez familias de malware. El último evento de corrección observado fue a las 16:42:22. La carpeta de entrega se volvió a analizar sin detecciones.

La versión 3.3 está retirada. No utilizar las copias ni los restos de sus paquetes. El código histórico tiene una protección que impide recompilar por accidente la versión 3.3.0 desde la raíz. No se restauró la cuarentena, no se añadieron exclusiones y no se enviaron muestras manualmente a terceros.

### Qué se pudo comprobar

- Coincidieron 78 archivos de código y compilación con el paquete de fuentes de 3.3 antes de bloquear la compilación.
- Se cotejaron 145 paquetes locales con Cargo.lock. Otros 163 no estaban en la caché. Para el árbol de Windows x64 se contrastaron los 6.466 archivos de los 93 paquetes de dependencias con sus archivos empaquetados. No se encontraron diferencias.
- La base local de cargo audit, con 1.691 avisos, informó cero vulnerabilidades conocidas y cuatro avisos de falta de mantenimiento. La consulta del índice de paquetes se vio limitada por un bloqueo. No se verificó la vigencia de esa base.
- La revisión estática encontró operaciones sobre memoria residente y prioridad, consultas de procesos, acceso al inicio de Windows y utilidades del sistema. La búsqueda de llamadas habituales de inyección no dio coincidencias en el código propio examinado. No es una auditoría exhaustiva del binario.
- El registro contiene el fin de un examen rápido el 26 a las 16:40:28. El 27, Defender examinó la carpeta completa del proyecto de 13:54:52 a 13:56:51 y comunicó cero amenazas. No se realizó un análisis sin conexión ni se reinició el equipo.

**Límite del diagnóstico.** No está establecida la causa de la detección. No se puede confirmar un falso positivo, descartar que hubiera otros cambios en el equipo ni garantizar que esté limpio.

## Diseño y funcionamiento de 4.0

Nueva aplicación local en C# y WPF, separada del proyecto anterior. Usa el compilador de .NET Framework de Windows. La pantalla inicial solicita una revisión de solo lectura. La interfaz muestra el tamaño lógico de los candidatos, el volumen de los seleccionados y, tras la limpieza, el cambio de espacio observado en la unidad. Esa última medida también puede variar por actividad de otros programas.

- Se revisan cachés y temporales antiguos en ubicaciones concretas. Los temporales y duplicados quedan desmarcados inicialmente. Para borrar se necesita confirmación. La eliminación no pasa por la papelera.
- La revisión de duplicados multimedia usa tamaño y SHA-256. Antes de eliminar vuelve a comprobar identidad, contenido y la copia que quedará disponible. Solo se compara el contenido principal.
- El motor de energía lee los modos configurables de la fuente elegida o los planes de Windows. El cambio temporal intenta restaurarse a los 30 minutos o al cerrar normalmente. Se confirmó la lectura de tres modos. Los cambios y la restauración se probaron en una simulación. No se alteró la energía real del usuario.
- Arranque abre la página de inicio de aplicaciones de Windows. La edición no incluye la instrumentación de red ni el recorte de memoria de otros procesos de la 3.3. No se midió una mejora general de velocidad del PC.

## Evidencia de esta entrega

Se aprobaron las 27 comprobaciones del banco de pruebas. Se usaron archivos sintéticos en un directorio exclusivo. La aplicación analizó 512 temporales de 32 KiB en 217 ms y los eliminó en 1.515 ms. El espacio disponible aumentó en 16.777.216 bytes. Se conservó un archivo de control y un nuevo análisis encontró cero candidatos. Se probaron también archivos abiertos, protegidos, alterados y vinculados, cancelación y la conservación de originales.

La primera versión de la interfaz 4.0 registró 145,531 MB residentes en reposo. Se eligió el dibujo por software. En la compilación final se observaron 76,800 MB con la ventana visible y 73,028 MB minimizada. Se midieron 0,073 % de CPU en reposo visible y 0,008 % al minimizar durante intervalos de doce segundos. La ventana apareció en 970 ms. Son mediciones locales con cachés y carga variables, no una comparativa con otros productos. Las capturas usan ejemplos de archivos y la lectura de disco del equipo.

El ejecutable, el ZIP portable y el ZIP de fuentes se examinaron por separado con Microsoft Defender sin alertas. La huella SHA-256 del ejecutable final es 987B45DE68520990A4A2E2086FAEAE07D2A0B426B9D02AE82103BDBDF092C66E. El binario local no tiene firma digital.

Se extrajo el ZIP en una carpeta nueva. La copia extraída coincidió con la huella del original, pasó otro examen de Defender y completó la apertura, maximización, minimización, restauración y cierre.

Guía de compilación y pruebas en pulzeh4/README.md. Registro local de mediciones en docs/v40.
