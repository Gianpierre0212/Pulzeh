> Histórico de versiones anteriores. Para 3.0.0 consulta el [informe vigente](docs/INFORME-3.md) y la [guía](README.md).

# Rendimiento y mediciones — PULZEH 2.0.0

## Rediseño 4f29f63, antes de los botones directos

El primer recorrido terminó a mitad de Procesos. En el segundo, completo, Hardware registró 0,137 % de CPU media, 1,338 % de pico y 125,56 MB residentes. Inicio registró 0,261 % y 124,88 MB. Son mediciones de la aplicación en un equipo con otras tareas activas. El consumo de memoria fue mayor que en 8c728a1. Este recorrido no incluye Optimizar ni sirve como validación del ejecutable posterior.

## Encargo anterior (prompt de 72af4b9)

### Línea base medida antes del rediseño

`target/release/PULZEH.exe` anterior (5 361 152 bytes, SHA-256 `F7A267B214BC84E15640569706A65822F63CD4B268CDAF1461E191D5E5896041`), recorrido completo de 310 s con `pruebas/medir.ps1` sobre `target/medicion/muestras-20261224034126.csv` (742 muestras; resumen con `pruebas/resumir.ps1 -Archivo`; la primera muestra es a los 3,21 s y la última a los 312,03 s):

| Fase | Muestras | CPU media % | p95 % | Máx % | SYS media % | Residente MB | Privada MB | Hilos máx | Handles máx |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Inicio | 136 | 0,914 | 1,641 | 2,373 | 5,286 | 119,93 | 106,53 | 21 | 437 |
| Hardware | 145 | 0,172 | 0,910 | 1,655 | 4,800 | 120,63 | 106,48 | 18 | 433 |
| Rendimiento | 144 | 0,288 | 1,166 | 1,425 | 4,883 | 122,21 | 112,84 | 15 | 566 |
| Procesos | 144 | 0,239 | 1,172 | 1,646 | 4,091 | 122,47 | 113,44 | 13 | 564 |
| Cambios de vista | 96 | 0,318 | 0,973 | 2,348 | 4,251 | 122,96 | 113,83 | 14 | 562 |
| Minimizada | 77 | 0,143 | 0,705 | 1,168 | 4,021 | 123,21 | 113,88 | 15 | 428 |

Referencia histórica de Hardware en `4c6b887`: 0,188 % de CPU media y 124,14 MB residentes. La fase Inicio de la línea base seguía incluyendo la portada animada; tras el rediseño la portada es estática y el repintado en reposo es una vez por segundo, por lo que la comparación directa es la del recorrido completo.

### Recorridos de 8c728a1

Los recorridos de 8c728a1 están en [primera medición](pruebas/recorrido-8c728a1-1.csv) y [segunda medición](pruebas/recorrido-8c728a1-2.csv), con 743 y 736 muestras. Hardware registró medias de 0,179 % y 0,173 % de CPU y 120,07 y 120,06 MB residentes respectivamente.

## Recorrido de 4c6b887 en Windows

Ejecutable optimizado de 5 360 640 bytes. SHA-256 D3532FD15FF048DC9BEAF736DD0020D054B60DCC5CB0084113C14956191B590E. La corrección posterior 451abd4 afecta a la recepción del resultado de duplicados. El recorrido corresponde al binario anterior a esa corrección. Datos en [recorrido-4c6b887.csv](pruebas/recorrido-4c6b887.csv).

| Fase | Muestras | CPU media % | p95 % | Pico % | Sistema media % | Sistema pico % | Residente MB | Privada MB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Inicio | 132 | 0,201 | 0,914 | 1,868 | 10,081 | 41,630 | 122,75 | 105,99 |
| Hardware | 140 | 0,188 | 0,929 | 1,600 | 12,404 | 34,513 | 124,14 | 105,06 |
| Rendimiento | 137 | 0,399 | 1,543 | 1,986 | 19,738 | 75,556 | 125,29 | 111,03 |
| Procesos | 135 | 0,446 | 1,702 | 2,179 | 13,323 | 28,043 | 125,36 | 112,09 |
| Cambios de vista | 92 | 0,218 | 0,913 | 1,142 | 15,496 | 61,875 | 125,87 | 113,12 |
| Minimizada | 75 | 0,109 | 0,679 | 0,695 | 14,840 | 35,780 | 126,06 | 113,21 |

