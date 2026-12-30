use super::trabajos::ejecutar;
use std::sync::mpsc::{self, Receiver};
#[cfg(test)]
use std::{os::windows::process::CommandExt, process::Command};

#[derive(Default, Clone, Copy)]
pub struct Revision {
    pub cantidad: usize,
    pub cpu: f32,
    pub ram: f32,
    pub libre: Option<u64>,
}

#[derive(Default)]
pub struct Asistente {
    pub dias: u8,
    pub tareas: super::mantenimiento::Tareas,
    pub temporales: Option<Temporales>,
    pub cancelar_escaneo: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub escaneo: Option<Receiver<Temporales>>,

    pub inicio_revision: Option<std::time::Instant>,
    pub actual: Option<Revision>,
    pub anterior: Option<Revision>,
    pub consulta: String,
    pub historial: std::collections::VecDeque<(String, Vec<usize>, String)>,
    pub herramienta: Option<usize>,
    pub planes: Vec<(String, String)>,
    pub activo: String,
    pub previo: String,
    pub mensaje: String,
    pub pendiente: Option<Receiver<Result<Planes, String>>>,
    /// Consulta a la espera de una muestra con procesos para adjuntar evidencia real.
    pub refrescar: Option<(String, std::time::Instant)>,
}

type Planes = (Vec<(String, String)>, String, String);

impl Asistente {
    pub fn empezar(&mut self) {
        if let Some(r) = self.actual.filter(|r| r.cantidad == 5) {
            self.anterior = Some(r);
        }
        self.inicio_revision = Some(std::time::Instant::now());
        self.actual = Some(Revision::default());
    }
    pub fn medir(&mut self, cpu: f32, ram: f32, discos: &sysinfo::Disks) {
        if let Some(r) = self.actual.as_mut().filter(|r| r.cantidad < 5) {
            r.cpu += cpu / 5.;
            r.ram += ram / 5.;
            r.cantidad += 1;
            r.libre = espacio_libre(discos);
        }
    }
    pub fn energia(&mut self, plan: Option<String>) {
        if self.pendiente.is_some() {
            return;
        }
        let esperado = self.activo.clone();
        self.pendiente = Some(ejecutar(move || consultar(plan.as_deref(), &esperado)));
        self.mensaje = "Consultando Windows…".into();
    }
    pub fn analizar(&mut self) {
        if self.escaneo.is_some() || self.tareas.borrando.is_some() {
            return;
        }

        self.tareas.pagina = 0;
        self.temporales = None;
        self.tareas.buscar.clear();
        self.tareas.categoria = 0;
        let dias = self.dias.max(1);
        self.cancelar_escaneo = Default::default();
        let cancelar = self.cancelar_escaneo.clone();
        self.escaneo = Some(ejecutar(move || {
            let mut t = temporales(dias, &cancelar);
            t.lista.sort_unstable_by_key(|v| std::cmp::Reverse(v.bytes));
            t
        }));
    }

