"""Genera cachés reales y desechables. No reutiliza el perfil del usuario."""
import http.server
import os
from pathlib import Path
import re
import subprocess
import tempfile
import threading
import time
import argparse

RAIZ = Path(__file__).resolve().parents[1]
APPS = [
    ("Chrome", r"C:\Program Files\Google\Chrome\Application\chrome.exe", r"Google\Chrome\User Data",9),
    ("Edge", r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",r"Microsoft\Edge\User Data",8),
    ("Brave", r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe",r"BraveSoftware\Brave-Browser\User Data",10),
]

class Sitio(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass
    def do_GET(self):
        js = self.path == '/datos.js'
        datos = (b'document.title="prueba-pulzeh";/*'+b'a'*100000+b'*/') if js else b'<html><head><script src="/datos.js"></script></head><body>local</body></html>'
        self.send_response(200)
        self.send_header('Content-Type', 'text/javascript' if js else 'text/html')
        self.send_header('Cache-Control','public, max-age=864000')
        self.send_header('Content-Length',str(len(datos)))
        self.end_headers()
        self.wfile.write(datos)

def probar(sitio, carpeta, ensayo):
    fallos = []
    for app in APPS:
        try:
            prueba_individual(sitio, carpeta, ensayo, app)
        except (RuntimeError,AssertionError,OSError,subprocess.SubprocessError) as e:
            info=e.stderr[-400:] if isinstance(e,subprocess.TimeoutExpired) and e.stderr else str(e)[-350:]
            fallos.append((app[0],info))
    if fallos:
        raise RuntimeError(fallos)

def prueba_individual(sitio, carpeta, ensayo, app):
    nombre, exe, relativa, grupo = app
    if sitio and not Path(exe).is_file():
        print(nombre,'no instalado')
        return
    base = carpeta / nombre
    perfil = base / relativa
    perfil.mkdir(parents=True)
    argumentos = [exe, '--headless=new','--no-first-run','--no-default-browser-check',
                 '--disable-background-networking','--disable-sync','--disable-component-update',
                 '--disable-extensions','--disable-gpu','--no-proxy-server',
                 '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1',
                 '--user-data-dir='+str(perfil), '--dump-dom',sitio]
    def abrir():
        p = subprocess.run(argumentos, capture_output=True, timeout=15, creationflags=subprocess.CREATE_NO_WINDOW)
        if p.returncode or b'prueba-pulzeh' not in p.stdout:
            raise RuntimeError((nombre, p.returncode, p.stderr[-260:]))
    cache = perfil/'Default'/'Cache'/'Cache_Data'
    if sitio:
        abrir()
    else:
        cache.mkdir(parents=True)
        (cache/'0123456789abcdef_0').write_bytes(b'ejemplo')
        print('Simulación de estructura', nombre, flush=True)
    entradas = [f for f in cache.iterdir() if re.fullmatch(r'[0-9a-fA-F]{16}_[01s]',f.name)]
    assert entradas, nombre
    for f in entradas:
        t=time.time()-10*86400
        os.utime(f,(t,t))
    print(nombre, len(entradas),'archivos',sum(f.stat().st_size for f in entradas),'bytes',flush=True)
    if ensayo:
        control=perfil/'Default'/'Network'/'testigo-pulzeh.txt'
        control.parent.mkdir(exist_ok=True)
        with control.open('xb') as f:
            f.write(b'conservar')
        env={**os.environ, 'LOCALAPPDATA':str(base),'APPDATA':str(base),'SystemRoot':str(base/'Windows'),
             'PULZEH_ENSAYO_WEB':str(base),'PULZEH_GRUPO':str(grupo)}
        subprocess.run([ensayo,'--ignored','--exact','sistema::asistente::cache_real_desechable','--nocapture'],
                        cwd=RAIZ, env=env,check=True,timeout=20)
        assert control.read_bytes()==b'conservar' and all(not p.exists() for p in entradas)
        if sitio:
            abrir()
            print(nombre, 'reapertura correcta', flush=True)
        else:
            print(nombre, 'caché simulada eliminada y testigo intacto', flush=True)

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ensayo", type=Path, help="Binario de pruebas de cargo test --no-run")
    parser.add_argument("--simular", action="store_true", help="Solo estructuras de prueba sin abrir navegadores")
    args = parser.parse_args()
    binario = args.ensayo.resolve(strict=True)
    (RAIZ / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="pulzeh-web-", dir=RAIZ / "target") as tmp:
        if args.simular:
            probar("", Path(tmp), binario)
        else:
            if not any(Path(app[1]).is_file() for app in APPS):
                raise SystemExit("Sin navegadores compatibles instalados")
            with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Sitio) as httpd:
                threading.Thread(target=httpd.serve_forever, daemon=True).start()
                try:
                    probar(f"http://127.0.0.1:{httpd.server_port}/", Path(tmp), binario)
                finally:
                    httpd.shutdown()