La CPU del proceso se obtiene por diferencias del tiempo de procesador normalizado entre los procesadores lógicos. La del sistema se calcula mediante GetSystemTimes. Las filas se asignan por tiempo desde el lanzamiento. Los límites pueden diferir ligeramente del instante en que se dibuja cada vista. Se omiten los tres primeros segundos. Durante Cambios se alternan Hardware e Inicio cada dos segundos. Una primera ejecución interrumpida se descartó.

La fase Hardware no reprodujo el 100 % de CPU. La RAM residente media superó en aproximadamente 10 MB la referencia histórica de 114,1 MB. Las condiciones no fueron idénticas. Hubo otras tareas de desarrollo y compilación durante el recorrido. Una sola ejecución de cinco minutos no determina la causa de todos los picos del equipo, el consumo en reposo ni la estabilidad durante varias horas.

## Referencia histórica anterior a esta revisión

Todas las cifras de este documento son mediciones reales tomadas en la misma máquina de desarrollo con el ejecutable release. No hay valores estimados ni simulados. Las cifras principales de la versión 2.0.0 corresponden a diez ciclos completos ejecutados sobre `target/release/PULZEH.exe` (5 192 192 bytes, compilado con `--locked` y `version = "2.0.0"`), que incluye todo el alcance ampliado (perfiles, historial, duplicados, red ampliada, seguridad, inicio reversible y detalle de procesos).

## Entorno

- Windows 11 Pro, compilación 26300, 64 bits.
- AMD Ryzen 7 170 con Radeon Graphics: 8 núcleos físicos y 16 lógicos.
- 16 GB de RAM (16,37 GB decimales detectados).
- Pantalla 1920×1080 al 125 %.
- Equipo portátil con batería (por eso el script registra energía en cada muestra).
- Objetivo `x86_64-pc-windows-msvc`, perfil `release` con LTO, un solo `codegen-units`, `panic = "abort"` y `strip = true`.

## Metodología

Se usó un script de medición externo (`medir.ps1`, fuera del repositorio) que lanza el ejecutable release, espera a que aparezca la ventana, la trae al frente y muestrea cada 250 ms:

- **PULZEH CPU:** diferencia de tiempo de CPU del proceso entre muestras dividida por el tiempo transcurrido y por los 16 procesadores lógicos; se expresa como porcentaje de la capacidad total del equipo. Un 0,25 % equivale aproximadamente a un 4 % de un núcleo.
- **SYS CPU:** uso global del sistema a partir de `GetSystemTimes`.
- **EXT CPU (PowerShell/WMI):** suma del tiempo de CPU de los procesos `powershell`, `pwsh`, `WmiPrvSE` y `WMIC` presente, también como porcentaje de la capacidad total. Incluye al propio script de medición (PowerShell), por lo que su valor de reposo no es cero.
- **Procesos nuevos:** procesos `powershell`, `pwsh`, `WMIC` o `conhost` iniciados después del arranque de PULZEH. Si PULZEH no lanza utilidades, no debe aparecer ninguno.
- **Memoria:** `WorkingSet64` (WS) y `PrivateMemorySize64` (privada) del proceso, en MB decimales.
- **Hilos y handles:** máximos observados en cada fase.
- **Energía:** solo si `GetSystemPowerStatus` detecta batería; se registra el texto de estado durante la fase.

Cada ciclo mide: 12 s en Inicio, 18 s en Hardware, vuelta a Inicio con `Alt+1` y 8 s de observación, cinco alternancias `Alt+3`/`Alt+1` con 1,3 s en Hardware y 0,45 s en Inicio, y 10 s finales. Entre fases se activa la ventana con un clic en la barra de título (que no cambia de vista) y se envía el atajo. Durante los diez ciclos no se ejecutaron compilaciones, pruebas, capturas ni otros comandos que pudieran contaminar la medición; el propio equipo puede tener actividad de fondo ajena a PULZEH, que se refleja en SYS CPU.

La medición base de 1.0.0 usó el mismo tipo de muestreo (cada 250 ms y las mismas métricas), con 20 s en Inicio y 60 s en Hardware; entonces el cambio de vista se hacía con clics en la barra lateral y las fases de vuelta y cambios tenían 29 y 36 muestras. En 2.0.0 se usan atajos `Alt+3`/`Alt+1` con la ventana activada desde la barra de título. Se comparan valores por muestra y porcentajes, no totales.

