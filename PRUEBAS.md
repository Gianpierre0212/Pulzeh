> Histórico de versiones anteriores. Para 3.0.0 consulta el [informe vigente](docs/INFORME-3.md) y la [guía](README.md).

# Pruebas y verificación — PULZEH 2.0.0

## Verificación de 451abd4

Pasaron el formato, Clippy con advertencias de código como errores y 58 pruebas principales. La prueba auxiliar de RAM se excluye de la ejecución ordinaria porque su prueba principal la arranca como subproceso independiente. También pasó. Cargo avisó de que debía copiar archivos en la caché incremental en lugar de enlazarlos.

Se incluyeron casos sobre doble registro de una misma operación, cambios de contenido entre comparación y eliminación, conservación del original, exclusión de archivos de sesión del navegador, cambios de contador de red y cambio de pantalla mientras se elimina una copia. Los archivos eliminados en estas pruebas eran sintéticos.

## Recorrido reproducible en PowerShell

1. Compila con `cargo build --release --locked`.
2. Ejecuta `.\pruebas\medir.ps1`. Abre una instancia con LOCALAPPDATA aislado bajo target y espera unos cinco minutos. Deja el equipo encendido y evita tareas intensivas para una prueba en reposo.
3. Ejecuta `.\pruebas\resumir.ps1` para leer el último CSV. Descarta intentos con interrupciones o fases ausentes. La columna Sistema incluye todos los procesos. CPU representa a PULZEH.
4. Prueba también el ejecutable normal. Abre Optimizar, espera las cinco muestras y vuelve a medir. En Internet comprueba que sin EStats no se inventan velocidades. En Hardware vuelve varias veces y compara la CPU del proceso y del sistema.
5. Para probar cambios que afectan a Windows utiliza un entorno desechable con una copia de seguridad, archivos ficticios y procesos de prueba. Comprueba la recuperación de las entradas de inicio y la cancelación antes de aprobar una publicación.

No se ejecutó una limpieza de datos personales ni se modificaron los programas de inicio del usuario. Siguen pendientes pruebas con dispositivos adicionales, escalas de pantalla y red externa. Consulta RENDIMIENTO.md para identificar el binario medido.

## Referencia histórica anterior a esta revisión

Fecha de la verificación final: 23 de diciembre de 2026. Entorno: Windows 11 Pro (compilación 26300), AMD Ryzen 7 170 (8 núcleos / 16 lógicos), AMD Radeon(TM) Graphics, 16 GB de RAM, pantalla 1920×1080 al 125 %, equipo portátil con batería.

## Cadena de calidad

