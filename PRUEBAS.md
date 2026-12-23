# Pruebas y verificación — PULZEH 2.0.0

Fecha de la verificación final: 23 de diciembre de 2026. Entorno: Windows 11 Pro (compilación 26300), AMD Ryzen 7 170 (8 núcleos / 16 lógicos), AMD Radeon(TM) Graphics, 16 GB de RAM, pantalla 1920×1080 al 125 %, equipo portátil con batería.

## Cadena de calidad

| Comprobación | Resultado |
|---|---|
| `cargo fmt --check` | Superado |
| `cargo check --locked` | Superado |
| `cargo clippy --locked --all-targets -- -D warnings` | Superado sin avisos |
| `cargo test --locked` | 33 superadas, 1 ignorada, 0 fallidas |
| `cargo audit` | 0 vulnerabilidades; 10 avisos de mantenimiento/yanked documentados en [SEGURIDAD.md](SEGURIDAD.md) |
| `cargo build --release --locked` | Superado; `target/release/PULZEH.exe` de 4 987 392 bytes |

## Pruebas automáticas

La suite se ejecuta con `cargo test --locked`. Todas las pruebas son unitarias y deterministas; las que tocan disco usan archivos temporales propios y los eliminan al terminar.

| Módulo | Prueba | Qué verifica |
|---|---|---|
| `interfaz::componentes` | `respeta_el_umbral_del_usuario` | Estados Normal/Atención/Alto según el umbral configurado. |
| `interfaz::estilos` | `contraste_del_texto_en_ambos_temas` | Contraste WCAG AA ≥ 4,5:1 de texto y acentos sobre los fondos en tema claro y oscuro. |
| `interfaz::panel_principal` | `formatea_unidades_decimales_de_red_y_almacenamiento` | Formato decimal de bytes, tasas de red y bits por segundo, incluido «No disponible». |
| `interfaz::panel_principal::inicio` | `consultas_rapidas_dirigen_a_su_herramienta` | Las consultas rápidas abren la herramienta correcta. |
| ídem | `correlacion_requiere_muestras_y_variacion` | No se calcula correlación con menos de seis muestras o sin variación. |
| ídem | `evidencia_incluye_procesos_reales_y_correlacion` | La evidencia refleja procesos, picos, medias y correlación de la muestra. |
| ídem | `sin_procesos_lo_indica_honestamente` | Sin muestra de procesos se informa en vez de inventar datos. |
| `modelos` | `alertas_independientes_y_estables` | Alertas separadas de CPU y RAM con confirmación por lecturas consecutivas. |
| ídem | `cambiar_limite_reinicia_confirmacion` | Cambiar el umbral reinicia la confirmación pendiente. |
| ídem | `estabiliza_altas_bajas_y_pid_reutilizado` | El orden estable conserva filas y distingue procesos con PID reutilizado. |
| `sistema::energia` | `capacidad_relativa_se_descarta` | Se descartan capacidades relativas inválidas. |
| ídem | `coherencia_portatil_y_bateria` | Coherencia entre estado de alimentación y batería. |
| ídem | `detalle_incluye_diseno_y_ciclos_si_existen` | El detalle muestra diseño y ciclos solo cuando existen. |
| ídem | `duracion_legible` | Formato legible de tiempo restante. |
| `sistema::hardware` | `adaptadores_del_registro_tienen_nombre` | Los adaptadores gráficos tienen nombre aunque falte un campo. |
| ídem | `disco_fisico_sin_modelo_tiene_nombre_alternativo` | Un disco sin modelo recibe un nombre alternativo legible. |
| ídem | `nombres_de_interfaz_conocidos` | Traducción de tipos de interfaz de disco (NVMe, SATA, etc.). |
| `sistema::inicio` | `lectura_no_falla_y_es_acotada` | La lectura de aplicaciones de inicio no falla y respeta el máximo de 256 entradas. |
| `sistema::mantenimiento` | `categorias_respetan_su_directorio` | Cada extensión solo se admite en su origen. |
| ídem | `elimina_solo_el_archivo_de_prueba_que_no_cambio` | Solo se elimina el archivo propio que conserva tamaño, fechas y ruta. |
| ídem | `impulso_solo_sobre_auxiliar_propio` | El impulso de RAM actúa sobre un proceso auxiliar de prueba propio. |
| ídem | `rechaza_el_propio_proceso` | Se rechaza el proceso de PULZEH y PIDs del sistema. |
| ídem | `auxiliar_ram` (ignorada) | Proceso auxiliar que asigna 32 MB y espera 5 s; se ejecuta desde `impulso_solo_sobre_auxiliar_propio` con `--ignored`. |
| `sistema::memoria` | `calcula_la_mitad_de_la_memoria` | Porcentaje de memoria correcto. |
| ídem | `devuelve_cero_si_no_hay_memoria_total` | Evita división por cero. |
| `sistema::procesos` | `pid_del_sistema_no_se_consulta` | No se abre la ruta de PIDs reservados. |
| ídem | `ruta_del_propio_proceso_es_absoluta` | La ruta del proceso propio es absoluta y corresponde al ejecutable de prueba. |
| `sistema::red` | `calcula_velocidades_por_intervalo` | Cálculo de descarga/subida por intervalo. |
| ídem | `ignora_intervalos_nulos_o_interfaces_nuevas` | No produce picos falsos con intervalos nulos o interfaces nuevas. |
| `sistema::rendimiento` | `no_activa_eficiencia_si_cambio_el_instante_de_inicio` | EcoQoS rechaza un PID reutilizado. |
| ídem | `no_ajusta_el_propio_proceso_ni_pids_del_sistema` | Prioridad/EcoQoS rechazan PULZEH y PIDs del sistema. |
| `sistema::trabajos` | `ejecuta_y_devuelve_el_resultado` | La cola ejecuta un trabajo y devuelve su resultado. |
| ídem | `reparte_varios_trabajos` | Varios trabajos concurrentes se completan sin perder resultados. |
| `sistema::utilidades` | `limita_y_ordena` | Archivos grandes: tope de 100, orden, cancelación y clasificación por tipo. |