## Tamaño del ejecutable

| Versión | Bytes | Tamaño | Diferencia |
|---|---|---|---|
| 1.0.0 | 6 711 296 | 6,71 MB | — |
| 2.0.0 (fase 15) | 4 987 392 | 4,99 MB | −1 723 904 bytes (−25,7 %) |
| 2.0.0 con alcance ampliado | 5 192 192 | 5,19 MB | −1 519 104 bytes respecto a 1.0.0 (−22,6 %) |

El alcance ampliado añade 204 800 bytes (+4,1 %) respecto al ejecutable de la fase 15; sigue siendo un 22,6 % más pequeño que el de 1.0.0.

## Resultados de la versión 2.0.0 con alcance ampliado (10 ciclos, 2026-12-23)

### Comparativa por fase

| Fase (n) | PULZEH CPU media / p95 / máx | SYS CPU media / máx | EXT CPU media / máx | RAM residente media / máx | RAM privada media | Hilos máx | Handles máx |
|---|---|---|---|---|---|---|---|
| Inicio (416) | 0,92 % / 1,95 % / 2,73 % | 2,7 % / 11,3 % | 0,95 % / 4,69 % | 115,7 / 117,1 MB | 102,6 MB | 18 | 417 |
| Hardware (630) | 0,22 % / 1,17 % / 2,73 % | 2,0 % / 10,9 % | 0,85 % / 5,86 % | 114,1 / 114,7 MB | 100,0 MB | 19 | 420 |
| VueltaInicio (279) | 0,97 % / 1,95 % / 3,91 % | 2,6 % / 13,7 % | 0,87 % / 5,08 % | 115,5 / 115,9 MB | 105,6 MB | 19 | 419 |
| TrasCambios (349) | 0,94 % / 1,95 % / 3,52 % | 2,6 % / 10,5 % | 0,88 % / 1,95 % | 115,9 / 116,3 MB | 107,0 MB | 15 | 413 |

La media por fase de las CPU se calcula sobre todas las muestras de los diez ciclos; la RAM, los hilos y los handles son los máximos observados. `VueltaInicio` y `TrasCambios` son fases con la animación de Inicio enfocada. En esta tanda la ventana también estuvo enfocada durante casi toda la fase `Inicio` (excepto el ciclo 1), de modo que su CPU refleja la animación a 20 FPS y no el reposo sin foco de la tanda anterior.

### Estabilidad por ciclo

| Ciclo | Inicio media / máx | Hardware media / máx | VueltaInicio media | TrasCambios media | Hardware SYS media / máx | Hardware EXT media / máx | WS Inicio / Hardware (media) | Hilos máx Hardware |
|---|---|---|---|---|---|---|---|---|
| 1 | 0,24 % / 1,95 % | 0,29 % / 2,73 % | 0,33 % | 0,18 % | 2,04 % / 4,9 % | 0,85 % / 1,56 % | 112,2 / 111,9 MB | 19 |
| 2 | 0,93 % / 2,34 % | 0,19 % / 2,34 % | 1,07 % | 1,05 % | 2,22 % / 7,0 % | 0,84 % / 1,17 % | 115,9 / 114,4 MB | 19 |
| 3 | 0,93 % / 2,34 % | 0,22 % / 2,34 % | 1,02 % | 0,72 % | 2,37 % / 10,8 % | 0,84 % / 1,17 % | 116,1 / 114,3 MB | 19 |
| 4 | 1,03 % / 2,34 % | 0,22 % / 1,56 % | 0,99 % | 1,15 % | 1,78 % / 10,9 % | 0,82 % / 1,17 % | 116,2 / 114,3 MB | 19 |
| 5 | 0,92 % / 2,34 % | 0,19 % / 1,17 % | 1,10 % | 0,98 % | 1,70 % / 9,7 % | 0,85 % / 1,17 % | 115,8 / 114,4 MB | 19 |
| 6 | 1,01 % / 2,34 % | 0,22 % / 2,34 % | 0,89 % | 1,17 % | 1,91 % / 4,3 % | 0,82 % / 1,56 % | 116,0 / 114,1 MB | 19 |
| 7 | 1,07 % / 2,73 % | 0,23 % / 2,73 % | 1,11 % | 1,05 % | 1,68 % / 3,4 % | 0,88 % / 4,69 % | 116,2 / 114,5 MB | 19 |
| 8 | 1,01 % / 2,73 % | 0,20 % / 1,56 % | 1,20 % | 1,06 % | 2,33 % / 6,1 % | 0,84 % / 1,56 % | 116,2 / 114,6 MB | 19 |
| 9 | 0,99 % / 2,73 % | 0,21 % / 2,34 % | 1,00 % | 0,99 % | 2,27 % / 6,8 % | 0,93 % / 5,86 % | 116,3 / 114,3 MB | 19 |
| 10 | 1,03 % / 2,73 % | 0,23 % / 2,34 % | 0,92 % | 1,04 % | 1,50 % / 3,8 % | 0,82 % / 1,17 % | 116,3 / 114,3 MB | 19 |