    pub fn recibir(&mut self, limpieza_abierta: bool) {
        if let Some(rx) = &self.escaneo {
            match rx.try_recv() {
                Ok(datos) => {
                    if limpieza_abierta || self.herramienta == Some(3) {
                        self.temporales = Some(datos);
                    }
                    self.escaneo = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.escaneo = None;
                    self.temporales = None;
                    self.tareas.informe = "No se completó el análisis. Inténtalo de nuevo.".into();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let Some(rx) = &self.pendiente else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok((lista, activo, previo))) => {
                self.previo = previo;
                self.planes = lista;
                self.activo = activo;
                self.mensaje = "Plan activo verificado".into();
            }
            Ok(Err(e)) => self.mensaje = e,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => self.mensaje = "Consulta interrumpida".into(),
        }
        self.pendiente = None;
    }
}

// Los identificadores de la interfaz se comparan con una enumeración nueva.
// Nunca se interpreta la salida localizada de una herramienta externa.
fn consultar(destino: Option<&str>, esperado: &str) -> Result<Planes, String> {
    use super::energia::{activo, enumerar, identificador};
    let planes = enumerar()?;
    let mut actual = activo()?;
    if let Some(id) = destino {
        let Some((guid, _)) = planes.iter().find(|(g, _)| identificador(g) == id) else {
            return Err("Plan desconocido. Actualiza los planes.".into());
        };
        if actual != esperado {
            return Err("El plan activo cambió. Actualiza antes de continuar.".into());
        }
        if id == actual {
            return Err("Ese plan ya está activo.".into());
        }
        super::energia::respaldar(&actual, id)?;
        if activo()? != actual {
            return Err("El plan cambió durante la revisión. Actualiza antes de continuar.".into());
        }
        // SAFETY: guid apunta a una entrada viva de la enumeración local.
        let resultado = unsafe {
            windows_sys::Win32::System::Power::PowerSetActiveScheme(std::ptr::null_mut(), guid)
        };
        if resultado != 0 {
            return Err(format!("Windows rechazó el plan ({resultado})."));
        }
        actual = activo()?;
        if actual != id {
            return Err("No se confirmó el cambio. Actualiza los planes.".into());
        }
    }
    let previo = super::energia::anterior(&actual)
        .filter(|id| planes.iter().any(|(g, _)| identificador(g) == *id))
        .unwrap_or_default();
    Ok((
        planes
            .into_iter()
            .map(|(g, nombre)| (identificador(&g), nombre))
            .collect(),
        actual,
        previo,
    ))
}

#[test]
fn planes_solo_lectura() {
    let (planes, activo, _) = consultar(None, "").expect("enumeración de energía");
    assert!(
        planes
            .iter()
            .any(|(id, nombre)| id == &activo && !nombre.is_empty())
    );
    assert!(consultar(Some("no-es-un-plan"), &activo).is_err());
}

#[derive(Default)]
pub struct Temporales {
    pub lista: Vec<super::mantenimiento::Archivo>,
    pub bytes: u64,
    pub archivos: u64,
    pub sin_acceso: u64,
    pub protegidos: u64,
    pub sin_identidad: u64,
    pub sin_regla: u64,
    pub recientes: u64,
    pub origenes: usize,
    pub parcial: bool,
}

// Inventario acotado y de solo lectura. No seguimos enlaces ni puntos de unión.
fn temporales(dias: u8, cancelar: &std::sync::atomic::AtomicBool) -> Temporales {
    use std::os::windows::fs::MetadataExt;
    let mut datos = Temporales::default();
    let mut pendientes: Vec<_> = super::mantenimiento::Origen::TODOS
        .into_iter()
        .rev()
        .filter_map(|origen| origen.raiz().map(|base| (origen, base.clone(), base)))
        .collect();
    datos.origenes = pendientes.len();
    if pendientes.is_empty() {
        datos.parcial = true;
        return datos;
    }
    let mut entradas = 0;
    let inicio = std::time::Instant::now();
    while let Some((origen, base, ruta)) = pendientes.pop() {
        if cancelar.load(std::sync::atomic::Ordering::Relaxed) || inicio.elapsed().as_secs() >= 8 {
            datos.parcial = true;
            break;
        }
        // La carpeta pudo cambiar entre su enumeración y su turno en la cola.
        if !std::fs::symlink_metadata(&ruta)
            .is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x1400 == 0)
        {
            datos.protegidos += 1;
            continue;
        }
        let Ok(lista) = std::fs::read_dir(&ruta) else {
            datos.sin_acceso += 1;
            continue;
        };
        for entrada in lista {
            entradas += 1;
            if cancelar.load(std::sync::atomic::Ordering::Relaxed)
                || entradas > 50000
                || inicio.elapsed().as_secs() >= 8
            {
                datos.parcial = true;
                return datos;
            }
            let Ok(archivo) = entrada else {
                datos.sin_acceso += 1;
                continue;
            };
            let Ok(meta) = archivo.metadata() else {
                datos.sin_acceso += 1;
                continue;
            };
            if meta.file_attributes() & 0x1400 != 0
                || (meta.is_file() && meta.file_attributes() & 5 != 0)
            {
                datos.protegidos += 1;
                continue;
            }
            let ruta = archivo.path();
            if meta.is_dir() {
                if origen.descender(&base, &ruta) {
                    pendientes.push((origen, base.clone(), ruta));
                }
                continue;
            }
            if meta.is_file() {
                let Some(grupo) = origen.verificar(&base, &ruta) else {
                    datos.sin_regla += 1;
                    continue;
                };
                let minimo = dias.max(1);
                let Some(edad) = meta.modified().ok().and_then(|t| t.elapsed().ok()) else {
                    datos.sin_acceso += 1;
                    continue;
                };
                if edad.as_secs() < u64::from(minimo) * 86400 {
                    datos.recientes += 1;
                    continue;
                }
                let Some(identidad) = super::mantenimiento::identidad_unica(&ruta) else {
                    datos.sin_identidad += 1;
                    continue;
                };
                datos.bytes = datos.bytes.saturating_add(meta.len());
                datos.archivos += 1;
                datos.lista.push(super::mantenimiento::Archivo {
                    identidad,
                    origen,
                    grupo,
                    ruta,
                    bytes: meta.len(),
                    fecha: meta.last_write_time(),
                    creacion: meta.creation_time(),
                    elegido: false,
                });
            }
        }
    }
    datos
}