Resultado esperado y comprobado: **33 superadas, 1 ignorada (`auxiliar_ram`), 0 fallidas**. La línea adicional `1 passed; 33 filtered out` que aparece al ejecutar `cargo test` corresponde al subproceso de `auxiliar_ram` que lanza `impulso_solo_sobre_auxiliar_propio` para probar el impulso de RAM.

## Pruebas funcionales realizadas

- **Hardware nativo:** en esta máquina los discos físicos exponen interfaz, tipo, temperatura real (40–41 °C) y salud cuando el firmware la ofrece; los gráficos se leen del registro sin lanzar procesos auxiliares. CPU/GPU aparecen como «No disponible» en sensores porque ACPI no publica zonas térmicas.
- **Batería:** lectura nativa contrastada con el estado de Windows: diseño 63 041 mWh, máximo actual 58 247 mWh, restante 54 471 mWh, 73 ciclos y salud estimada coherente con la capacidad. La interfaz muestra «sin batería» en equipos de escritorio.
- **Limpieza:** la prueba automática crea un archivo temporal, comprueba que un archivo modificado no se borra y que el archivo propio sin cambios sí se elimina; las categorías rechazan rutas y extensiones ajenas.
- **Procesos:** se verificó el rechazo de autoajuste y de PIDs del sistema; el impulso de RAM se probó con un proceso auxiliar propio. No se modificaron procesos ajenos durante las pruebas.
- **Almacenamiento:** la prueba automática crea 106 archivos temporales propios y confirma el límite de 100 resultados, el orden descendente, la cancelación y la clasificación por tipo.
- **Aplicaciones de inicio:** la lectura real terminó sin error y respetó el límite de 256 entradas; no se modificó ninguna entrada.
- **Diálogos y herramientas:** las consultas rápidas dirigen a la herramienta prevista y el asistente muestra evidencia honesta con y sin procesos.
- **Atajos y navegación:** las capturas y el script de medición confirman los atajos `Alt+1`, `Alt+3`, `Alt+4` y `Alt+7`; `Alt+2`, `Alt+5` y `Alt+6` comparten la misma tabla de correspondencia. El clic en la barra de título no cambia de vista (necesario para activar la ventana antes de medir). La desactivación de atajos con un modal abierto y la activación con `Enter`/`Espacio` se revisaron en el código; las pruebas de interfaz cubren las consultas rápidas y los estados. No se modificaron procesos ajenos, servicios, planes de energía ni archivos personales durante la verificación final.

