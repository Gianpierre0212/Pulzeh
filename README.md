# PULZEH para Windows x64

La aplicación activa se desarrolla en Rust (versión de PULZEH 1.1.0) con egui, winit, sysinfo y las API de Windows. Los informes de versiones anteriores documentan resultados históricos. La 3.3.0 sigue retirada tras una alerta de Defender.

## Traslado a otro PC

El archivo PULZEH-1.1.0.bundle contiene la rama main y su historial. Con Git instalado, abre PowerShell en la carpeta que contiene el archivo y ejecuta lo siguiente en una ubicación sin carpeta PULZEH previa.

    git clone -b main ./PULZEH-1.1.0.bundle PULZEH
    cd PULZEH
    git status
    git log -1 --oneline

El remoto origin apuntará al archivo local. El paquete no incluye herramientas, dependencias descargadas, compilaciones ni preferencias del Registro. En un equipo nuevo con conexión autorizada se puede preparar la caché con el siguiente comando desde la raíz del proyecto. El resto de las comprobaciones utiliza la caché local.

    cargo --config net.offline=false fetch --locked --target x86_64-pc-windows-msvc

## Verificación local

Se requiere Rust estable para x86_64-pc-windows-msvc con rustfmt y Clippy, PowerShell 7, bibliotecas MSVC, Windows SDK y dependencias en caché. Usar una consola de desarrollo x64 con LIB configurada y la telemetría de herramientas resuelta. Cargo trabaja sin red. Esto no restringe otros procesos de Windows.

Detenerse si falla cualquier paso. Usar un perfil de pruebas aislado.

    $env:Path = "$(rustc --print sysroot)\lib\rustlib\x86_64-pc-windows-msvc\bin;$env:Path"
    $env:CARGO_TARGET_DIR = "$PWD\target\llvm"
    cargo check --offline --locked --all-targets
    cargo clippy --offline --locked --all-targets -- -D warnings
    cargo build --offline --locked
    cargo test --offline --locked --no-run

Analizar el ejecutable de pruebas indicado por Cargo con pruebas/verificar-defender.ps1 -Archivo antes de ejecutar la suite. Tras confirmar el examen, continuar con los siguientes pasos.

    cargo test --offline --locked -- --test-threads=1
    cargo build --release --offline --locked
    ./pruebas/licencias.ps1
    ./pruebas/instalador-rust.ps1
    ./pruebas/validar-rust.ps1

El empaquetado comprueba el gabinete y solicita el examen de Defender. La validación compara archivos mediante una imagen administrativa. Probar instalación, accesos directos y desinstalación en un perfil limpio antes de publicar.

Consultar [el informe de verificación](docs/VERIFICACION-110.md) y la [guía](LEEME.txt).