Mediana entre ciclos: Inicio 1,00 % de media (rango 0,24–1,07 %); Hardware 0,22 % (0,19–0,29 %); VueltaInicio 1,01 % (0,33–1,20 %); TrasCambios 1,05 % (0,18–1,17 %). WS media mediana: 116,1 MB en Inicio, 114,3 MB en Hardware, 115,5 MB en VueltaInicio y 115,8 MB en TrasCambios. El ciclo 1 tuvo la ventana sin foco efectivo en la animación (Inicio 0,24 %, VueltaInicio 0,33 %, TrasCambios 0,18 %) y su Hardware fue el más alto (0,29 %) por el arranque inicial; el resto de ciclos es estable.

No hubo ningún proceso `powershell`, `pwsh`, `WMIC` ni `WmiPrvSE` nuevo durante las diez fases de Hardware. En la tanda limpia completa solo se detectó un `conhost` ajeno (`conhost:22760`) durante la fase Inicio del ciclo 7; no pertenece a PULZEH y en esa fase PULZEH no lanzó ninguna utilidad. Los picos de SYS en Hardware (máximo 10,9 % en el ciclo 4) coincidieron con CPU de PULZEH de 0 % en el mismo instante y se documentan como actividad del entorno.

### Estado de energía registrado

El script detectó batería (`GetSystemPowerStatus`) y registró energía en las 1 674 muestras de los diez ciclos. La batería pasó de 44 % a 41 % durante la tanda, siempre en estado «Descargando», sin conexión a red eléctrica:

| Fase | 44 % | 43 % | 42 % | 41 % |
|---|---|---|---|---|
| Inicio | 22 | 147 | 164 | 83 |
| Hardware | 0 | 253 | 252 | 125 |
| VueltaInicio | 0 | 111 | 112 | 56 |
| TrasCambios | 0 | 140 | 140 | 69 |

En un equipo de escritorio sin batería estos datos no se consultarían ni registrarían, conforme a `CallNtPowerInformation(SystemBatteryState)` y a la detección del script.

## Comparación con 1.0.0

| Escenario / métrica | 1.0.0 (base) | 2.0.0 ampliado (10 ciclos) | Diferencia |
|---|---|---|---|
| Ejecutable | 6 711 296 bytes (6,71 MB) | 5 192 192 bytes (5,19 MB) | −1 519 104 bytes (−22,6 %) |
| Hardware · PULZEH CPU media | 0,15 % | 0,22 % | +0,07 pp |
| Hardware · PULZEH CPU máx | 2,34 % | 2,73 % | +0,39 pp |
| Hardware · SYS CPU media / máx | 4,1 % / 27,5 % | 2,0 % / 10,9 % | −51,2 % / −60,4 % |
| Hardware · EXT CPU media / máx | 2,30 % / **42,19 %** | 0,85 % / 5,86 % | −63,0 % / **−86,1 %** |
| Hardware · procesos externos nuevos | 5 `powershell.exe` + 5 `conhost.exe` en 60 s | 0 en 10 ciclos (≈180 s) | −100 % atribuible a PULZEH |
| Hardware · RAM residente media / máx | 133,0 MB / 133,6 MB | 114,1 MB / 114,7 MB | −14,2 % / −14,1 % |
| Hardware · RAM privada media | 106,3 MB | 100,0 MB | −5,9 % |
| Hardware · hilos máx / handles máx | 18 / 432 | 19 / 420 | +1 hilo / −12 handles |
| Inicio · PULZEH CPU media / máx | 0,21 % / 2,73 % | 0,92 % / 2,73 % | no comparable (animación enfocada) |
| Inicio · SYS CPU media | 3,3 % | 2,7 % | −18,2 % |
| Inicio · RAM residente media | 134,4 MB | 115,7 MB | −13,9 % |
| Inicio · RAM privada media | 110,4 MB | 102,6 MB | −7,1 % |
| Inicio · hilos máx / handles máx | 20 / 417 | 18 / 417 | −2 / 0 |
| VueltaInicio · PULZEH CPU media / máx | 0,98 % / 1,95 % | 0,97 % / 3,91 % | −0,01 pp / +1,96 pp |
| VueltaInicio · SYS CPU media | 3,3 % | 2,6 % | −21,2 % |
| VueltaInicio · RAM residente media | 134,8 MB | 115,5 MB | −14,3 % |
| VueltaInicio · RAM privada media | 112,8 MB | 105,6 MB | −6,4 % |
| TrasCambios · PULZEH CPU media / máx | 1,01 % / 1,95 % | 0,94 % / 3,52 % | −0,07 pp / +1,57 pp |
| TrasCambios · SYS CPU media | 3,3 % | 2,6 % | −21,2 % |
| TrasCambios · RAM residente media | 135,2 MB | 115,9 MB | −14,3 % |
| TrasCambios · RAM privada media | 113,6 MB | 107,0 MB | −5,8 % |