pub fn espacio_libre(discos: &sysinfo::Disks) -> Option<u64> {
    let unidad = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    discos
        .list()
        .iter()
        .find(|d| {
            d.mount_point()
                .to_string_lossy()
                .trim_end_matches('\\')
                .eq_ignore_ascii_case(&unidad)
                && d.total_space() > 0
        })
        .map(|d| d.available_space())
}

#[test]
fn conserva_inventario_solo_mientras_esta_abierta_la_limpieza() {
    for (herramienta, optimizar, esperado) in [
        (None, true, true),
        (Some(3), false, true),
        (None, false, false),
    ] {
        let (tx, rx) = mpsc::channel();
        let mut a = Asistente {
            herramienta,
            escaneo: Some(rx),
            ..Default::default()
        };
        tx.send(Temporales::default()).unwrap();
        a.recibir(optimizar);
        assert_eq!(a.temporales.is_some(), esperado);
        assert!(a.escaneo.is_none());
    }
}

#[test]
fn limpieza_multiperfil_solo_borra_la_seleccion_compatible() {
    use super::mantenimiento::{CATEGORIAS, limpiar_verificados};
    use std::{
        fs,
        sync::atomic::{AtomicBool, AtomicUsize},
        time::{Duration, SystemTime},
    };
    const MARCA: &str = "PULZEH_ENSAYO_PERFILES";
    if std::env::var_os(MARCA).is_none() {
        let base = std::env::temp_dir().join(format!("pulzeh-perfiles-{}", std::process::id()));
        fs::create_dir(&base).unwrap();
        let hijo = Command::new(std::env::current_exe().unwrap())
            .env(MARCA, &base)
            .env("LOCALAPPDATA", &base)
            .env("APPDATA", &base)
            .env("SystemRoot", base.join("Windows"))
            .args([
                "--exact",
                "sistema::asistente::limpieza_multiperfil_solo_borra_la_seleccion_compatible",
                "--nocapture",
            ])
            .creation_flags(0x08000000)
            .status()
            .unwrap();
        assert!(hijo.success());
        fs::remove_dir_all(base).unwrap();
        return;
    }
    let base = std::path::PathBuf::from(std::env::var_os(MARCA).unwrap());
    assert_eq!(
        Some(base.as_os_str()),
        std::env::var_os("LOCALAPPDATA").as_deref()
    );
    assert_eq!(
        Some(base.as_os_str()),
        std::env::var_os("APPDATA").as_deref()
    );
    assert_eq!(
        Some(base.join("Windows").as_os_str()),
        std::env::var_os("SystemRoot").as_deref()
    );
    let crear = |ruta: &str, dias: u64| {
        let ruta = base.join(ruta);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        let mut f = fs::File::create_new(&ruta).unwrap();
        std::io::Write::write_all(&mut f, b"datos").unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(dias * 86400))
            .unwrap();
        ruta
    };
    let mut originales = Vec::new();
    for (i, ruta) in [
        r"Temp\prueba.tmp",r"Temp\informe.log",r"Temp\traza.etl",r"CrashDumps\prueba.dmp",
        r"D3DSCache\demo.idx",r"Microsoft\Windows\WER\ReportArchive\prueba\informe.wer",
        r"Microsoft\Windows\Explorer\thumbcache_42.db",
        r"Microsoft\Edge\User Data\Default\Cache\Cache_Data\1234567890abcdef_0",
        r"Google\Chrome\User Data\Profile 1\Cache\Cache_Data\1234567890abcdef_1",
        r"BraveSoftware\Brave-Browser\User Data\Profile 4\Cache\Cache_Data\1234567890abcdef_s",
        r"Windows\Temp\prueba.tmp",r"NVIDIA\DXCache\demo.bin",
        r"Mozilla\Firefox\Profiles\abcd1234.default-release\cache2\entries\1234567890123456789012345678901234567890",
        r"AMD\DxCache\prueba.dxcache",r"discord\Cache\Cache_Data\1234567890abcdef_0",
        r"Slack\Cache\Cache_Data\1234567890abcdef_0",r"Code\Cache\Cache_Data\1234567890abcdef_0",
        r"Vivaldi\User Data\Default\Cache\Cache_Data\1234567890abcdef_0",
        r"Chromium\User Data\Profile 2\Code Cache\js\1234567890abcdef_1",
        r"Opera Software\Opera Stable\Cache\Cache_Data\1234567890abcdef_0",
        r"Opera Software\Opera GX Stable\Cache\Cache_Data\1234567890abcdef_1",
        r"Postman\Cache\Cache_Data\1234567890abcdef_0",
        r"Notion\Cache\Cache_Data\1234567890abcdef_0",
        r"obsidian\Cache\Cache_Data\1234567890abcdef_0",
        r"Code - Insiders\Cache\Cache_Data\1234567890abcdef_0"
    ].iter().enumerate(){
        originales.push((i+1,crear(ruta,10)));
    }
    let mut protegidos: Vec<_> = [
        r"Temp\documento.pdf",
        r"Temp\instalador.msi",
        r"Temp\sesion.sqlite",
        r"Temp\personal.docx",
        r"Google\Chrome\User Data\Profile 1\Network\Cookies",
        r"Google\Chrome\User Data\Profile 1\Cache\Cache_Data\Login Data",
        r"Google\Chrome\User Data\Profile 1\Cache\Cache_Data\subdir\1234567890abcdef_1",
        r"Mozilla\Firefox\Profiles\abcd1234.default-release\logins.json",
        r"Code\Cache\Cache_Data\History",
        r"Temp\enlace.tmp",
    ]
    .iter()
    .map(|p| crear(p, 35))
    .collect();
    fs::hard_link(protegidos.last().unwrap(), base.join("Temp/segundo.tmp")).unwrap();
    protegidos.push(crear(r"Windows\Temp\reciente.tmp", 4));
    protegidos.push(crear(r"Temp\nuevo.tmp", 0));
    assert!(temporales(1, &AtomicBool::new(true)).parcial);
    let parar = AtomicBool::new(false);
    let mut datos = temporales(1, &parar);
    assert!(!datos.parcial);
    assert_eq!(datos.lista.len(), CATEGORIAS.len() - 1);
    assert_eq!(datos.sin_identidad, 2);
    assert_eq!(datos.recientes, 1);
    for (grupo, ruta) in &originales {
        if *grupo == 11 {
            assert!(ruta.exists() && !datos.lista.iter().any(|f| f.grupo == 11));
            continue;
        }
        let f = datos.lista.iter_mut().find(|f| f.grupo == *grupo).unwrap();
        assert_eq!(f.ruta, fs::canonicalize(ruta).unwrap());
        assert!(!f.elegido);
        f.elegido = *grupo >= 8;
    }
    let bloqueadas = limpiar_verificados(
        &datos.lista,
        &AtomicUsize::default(),
        &parar,
        &[true; CATEGORIAS.len()],
    );
    assert_eq!(
        (bloqueadas.eliminados, bloqueadas.aplicacion_abierta),
        (0, 17)
    );
    let r = limpiar_verificados(
        &datos.lista,
        &AtomicUsize::default(),
        &parar,
        &[false; CATEGORIAS.len()],
    );
    assert_eq!((r.eliminados, r.sin_elegir, r.bytes), (17, 7, 85));
    assert!(protegidos.iter().all(|p| p.exists()));
    assert!(
        originales
            .iter()
            .all(|(grupo, p)| p.exists() == (*grupo < 8 || *grupo == 11))
    );
}

