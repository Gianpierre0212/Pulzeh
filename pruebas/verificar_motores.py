"""Comprobación local de PULZEH. No instala ni inicia la aplicación."""

import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import threading
import time
from datetime import datetime


RAIZ = Path(__file__).resolve().parents[1]
DESTINO = RAIZ / "target" / "motores"
REGISTRO = DESTINO / "revision-motores.log"


def comprobar(cargo, argumentos, informar):
    inicio = time.monotonic()
    informar("cargo " + " ".join(argumentos))
    terminado = threading.Event()

    def mostrar_espera():
        while not terminado.wait(20):
            segundos = int(time.monotonic() - inicio)
            informar(f"El comando sigue abierto ({segundos} s). Ctrl+C para cancelar.")

    with subprocess.Popen(
        [cargo, *argumentos], cwd=RAIZ, stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
        encoding="utf-8", errors="replace",
        env={**os.environ, "CARGO_NET_OFFLINE": "true", "CARGO_TERM_COLOR": "never"},
    ) as proceso:
        aviso = threading.Thread(target=mostrar_espera, daemon=True)
        aviso.start()
        try:
            for linea in proceso.stdout:
                informar(linea.rstrip())
            resultado = proceso.wait()
        except KeyboardInterrupt:
            if proceso.poll() is None:
                proceso.terminate()
            raise
        finally:
            terminado.set()
            aviso.join()
    informar(f"Salida {resultado} en {time.monotonic() - inicio:.1f} s")
    return resultado


def verificar():
    if not (RAIZ / "Cargo.toml").is_file() or not (RAIZ / "Cargo.lock").is_file():
        print("Faltan Cargo.toml o Cargo.lock. Comprueba la carpeta del proyecto.")
        return 1
    DESTINO.mkdir(parents=True, exist_ok=True)
    print(f"Registro local: {REGISTRO}", flush=True)
    with REGISTRO.open("w", encoding="utf-8") as archivo:
        bloqueo = threading.Lock()

        def informar(texto):
            for ruta, etiqueta in [(RAIZ, "<proyecto>"), (Path.home(), "<usuario>")]:
                texto = texto.replace(str(ruta), etiqueta).replace(ruta.as_posix(), etiqueta)
            with bloqueo:
                print(texto, flush=True)
                print(texto, file=archivo, flush=True)

        informar(f"PULZEH | {datetime.now().isoformat(timespec='seconds')}")
        cargo = shutil.which("cargo.exe")
        if not cargo:
            informar("No se encontro cargo.exe en PATH. Se detuvo la verificacion.")
            return 1
        opciones = ["--offline", "--locked", "--target-dir", str(DESTINO)]
        pasos = [
            ["check", "--all-targets", *opciones],
            ["test", *opciones],
            ["build", "--release", *opciones],
        ]
        try:
            for numero, paso in enumerate(pasos, 1):
                informar(f"[{numero}/{len(pasos)}]")
                if comprobar(cargo, paso, informar):
                    informar("FALLO. Revisa el primer error de esta etapa.")
                    return 1
            binario = DESTINO / "release" / "PULZEH.exe"
            hash_exe = hashlib.sha256()
            with binario.open("rb") as entrada:
                for bloque in iter(lambda: entrada.read(1024 * 1024), b""):
                    hash_exe.update(bloque)
            informar(f"SHA-256 de {binario}: {hash_exe.hexdigest()}")
            informar("OK. Compilacion y pruebas normales completadas.")
            informar("Pendientes las pruebas ignoradas, la interfaz y la revision de seguridad.")
            return 0
        except KeyboardInterrupt:
            informar("CANCELADO. Verificacion incompleta.")
            return 130
        except OSError as error:
            informar(f"ERROR: {error}")
            return 1


if __name__ == "__main__":
    sys.exit(verificar())
