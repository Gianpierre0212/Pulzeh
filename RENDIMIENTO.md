# Rendimiento y mediciones — PULZEH 2.0.0

Todas las cifras de este documento son mediciones reales tomadas en la misma máquina de desarrollo con el ejecutable release. No hay valores estimados ni simulados. Las cifras de la versión 2.0.0 corresponden a diez ciclos completos ejecutados sobre `target/release/PULZEH.exe` (4 987 392 bytes, compilado con `--locked` y `version = "2.0.0"`).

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
| 2.0.0 | 4 987 392 | 4,99 MB | −1 723 904 bytes (−25,7 %) |

## Resultados de la versión 2.0.0 (10 ciclos, 2026-12-23)

### Comparativa por fase

| Fase (n) | PULZEH CPU media / p95 / máx | SYS CPU media / máx | EXT CPU media / máx | RAM residente media / máx | RAM privada media | Hilos máx | Handles máx |
|---|---|---|---|---|---|---|---|
| Inicio (413) | 0,23 % / 1,17 % / 3,12 % | 2,4 % / 20,7 % | 1,01 % / 4,69 % | 111,9 / 113,8 MB | 102,6 MB | 18 | 417 |
| Hardware (628) | 0,20 % / 1,17 % / 3,12 % | 2,2 % / 14,4 % | 0,84 % / 2,34 % | 111,7 / 112,5 MB | 99,9 MB | 19 | 418 |
| VueltaInicio (280) | 1,02 % / 2,34 % / 3,52 % | 2,7 % / 11,7 % | 0,92 % / 2,73 % | 114,7 / 115,8 MB | 105,9 MB | 19 | 417 |
| TrasCambios (349) | 1,03 % / 2,34 % / 3,52 % | 3,0 % / 26,7 % | 0,88 % / 2,34 % | 115,6 / 116,1 MB | 107,5 MB | 16 | 411 |

La media por fase de las CPU se calcula sobre todas las muestras de los diez ciclos; la RAM, los hilos y los handles son los máximos observados. `VueltaInicio` y `TrasCambios` son fases con la animación de Inicio enfocada, por eso su propia CPU es mayor que el reposo sin foco de la fase `Inicio`.

### Estabilidad por ciclo

| Ciclo | Inicio media / máx | Hardware media / máx | VueltaInicio media | TrasCambios media | Hardware SYS media / máx | Hardware EXT media / máx | WS Inicio / Hardware (media) | Hilos máx Hardware |
|---|---|---|---|---|---|---|---|---|
| 1 | 0,19 % / 1,56 % | 0,14 % / 1,17 % | 0,91 % | 0,99 % | 2,7 % / 7,4 % | 0,82 % / 1,95 % | 111,7 / 111,6 MB | 19 |
| 2 | 0,20 % / 1,56 % | 0,23 % / 2,34 % | 0,93 % | 1,03 % | 2,9 % / 9,4 % | 0,86 % / 1,56 % | 111,7 / 111,6 MB | 19 |
| 3 | 0,19 % / 2,73 % | 0,17 % / 1,56 % | 1,06 % | 1,01 % | 2,0 % / 6,7 % | 0,84 % / 1,56 % | 111,7 / 111,8 MB | 19 |
| 4 | 0,31 % / 2,34 % | 0,23 % / 1,95 % | 0,99 % | 1,01 % | 2,2 % / 4,5 % | 0,83 % / 1,17 % | 111,8 / 111,8 MB | 19 |
| 5 | 0,16 % / 0,78 % | 0,24 % / 3,12 % | 1,16 % | 1,11 % | 2,0 % / 7,5 % | 0,84 % / 1,95 % | 112,4 / 111,7 MB | 19 |
| 6 | 0,24 % / 2,34 % | 0,17 % / 1,56 % | 0,96 % | 1,08 % | 2,0 % / 8,0 % | 0,82 % / 1,56 % | 113,2 / 112,2 MB | 19 |
| 7 | 0,18 % / 1,95 % | 0,18 % / 1,95 % | 0,92 % | 1,07 % | 2,3 % / 8,1 % | 0,85 % / 1,95 % | 111,5 / 111,5 MB | 19 |
| 8 | 0,27 % / 2,73 % | 0,24 % / 1,95 % | 1,04 % | 1,05 % | 1,8 % / 7,6 % | 0,83 % / 1,17 % | 111,5 / 111,6 MB | 19 |
| 9 | 0,29 % / 2,34 % | 0,18 % / 1,56 % | 1,02 % | 0,97 % | 1,7 % / 4,3 % | 0,85 % / 2,34 % | 111,7 / 111,8 MB | 19 |
| 10 | 0,27 % / 3,12 % | 0,18 % / 1,95 % | 1,17 % | 0,97 % | 2,8 % / 14,4 % | 0,89 % / 1,95 % | 111,4 / 111,5 MB | 19 |