#[test]
#[ignore = "Requiere perfiles de pruebas/navegadores.py"]
fn cache_real_desechable() {
    use super::mantenimiento::{CATEGORIAS, limpiar_verificados};
    use std::sync::atomic::{AtomicBool, AtomicUsize};
    let temporal = std::env::var_os("PULZEH_ENSAYO_WEB")
        .expect("Usa pruebas/navegadores.py para generar perfiles desechables");
    let base = std::fs::canonicalize(temporal).unwrap();
    let target = std::fs::canonicalize("target").unwrap();
    let carpeta = base.parent().unwrap();
    assert_eq!(carpeta.parent(), Some(target.as_path()));
    assert!(
        carpeta
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("pulzeh-web-")
    );
    let grupo = std::env::var("PULZEH_GRUPO")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    assert!(matches!(grupo, 8..=10));
    for k in ["LOCALAPPDATA", "APPDATA"] {
        assert_eq!(
            std::fs::canonicalize(std::env::var_os(k).unwrap()).unwrap(),
            base
        );
    }
    let parar = AtomicBool::default();
    let datos = temporales(7, &parar);
    let mut candidatos: Vec<_> = datos
        .lista
        .into_iter()
        .filter(|f| f.grupo == grupo && f.ruta.starts_with(&base))
        .collect();
    assert!(!candidatos.is_empty());
    for f in &mut candidatos {
        assert!(!f.elegido);
        f.elegido = true;
    }
    let r = limpiar_verificados(
        &candidatos,
        &AtomicUsize::default(),
        &parar,
        &[false; CATEGORIAS.len()],
    );
    assert_eq!(r.eliminados, candidatos.len());
}