| Comprobación | Resultado |
|---|---|
| `cargo fmt --check` | Superado |
| `cargo check --locked` | Superado |
| `cargo clippy --locked --all-targets -- -D warnings` | Superado sin avisos |
| `cargo test --locked` | 51 superadas, 1 ignorada, 0 fallidas |
| `cargo audit` | 0 vulnerabilidades; 10 avisos de mantenimiento/yanked documentados en [SEGURIDAD.md](SEGURIDAD.md) |
| `cargo build --release --locked` | Superado; `target/release/PULZEH.exe` de 5 192 192 bytes |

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
| `sistema::duplicados` | `detecta_identicos_y_separa_distintos` | Archivos temporales propios: agrupa idénticos por contenido exacto y separa los distintos. |
| ídem | `mismo_tamano_y_prefijo_distinto_no_son_duplicados` | Archivos del mismo tamaño que solo comparten prefijo no se consideran duplicados. |
| ídem | `los_enlaces_duros_no_son_duplicados` | Los enlaces duros al mismo archivo físico se contabilizan aparte y no como duplicados. |
| ídem | `cancelacion_y_raiz_inexistente` | La cancelación y una raíz inexistente terminan sin fallar ni inventar resultados. |
| `sistema::historial` | `csv_y_json_escapan_caracteres` | Exportación CSV/JSON con escapado correcto de comillas, comas y saltos de línea. |
| ídem | `limite_de_entradas_y_limpieza` | Tope de 100 entradas y vaciado del historial. |
| ídem | `fecha_utc_tiene_formato_estable` | La fecha UTC del historial mantiene un formato estable. |
| `sistema::inicio` | `lectura_no_falla_y_es_acotada` | La lectura de aplicaciones de inicio no falla y respeta el máximo de 256 entradas. |
| ídem | `aprobacion_interpreta_bytes_conocidos` | Interpretación de los bytes de `StartupApproved` (habilitado/deshabilitado). |
| ídem | `rechaza_nombres_invalidos_sin_tocar_registro` | Nombres vacíos, con NUL o demasiado largos se rechazan sin escribir en el registro. |
| `sistema::mantenimiento` | `categorias_respetan_su_directorio` | Cada extensión solo se admite en su origen. |
| ídem | `elimina_solo_el_archivo_de_prueba_que_no_cambio` | Solo se elimina el archivo propio que conserva tamaño, fechas y ruta. |
| ídem | `impulso_solo_sobre_auxiliar_propio` | El impulso de RAM actúa sobre un proceso auxiliar de prueba propio. |
| ídem | `rechaza_el_propio_proceso` | Se rechaza el proceso de PULZEH y PIDs del sistema. |
| ídem | `auxiliar_ram` (ignorada) | Proceso auxiliar que asigna 32 MB y espera 5 s; se ejecuta desde `impulso_solo_sobre_auxiliar_propio` con `--ignored`. |
| `sistema::memoria` | `calcula_la_mitad_de_la_memoria` | Porcentaje de memoria correcto. |
| ídem | `devuelve_cero_si_no_hay_memoria_total` | Evita división por cero. |
| `sistema::perfiles` | `perfiles_tienen_indice_reversible_y_limites` | Los cinco perfiles tienen índice reversible y el índice se limita al rango válido. |
| ídem | `perfiles_de_ahorro_reducen_muestreo` | Ahorro de batería reduce el muestreo a 3 s y pausa la animación; el resto respeta el ahorro manual. |
| `sistema::procesos` | `pid_del_sistema_no_se_consulta` | No se abre la ruta de PIDs reservados. |
| ídem | `ruta_del_propio_proceso_es_absoluta` | La ruta del proceso propio es absoluta y corresponde al ejecutable de prueba. |
| ídem | `detalle_del_propio_proceso_tiene_datos_reales` | El detalle del propio proceso devuelve ruta, firma, hilos, handles, prioridad y memoria reales. |
| ídem | `tiempo_de_arranque_es_real` | `tiempo_desde_arranque_ms` devuelve un tiempo real positivo. |
| `sistema::red` | `jitter_y_perdida_se_calculan_con_muestras` | Jitter (diferencia media absoluta entre RTT consecutivos) y pérdida porcentual con muestras conocidas. |
| ídem | `calcula_velocidades_por_intervalo` | Cálculo de descarga/subida por intervalo. |
| ídem | `ignora_intervalos_nulos_o_interfaces_nuevas` | No produce picos falsos con intervalos nulos o interfaces nuevas. |
| `sistema::seguridad` | `lectura_no_falla_y_es_coherente` | La lectura real de servicios/registro no falla y devuelve estados coherentes. |
| ídem | `servicio_inexistente_no_devuelve_estado` | Un servicio inexistente no devuelve estado inventado. |
| ídem | `dword_inexistente_es_none` | Un valor de registro inexistente se representa como `None`. |
| `sistema::velocidad` | `resumen_sin_datos_es_honesto` | El resumen de la prueba de velocidad sin datos muestra «no disponible» y no estima cifras. |
| `sistema::rendimiento` | `no_activa_eficiencia_si_cambio_el_instante_de_inicio` | EcoQoS rechaza un PID reutilizado. |
| ídem | `no_ajusta_el_propio_proceso_ni_pids_del_sistema` | Prioridad/EcoQoS rechazan PULZEH y PIDs del sistema. |
| `sistema::trabajos` | `ejecuta_y_devuelve_el_resultado` | La cola ejecuta un trabajo y devuelve su resultado. |
| ídem | `reparte_varios_trabajos` | Varios trabajos concurrentes se completan sin perder resultados. |
| `sistema::utilidades` | `limita_y_ordena` | Archivos grandes: tope de 100, orden, cancelación y clasificación por tipo. |

Resultado esperado y comprobado: **51 superadas, 1 ignorada (`auxiliar_ram`), 0 fallidas**. La línea adicional `1 passed; 51 filtered out` que aparece al ejecutar `cargo test` corresponde al subproceso de `auxiliar_ram` que lanza `impulso_solo_sobre_auxiliar_propio` para probar el impulso de RAM. Hay 52 atributos `#[test]` en total.

## Pruebas funcionales realizadas