`pp` = puntos porcentuales de la CPU total del equipo. Las cifras de 2.0.0 son medias de los diez ciclos; las de la base provienen de la medición única de referencia con el mismo script (20 s en Inicio y 60 s en Hardware).

### Referencia de la fase 15 (mismo 2.0.0 sin alcance ampliado)

La tanda final previa al alcance ampliado, sobre el ejecutable de 4 987 392 bytes y 1 670 muestras, dio: Hardware PULZEH 0,20 % (SYS 2,2 % / máx 14,4 %; EXT 0,84 % / máx 2,34 %), RAM residente 111,7 MB (máx 112,5 MB), privada 99,9 MB, 19 hilos y 418 handles; Inicio 0,23 % / máx 3,12 % (sin foco), VueltaInicio 1,02 %, TrasCambios 1,03 %, WS 114,7 MB y 115,6 MB. Frente a esa referencia, el ejecutable ampliado añade unos 2,4 MB de RAM residente y 2 handles en Hardware, atribuibles a los nuevos módulos y cachés en memoria (historial de acciones, tarjetas de batería/seguridad y estado de inicio), y mantiene la CPU de Hardware en el mismo rango (0,22 % frente a 0,20 %) y la de la animación enfocada en 0,97 % / 0,94 % en VueltaInicio/TrasCambios.

## Interpretación

- **El pico de Hardware desaparece:** la CPU externa (PowerShell/WMI) pasa de un máximo de 42,19 % en 1.0.0 a 5,86 % en la tanda ampliada (máximo en el ciclo 9, con PULZEH al 0 % en ese instante), y el resto es el propio PowerShell del script de medición, no un proceso hijo de PULZEH. Durante las diez fases de Hardware no se lanzó ningún `powershell.exe`, `pwsh.exe`, `WMIC` ni `conhost.exe` nuevo. En 60 s de Hardware la base lanzaba 5 `powershell.exe` y 5 `conhost.exe`.
- **Menos CPU del sistema:** con el pico eliminado, SYS CPU en Hardware baja de 4,1 % de media (máx 27,5 %) a 2,0 % (máx 10,9 %). El pico de 10,9 % del ciclo 4 coincide con actividad ajena a PULZEH: la CPU de PULZEH en ese ciclo no superó 1,56 % en Hardware.
- **CPU propia en reposo:** Hardware se mantiene en 0,22 % de media (0,19–0,29 % por ciclo), alrededor de 3,5 % de un núcleo lógico, ~0,07 pp por encima de 1.0.0 y ~0,02 pp por encima de la referencia de la fase 15, dentro del ruido de resolución de `GetProcessTimes` a 250 ms.
- **Animación enfocada:** VueltaInicio queda en 0,97 % de media y TrasCambios en 0,94 %, en línea con 1.0.0 (0,98 % y 1,01 %) y con la fase 15 (1,02 % y 1,03 %). Los picos propios suben a 3,91 % y 3,52 % por muestras individuales puntuales. En la fase Inicio de esta tanda la ventana permaneció enfocada en nueve de los diez ciclos y la animación de 20 FPS explica el ~1 % de media (el ciclo 1, sin foco efectivo, dio 0,24 %); la animación se sigue pausando con «Reducir movimiento», modo ahorro, perfil Ahorro de batería, ventana minimizada o sin foco, o herramienta abierta.
- **Memoria:** la memoria residente baja entre un 13,9 % y un 14,3 % frente a 1.0.0 (≈ 19 MB menos) y la privada entre un 5,8 % y un 7,1 %. Los handles máximos bajan en Hardware (432 → 420) y los hilos suben uno (18 → 19) por la cola de trabajos y los canales de monitorización; aun así el consumo de CPU y memoria se mantiene por debajo de la base.
- **Procesos externos:** en la tanda limpia solo apareció un `conhost` ajeno durante la fase Inicio del ciclo 7; no hubo ningún proceso auxiliar nuevo en Hardware. La cifra de EXT CPU de la fase Inicio (0,95 % de media) corresponde al propio script de medición, que es PowerShell.
- **Límites de la muestra:** las cifras de RAM y handles son máximos de proceso y las de CPU son porcentajes de la capacidad total; no se comparan segundos absolutos entre fases con duraciones distintas.