Mediana entre ciclos: Inicio 0,22 % de media (rango 0,16–0,31 %); Hardware 0,18 % (0,14–0,24 %); VueltaInicio 1,00 % (0,91–1,17 %); TrasCambios 1,02 % (0,97–1,11 %). WS media mediana: 111,7 MB en Inicio, 111,7 MB en Hardware, 114,7 MB en VueltaInicio y 115,6 MB en TrasCambios. No hubo ningún proceso `powershell`, `pwsh`, `WMIC` ni `WmiPrvSE` nuevo durante las diez fases de Hardware. En el ciclo 6, fase Inicio, el script detectó un `conhost` ajeno al proceso PULZEH y un pico de SYS de 20,7 % que no coincidió con actividad de PULZEH (EXT máximo 4,30 % y PULZEH máximo 2,34 %); se documenta como actividad del entorno.

### Estado de energía registrado

El script detectó batería (`GetSystemPowerStatus`) y registró energía en las 1 670 muestras de los diez ciclos. La batería pasó de 74 % a 72 % durante la tanda, siempre en estado «Descargando», sin conexión a red eléctrica:

| Fase | 74 % | 73 % | 72 % |
|---|---|---|---|
| Inicio | 125 | 165 | 123 |
| Hardware | 188 | 252 | 188 |
| VueltaInicio | 84 | 112 | 84 |
| TrasCambios | 70 | 152 | 127 |

En un equipo de escritorio sin batería estos datos no se consultarían ni registrarían, conforme a `CallNtPowerInformation(SystemBatteryState)` y a la detección del script.

## Comparación con 1.0.0

| Escenario / métrica | 1.0.0 (base) | 2.0.0 (10 ciclos) | Diferencia |
|---|---|---|---|
| Ejecutable | 6 711 296 bytes (6,71 MB) | 4 987 392 bytes (4,99 MB) | −1 723 904 bytes (−25,7 %) |
| Hardware · PULZEH CPU media | 0,15 % | 0,20 % | +0,05 pp |
| Hardware · PULZEH CPU máx | 2,34 % | 3,12 % | +0,78 pp |
| Hardware · SYS CPU media / máx | 4,1 % / 27,5 % | 2,2 % / 14,4 % | −46,3 % / −47,6 % |
| Hardware · EXT CPU media / máx | 2,30 % / **42,19 %** | 0,84 % / 2,34 % | −63,5 % / **−94,5 %** |
| Hardware · procesos externos nuevos | 5 `powershell.exe` + 5 `conhost.exe` en 60 s | 0 en 10 ciclos (≈180 s) | −100 % atribuible a PULZEH |
| Hardware · RAM residente media / máx | 133,0 MB / 133,6 MB | 111,7 MB / 112,5 MB | −16,0 % / −15,8 % |
| Hardware · RAM privada media | 106,3 MB | 99,9 MB | −6,0 % |
| Hardware · hilos máx / handles máx | 18 / 432 | 19 / 418 | +1 hilo / −14 handles |
| Inicio · PULZEH CPU media / máx | 0,21 % / 2,73 % | 0,23 % / 3,12 % | +0,02 pp / +0,39 pp |
| Inicio · SYS CPU media | 3,3 % | 2,4 % | −27,3 % |
| Inicio · RAM residente media | 134,4 MB | 111,9 MB | −16,7 % |
| Inicio · RAM privada media | 110,4 MB | 102,6 MB | −7,1 % |
| Inicio · hilos máx / handles máx | 20 / 417 | 18 / 417 | −2 / 0 |
| VueltaInicio · PULZEH CPU media / máx | 0,98 % / 1,95 % | 1,02 % / 3,52 % | +0,04 pp / +1,57 pp |
| VueltaInicio · SYS CPU media | 3,3 % | 2,7 % | −18,2 % |
| VueltaInicio · RAM residente media | 134,8 MB | 114,7 MB | −14,9 % |
| VueltaInicio · RAM privada media | 112,8 MB | 105,9 MB | −6,1 % |
| TrasCambios · PULZEH CPU media / máx | 1,01 % / 1,95 % | 1,03 % / 3,52 % | +0,02 pp / +1,57 pp |
| TrasCambios · SYS CPU media | 3,3 % | 3,0 % | −9,1 % |
| TrasCambios · RAM residente media | 135,2 MB | 115,6 MB | −14,5 % |
| TrasCambios · RAM privada media | 113,6 MB | 107,5 MB | −5,4 % |

`pp` = puntos porcentuales de la CPU total del equipo. Las cifras de 2.0.0 son medias de los diez ciclos; las de la base provienen de la medición única de referencia con el mismo script (20 s en Inicio y 60 s en Hardware).

## Interpretación