- **Hardware nativo:** en esta máquina los discos físicos exponen interfaz, tipo, temperatura real (40–41 °C) y salud cuando el firmware la ofrece; los gráficos se leen del registro sin lanzar procesos auxiliares. CPU/GPU aparecen como «No disponible» en sensores porque ACPI no publica zonas térmicas.
- **Batería:** lectura nativa contrastada con el estado de Windows: diseño 63 041 mWh, máximo actual 58 247 mWh, restante 54 471 mWh, 73 ciclos y salud estimada coherente con la capacidad. La interfaz muestra «sin batería» en equipos de escritorio.
- **Limpieza:** la prueba automática crea un archivo temporal, comprueba que un archivo modificado no se borra y que el archivo propio sin cambios sí se elimina; las categorías rechazan rutas y extensiones ajenas.
- **Procesos:** se verificó el rechazo de autoajuste y de PIDs del sistema; el impulso de RAM se probó con un proceso auxiliar propio. No se modificaron procesos ajenos durante las pruebas.
- **Almacenamiento:** la prueba automática crea 106 archivos temporales propios y confirma el límite de 100 resultados, el orden descendente, la cancelación y la clasificación por tipo.
- **Aplicaciones de inicio:** la lectura real terminó sin error y respetó el límite de 256 entradas; no se modificó ninguna entrada del registro del usuario durante la verificación (la escritura y la restauración se cubren con pruebas unitarias de validación y revisión de código).
- **Inicio reversible:** las pruebas automáticas verifican la interpretación de bytes de `StartupApproved` y el rechazo de nombres inválidos sin escribir en el registro; no se deshabilitó ni rehabilitó ninguna entrada real.
- **Duplicados:** las cuatro pruebas automáticas crean archivos temporales propios (idénticos, mismo tamaño con prefijo distinto, enlaces duros y raíz inexistente/cancelación) y confirman comparación exacta y solo lectura.
- **Historial:** pruebas de escapado CSV/JSON, fecha UTC estable y límite de 100 entradas con vaciado; la exportación valida que `LOCALAPPDATA` sea absoluto.
- **Seguridad de solo lectura:** la lectura real de servicios y valores de registro terminó sin error y sin escribir nada; las pruebas cubren servicio y valor inexistentes.
- **Red ampliada:** las pruebas automáticas cubren jitter y pérdida ICMP con muestras conocidas; la prueba de velocidad solo tiene prueba de formato honesto sin datos. No se ejecutó la prueba de velocidad contra `speed.cloudflare.com` durante la verificación para no enviar datos externos.
- **Detalle de proceso y arranque:** las pruebas del propio proceso devuelven ruta absoluta, firma, hilos, handles, prioridad, memoria y tiempo de arranque reales; no se consultaron procesos ajenos.
- **Perfiles e interfaz:** pruebas de índice reversible, límites, intervalo y pausa de animación; las capturas actualizadas se tomaron con `LOCALAPPDATA` temporal y muestran las nuevas tarjetas.
- **Diálogos y herramientas:** las consultas rápidas dirigen a la herramienta prevista y el asistente muestra evidencia honesta con y sin procesos y reconoce las palabras clave ampliadas.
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

Se ejecutaron 10 ciclos completos con `medir.ps1` sobre el `target/release/PULZEH.exe` final del alcance ampliado (5 192 192 bytes; 12 s en Inicio, 18 s en Hardware, vuelta a Inicio y cinco cambios de vista con `Alt+3`/`Alt+1`). Cada ciclo registra CPU de PULZEH, CPU del sistema, CPU de PowerShell/WMI, memoria residente y privada, hilos, handles, procesos auxiliares nuevos y, por ser portátil, estado de energía. La tanda ampliada tiene 1 674 muestras (416 en Inicio, 630 en Hardware, 279 en VueltaInicio y 349 en TrasCambios); los resultados comparativos están en [RENDIMIENTO.md](RENDIMIENTO.md). Las cifras de la tanda de 1 670 muestras (4 987 392 bytes, antes de añadir el alcance ampliado) se conservan en el historial de commits y en [RENDIMIENTO.md](RENDIMIENTO.md) como referencia de la fase 15.

Resumen de la tanda final ampliada: PULZEH CPU media de 0,22 % en Hardware (frente a 0,15 % de 1.0.0), CPU externa máxima de 5,86 % (frente a 42,19 % de la base), sin procesos `powershell`, `pwsh`, `WMIC` ni `WmiPrvSE` nuevos en las diez fases de Hardware, y RAM residente media de 114,1 MB (frente a 133,0 MB). En la tanda limpia solo apareció un `conhost` ajeno en la fase Inicio del ciclo 7; en las diez fases de Hardware no hubo ninguno. Los picos de SYS de hasta 10,9 % en Hardware coinciden con actividad del entorno y con CPU de PULZEH de 0 % en ese instante. La variación de batería (44 % → 41 %, siempre «Descargando») y el reparto por fase se detallan en [RENDIMIENTO.md](RENDIMIENTO.md). En esta tanda la animación de Inicio estuvo activa durante casi toda la fase Inicio (el ciclo 1, sin foco efectivo, quedó en 0,24 %; el resto osciló alrededor de 1 %), por lo que la columna Inicio no es comparable con el reposo sin foco de la tanda anterior.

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
