# PULZEH 3.3.0 para Windows x64

> **Alerta de seguridad del 26 de diciembre de 2026. No usar ni distribuir la versión 3.3.0.** Defender detectó `Trojan:Win32/Bearfoos.A!ml` en una copia temporal en ejecución y confirmó su cuarentena a las 16:31:09. También detectó el archivo en las carpetas de compilación y entrega a las 16:33. El ejecutable de ambos ZIP de Windows comparte la huella SHA-256 `F637FBD22A30E2C9B8F2E9F1259DC30DE4ACA282D403C53A7448B05FCC46A562`. La causa sigue sin determinarse. Las pruebas funcionales que siguen son históricas y no acreditan la seguridad del binario.

## Motores y pruebas

| Sección | Función disponible | Evidencia y límites |
|---|---|---|
| Inicio | Cinco lecturas, máximos por recurso y proceso asociado | Comprobación de la identidad del proceso y las muestras. La correlación de la carga no establece la causa de una incidencia. |
| RAM y CPU | Filtro de presión e inactividad, seguimiento a 30 y 180 s, eficiencia temporal y restauración | Ensayos sobre procesos propios. La mediana al recorrer de nuevo 32 MiB en cinco rondas pasó de 0,236 ms a 13,534 ms tras el recorte. El modo automático de RAM está desactivado inicialmente. No se midió ahorro de batería. |
| Limpieza | 25 categorías, ocho más que en la candidata anterior. Exclusión de aplicaciones detectadas abiertas al iniciar el borrado y comprobación de identidad y ruta | Un perfil simulado con 25 archivos elegibles bloqueó las 18 selecciones al simular aplicaciones abiertas. Al repetir con ellas cerradas eliminó los 18 seleccionados y conservó los otros siete y los testigos protegidos. El borrado confirmado es permanente. |
| Almacenamiento | Inventario de carpetas y aplicaciones registradas, Windows Update, Papelera, paquetes antiguos y categorías de Windows | Solo lectura en la revisión profunda. Un registro ausente no demuestra que una carpeta sea prescindible. |
| Procesos | Módulos, fallos de página, identificación de usuarios de un archivo y gestión de procesos | Probado con un proceso propio. Los procesos protegidos pueden limitar la consulta. |
| Internet | TCP con EStats y medición de cinco segundos de TCP y UDP por proceso con ETW. Comprobación DNS con confirmación | Eventos sintéticos por dirección y protocolo. Denegación real de ETW con código 5. Se comprobó el recuento UDP global alternativo. Los fallos de DNS se simularon. Falta una red aislada para ensayar cortes y VPN. |
| Inicio de Windows | Historial de 30 días con eventos 100 y 101, último arranque y mediana, asociación alternativa por ruta con procesos vivos y respaldo de entradas compatibles | Pruebas de XML. Canal de diagnóstico denegado. La hora de apertura no cuantifica retraso. Queda pendiente una restauración tras reiniciar Windows en una VM. |

Las nuevas reglas cubren Vivaldi, Chromium, Opera, Opera GX, Postman, Notion, Obsidian y Visual Studio Code Insiders. Se refieren a ubicaciones concretas de caché.

## Verificación

Formato, Clippy con advertencias como errores y compilación optimizada correctos. La ejecución normal aprobó 106 pruebas y omitió cuatro especiales. La ampliada aprobó 109 sin fallos en 189,48 s. Quedó fuera la de navegadores, ejecutada aparte sobre tres estructuras temporales simuladas con testigo. Los intentos con perfiles desechables de Chrome, Edge y Brave instalados fallaron al iniciar el proceso gráfico o agotaron el tiempo de espera. No se desactivaron las protecciones del navegador.

Se verificaron el ZIP portable, los archivos del asistente local y el contenido del gabinete MSI. Instalación, apertura, desinstalación y rechazo de archivos alterados o ajenos se ensayaron en carpetas temporales con el asistente por usuario. Se comprobaron tablas, destino y coste del MSI sin instalarlo. Falta su ciclo completo en una máquina desechable.

## Resultados locales

[Series de dibujo e interacción](v33/interfaz.txt) con los ejecutables de los ZIP a 1575 × 950. La mediana de tres tiempos medios por cuadro de dibujo fue 4,806 ms en 3.2 y 4,787 ms en 3.3. En interacción fue 4,882 y 4,896 ms. Cada serie incluyó 180 cuadros de dibujo o 600 de interacción sintética. La variabilidad impide deducir una mejora general. Se actualizó la guía del ZIP tras el ensayo sin cambiar el ejecutable.

Medición de ventana con una serie completa por versión. [3.2](v33/ventana-32.csv) y [3.3](v33/ventana-33.csv). En 3.3 la ventana apareció en 368 ms, con 54,534 MB residentes en reposo y 41,632 MB al minimizar. CPU media de 0,349 % y 0,008 % respectivamente durante intervalos de 12 s. Son datos de un equipo y una sesión. Se repitió la serie anterior tras corregir el cierre de ventana del instrumento de prueba.

La [auditoría de 14 referencias](AUDITORIA-COMPETENCIA-32.md) describe el punto de partida. Microsoft PC Manager, CCleaner y BleachBit no estaban disponibles para ensayos equivalentes. Siguen sin demostrarse la paridad funcional y la ventaja de rendimiento.

## Repetir las pruebas

Con Rust MSVC, Windows SDK y dependencias ya descargadas, desde la raíz del proyecto en PowerShell 7.

```powershell
cargo fmt --all -- --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
cargo test --locked --offline -- --include-ignored --skip cache_real_desechable --test-threads=2 --nocapture
cargo build --locked --offline --release
$ensayo = cargo test --locked --offline --no-run --message-format=json | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.profile.test -and $_.executable } | Select-Object -First 1 -ExpandProperty executable
python pruebas/navegadores.py $ensayo --simular
python pruebas/navegadores.py $ensayo
```

La última orden inicia los navegadores compatibles instalados con perfiles temporales y un servidor local. El ensayo simulado no inicia navegadores. Para comparar dos paquetes propios de confianza, usa `python pruebas/comparar_versiones.py archivo-anterior.zip archivo-actual.zip`. Para empaquetar, ejecuta `./pruebas/empaquetar.ps1 -PorArchivo` con .NET Framework 4.8 y herramientas de Windows disponibles.