## Otros cambios de consumo verificados

- **Inventario de hardware:** se consulta una sola vez al entrar en Hardware, fuera del hilo gráfico, con APIs nativas; no quedan procesos `powershell.exe` ni `conhost.exe` asociados a PULZEH.
- **Animación:** la portada de Inicio solicita repintado cada 50 ms (20 FPS) solo mientras está enfocada, visible, sin movimiento reducido, sin modo ahorro ni perfil Ahorro de batería. Al cambiar de vista se detiene.
- **Perfiles:** solo cambian el intervalo de muestreo (1 s o 3 s) y la pausa de la animación de PULZEH; no lanzan procesos ni tocan servicios, energía o red.
- **GPU:** el hilo de PDH se pausa cuando la ventana está minimizada o la vista no muestra el motor gráfico (Procesos, Almacenamiento, Herramientas o Preferencias) y descarta el intervalo acumulado al reanudar.
- **Tabla de procesos:** solo se refresca en las vistas que la necesitan y se libera al salir, devolviendo handles y memoria. El detalle ampliado (firma, hilos, handles, memoria y CPU) se consulta solo al abrir la ficha y se cachea por PID e instante.
- **Historiales:** colas `VecDeque` de 60 elementos como máximo, sin `Vec::remove(0)`; la serie de batería se limita a 240 cambios en portátiles.
- **Batería y seguridad:** la batería se consulta como máximo cada 5 s y solo en portátiles; el diagnóstico de seguridad y los adaptadores detallados se ejecutan solo al pulsarlos, en la cola de trabajos.
- **Historial de acciones:** se escribe en `%LOCALAPPDATA%\Pulzeh-historial.tsv` solo cuando se completa una acción registrada (no en cada muestra); la prueba de velocidad y los duplicados solo corren bajo acción explícita.
- **Búsquedas y limpieza:** límites de 100 000 entradas/15 s para archivos grandes, 120 000/8 000/256 MiB/15 s para duplicados, 50 000/8 s para temporales, 256 entradas de inicio y 48 niveles de pila (64 en duplicados).
- **Preferencias:** modo ahorro con intervalo de 3 s; cinco valores persistidos (incluido el perfil).

## Limitaciones de la medición

- El equipo es un portátil con batería; el estado de carga cambió durante la sesión (44 % → 41 %) y se documenta tal cual. La energía no se registra en equipos de escritorio.
- SYS CPU y EXT CPU incluyen la actividad del propio script de medición y de Windows; PULZEH CPU es la cifra comparable entre versiones.
- En esta tanda la ventana estuvo enfocada durante la fase Inicio en nueve ciclos, por lo que la CPU de Inicio refleja la animación a 20 FPS y no es directamente comparable con la fase Inicio sin foco de la base o de la referencia de la fase 15. Hardware, VueltaInicio y TrasCambios sí son comparables.
- Las mediciones se hicieron en una sola máquina; no constituyen una garantía para otros procesadores, tamaños de pantalla o cargas de trabajo.
- El ejecutable de 1.0.0 se midió con la misma resolución de pantalla y las mismas métricas, pero en un momento distinto y con un único ciclo de referencia; la comparación de CPU externa se centra en el pico reproducible de PowerShell/WMI y en los procesos nuevos, no en variaciones de fondo.