## Pruebas visuales

Se generaron capturas reales con `PrintWindow` desde el ejecutable release, usando un directorio `%LOCALAPPDATA%` temporal aislado para cada tema (sin tocar las preferencias del usuario). Archivos en `docs/capturas/`. Los tamaños de la tabla son el área de cliente lógica solicitada a la ventana; a escala 125 % las imágenes PNG resultantes miden 1593×997 (1260×760 lógicos), 1298×822 (1024×620 lógicos) y 1718×1047 (1360×800 lógicos).

| Captura | Cliente lógico | Imagen PNG | Tema | Vista |
|---|---|---|---|---|
| `inicio-claro-1260x760.png` | 1260×760 | 1593×997 | Claro | Inicio |
| `hardware-oscuro-1260x760.png` | 1260×760 | 1593×997 | Oscuro | Hardware |
| `inicio-oscuro-compacto-1024x620.png` | 1024×620 | 1298×822 | Oscuro | Inicio en modo compacto |
| `procesos-claro-1360x800.png` | 1360×800 | 1718×1047 | Claro | Procesos |
| `preferencias-oscuro-1260x760.png` | 1260×760 | 1593×997 | Oscuro | Preferencias |

Comprobaciones visuales: la barra lateral conserva los siete accesos y el pie de versión; en 1024×620 se activa el modo compacto (sin logotipo grande ni etiquetas de grupo) sin solapamientos; las tarjetas y textos mantienen contraste en ambos temas; los estados vacíos y los diálogos se dibujan sobre el fondo correcto. La primera pasada de capturas se hizo con tamaños físicos en lugar de lógicos y detectó que la ventana quedaba por debajo del mínimo soportado; se corrigió el script para respetar la escala de 125 % y se repitieron todas las capturas.

## Pruebas de rendimiento

Se ejecutaron 10 ciclos completos con `medir.ps1` sobre `target/release/PULZEH.exe` (12 s en Inicio, 18 s en Hardware, vuelta a Inicio y cinco cambios de vista con `Alt+3`/`Alt+1`). Cada ciclo registra CPU de PULZEH, CPU del sistema, CPU de PowerShell/WMI, memoria residente y privada, hilos, handles, procesos auxiliares nuevos y, por ser portátil, estado de energía. La tanda final produjo 1 670 muestras (413 en Inicio, 628 en Hardware, 280 en VueltaInicio y 349 en TrasCambios); los resultados comparativos están en [RENDIMIENTO.md](RENDIMIENTO.md).

Resumen de la medición final: PULZEH CPU media de 0,20 % en Hardware (frente a 0,15 % de 1.0.0), CPU externa máxima de 2,34 % (frente a 42,19 % de la base), sin procesos `powershell`, `pwsh`, `WMIC` ni `conhost` nuevos en las diez fases de Hardware, y RAM residente media de 111,7 MB (frente a 133,0 MB). En el ciclo 6 de Inicio apareció un `conhost` ajeno y un pico de SYS de 20,7 %, documentado como actividad del entorno. Una primera tanda con la animación a 30 FPS dio 1,8 % en VueltaInicio; tras ajustarla a 20 FPS se repitió la tanda completa y se obtuvieron 1,02 % en VueltaInicio y 1,03 % en TrasCambios.

Además se probó directamente la sensibilidad de la animación con la ventana enfocada durante 8 s: 1,39 % con repintado cada 33 ms (30 FPS), 0,86 % cada 50 ms (20 FPS), 0,61 % cada 66 ms (15 FPS) y 0,38 % cada 100 ms (10 FPS). Esa prueba usó una compilación temporal con el intervalo configurable; la versión final fija 50 ms.

## Reproducción

```powershell
cargo fmt --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo audit
cargo build --release --locked
```

Las mediciones se realizaron con el script temporal `medir.ps1` fuera del repositorio y los CSV por ciclo se conservaron en la carpeta temporal de trabajo. Las pruebas que requieren pantalla o ventana activa (atajos, capturas) se ejecutaron de forma interactiva en la sesión de escritorio.