- **El pico de Hardware desaparece:** la CPU externa (PowerShell/WMI) pasa de un máximo de 42,19 % en 1.0.0 a 2,34 % en 2.0.0, y ese 2,34 % restante es el propio PowerShell del script de medición, no un proceso hijo de PULZEH. Durante las diez fases de Hardware no se lanzó ningún `powershell.exe`, `pwsh.exe`, `WMIC` ni `conhost.exe` nuevo. En 60 s de Hardware la base lanzaba 5 `powershell.exe` y 5 `conhost.exe`.
- **Menos CPU del sistema:** con el pico eliminado, SYS CPU en Hardware baja de 4,1 % de media (máx 27,5 %) a 2,2 % (máx 14,4 %). El pico de 14,4 % del ciclo 10 coincide con actividad ajena a PULZEH: la CPU de PULZEH en ese ciclo no superó 1,95 % en Hardware.
- **CPU propia en reposo:** las diferencias de media (0,02–0,05 pp) están dentro del ruido de resolución de `GetProcessTimes` a 250 ms; el consumo de PULZEH sigue alrededor de 0,2 % de la capacidad total (≈ 3 % de un núcleo lógico) en las fases sin animación.
- **Animación enfocada:** una primera tanda con la animación a 30 FPS midió 1,8 % de media en VueltaInicio; se redujo a 20 FPS y la tanda final queda en 1,02 % en VueltaInicio y 1,03 % en TrasCambios, prácticamente igual que 1.0.0 (0,98 % y 1,01 %) y con los picos un poco más altos (3,52 % frente a 1,95 %) por la resolución de las muestras individuales. La prueba directa de sensibilidad con ventana enfocada (8 s) dio 1,39 % a 33 ms, 0,86 % a 50 ms, 0,61 % a 66 ms y 0,38 % a 100 ms; se fijó 50 ms por equilibrio entre fluidez y consumo.
- **Memoria:** la memoria residente baja entre un 14,5 % y un 16,7 % en todas las fases (≈ 19–23 MB menos) y la privada entre un 5,4 % y un 7,1 %. Los handles máximos bajan en Hardware (432 → 418) y los hilos suben uno en Hardware (18 → 19) por la cola de trabajos y los canales de monitorización; aun así el consumo de CPU y memoria baja.
- **Procesos externos:** en la tanda final solo apareció un `conhost` ajeno durante la fase Inicio del ciclo 6; no hubo ningún proceso auxiliar nuevo en Hardware. La cifra de EXT CPU de la fase Inicio (1,01 % de media) corresponde al propio script de medición, que es PowerShell.
- **Límites de la muestra:** las cifras de RAM y handles son máximos de proceso y las de CPU son porcentajes de la capacidad total; no se comparan segundos absolutos entre fases con duraciones distintas.

## Otros cambios de consumo verificados

- **Inventario de hardware:** se consulta una sola vez al entrar en Hardware, fuera del hilo gráfico, con APIs nativas; no quedan procesos `powershell.exe` ni `conhost.exe` asociados a PULZEH.
- **Animación:** la portada de Inicio solicita repintado cada 50 ms (20 FPS) solo mientras está enfocada, visible, sin movimiento reducido ni modo ahorro. Al cambiar de vista se detiene.
- **GPU:** el hilo de PDH se pausa cuando la ventana está minimizada o la vista no muestra el motor gráfico (Procesos, Almacenamiento, Herramientas o Preferencias) y descarta el intervalo acumulado al reanudar.
- **Tabla de procesos:** solo se refresca en las vistas que la necesitan y se libera al salir, devolviendo handles y memoria.
- **Historiales:** colas `VecDeque` de 60 elementos como máximo, sin `Vec::remove(0)`.
- **Búsquedas y limpieza:** límites de 100 000 entradas/15 s para archivos grandes, 50 000/8 s para temporales, 256 entradas de inicio y 48 niveles de pila.
- **Preferencias:** modo ahorro con intervalo de 3 s; la batería se consulta como máximo cada 5 s y solo en portátiles.

## Limitaciones de la medición

- El equipo es un portátil con batería; el estado de carga cambió durante la sesión y se documenta tal cual. La energía no se registra en equipos de escritorio.
- SYS CPU y EXT CPU incluyen la actividad del propio script de medición y de Windows; PULZEH CPU es la cifra comparable entre versiones.
- Las mediciones se hicieron en una sola máquina; no constituyen una garantía para otros procesadores, tamaños de pantalla o cargas de trabajo.
- El ejecutable de 1.0.0 se midió con la misma resolución de pantalla y las mismas métricas, pero en un momento distinto y con un único ciclo de referencia; la comparación de CPU externa se centra en el pico reproducible de PowerShell/WMI y en los procesos nuevos, no en variaciones de fondo.
