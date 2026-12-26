use std::{
    fs,
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
        process::CommandExt,
    },
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{Receiver, TryRecvError},
    },
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Storage::FileSystem::*,
    System::{
        ProcessStatus::{K32EmptyWorkingSet, K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        RemoteDesktop::ProcessIdToSessionId,
        Threading::*,
    },
};

#[derive(Clone)]
pub struct Archivo {
    pub origen: Origen,
    pub grupo: usize,
    pub ruta: PathBuf,
    pub bytes: u64,
    pub fecha: u64,
    pub creacion: u64,
    pub elegido: bool,
}

pub const CATEGORIAS: [&str; 12] = [
    "Caché y temporales",
    "Registros temporales",
    "Otros en Temp",
    "Volcados de errores",
    "Caché de DirectX",
    "Informes de Windows archivados",
    "Caché de miniaturas",
    "Caché de Edge",
    "Caché de Chrome",
    "Caché de Brave",
    "Temporales de Windows",
    "Caché gráfica NVIDIA",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origen {
    Temporal,
    Volcados,
    DirectX,
    Informes,
    Miniaturas,
    Edge,
    Chrome,
    Brave,
    Windows,
    Graficos,
}
impl Origen {
    pub const TODOS: [Self; 10] = [
        Self::Volcados,
        Self::DirectX,
        Self::Informes,
        Self::Miniaturas,
        Self::Edge,
        Self::Chrome,
        Self::Brave,
        Self::Windows,
        Self::Graficos,
        Self::Temporal,
    ];
    // Solo carpetas concretas del perfil. No se aceptan rutas de la interfaz ni enlaces intermedios.
    pub fn raiz(self) -> Option<PathBuf> {
        let ruta = match self {
            Self::Edge => r"Microsoft\Edge\User Data\Default\Cache\Cache_Data",
            Self::Chrome => r"Google\Chrome\User Data\Default\Cache\Cache_Data",
            Self::Brave => r"BraveSoftware\Brave-Browser\User Data\Default\Cache\Cache_Data",
            Self::Windows => "Temp",
            Self::Graficos => r"NVIDIA\DXCache",
            Self::Temporal => "Temp",
            Self::Volcados => "CrashDumps",
            Self::DirectX => "D3DSCache",
            Self::Informes => r"Microsoft\Windows\WER\ReportArchive",
            Self::Miniaturas => r"Microsoft\Windows\Explorer",
        };
        let perfil = PathBuf::from(std::env::var_os(if self == Self::Windows {
            "SystemRoot"
        } else {
            "LOCALAPPDATA"
        })?);
        if !matches!(perfil.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)))
        {
            return None;
        }
        if !perfil.is_absolute() {
            return None;
        }
        let mut base = fs::canonicalize(perfil).ok()?;
        for parte in std::path::Path::new(ruta).iter() {
            base.push(parte);
            let m = fs::symlink_metadata(&base).ok()?;
            if !m.is_dir() || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                return None;
            }
        }
        Some(base)
    }
    pub fn clasificar(self, ruta: &std::path::Path) -> Option<usize> {
        let ext = ruta
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match (self, ext.as_str()) {
            (Self::Windows, "tmp" | "temp") => Some(11),
            (Self::Graficos, "bin" | "toc") => Some(12),
            (Self::Chrome | Self::Edge | Self::Brave, _) => {
                let nombre = ruta.file_name()?.to_str()?;
                let (hash, parte) = nombre.rsplit_once('_')?;
                if hash.len() != 16
                    || !hash.bytes().all(|b| b.is_ascii_hexdigit())
                    || !matches!(parte, "0" | "1" | "s")
                {
                    return None;
                }
                Some(match self {
                    Self::Edge => 8,
                    Self::Chrome => 9,
                    _ => 10,
                })
            }
            (Self::Temporal, "tmp" | "temp" | "cache") => Some(1),
            (Self::Temporal, "log" | "etl" | "dmp") => Some(2),
            (Self::Temporal, _) => Some(3),
            (Self::Volcados, "dmp" | "mdmp" | "hdmp") => Some(4),
            (Self::DirectX, "idx" | "val" | "bin" | "cache") => Some(5),
            (Self::Informes, "wer" | "dmp" | "hdmp" | "mdmp" | "xml" | "txt" | "cab") => Some(6),
            (Self::Miniaturas, "db") => {
                let nombre = ruta
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                (nombre.starts_with("thumbcache_") || nombre.starts_with("iconcache_")).then_some(7)
            }
            _ => None,
        }
    }
}

impl Archivo {
    pub fn categoria(&self) -> usize {
        self.grupo
    }
    // Validamos el archivo abierto en exclusiva y eliminamos usando ese mismo identificador.
    pub fn eliminar(&self, base: &std::path::Path) -> bool {
        if !self.elegido || !self.ruta.starts_with(base) {
            return false;
        }
        let Ok(f) = fs::OpenOptions::new()
            .access_mode(DELETE | FILE_READ_ATTRIBUTES)
            .share_mode(0)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&self.ruta)
        else {
            return false;
        };
        let Ok(m) = f.metadata() else {
            return false;
        };
        if !m.is_file()
            || m.file_attributes()
                & (FILE_ATTRIBUTE_REPARSE_POINT
                    | FILE_ATTRIBUTE_SYSTEM
                    | FILE_ATTRIBUTE_READONLY
                    | FILE_ATTRIBUTE_OFFLINE)
                != 0
            || m.len() != self.bytes
            || m.last_write_time() != self.fecha
            || m.creation_time() != self.creacion
        {
            return false;
        }
        // SAFETY: el handle pertenece al archivo abierto en modo exclusivo; las
        // rutas se comprueban antes de marcar el archivo para eliminación.
        unsafe {
            let h = f.as_raw_handle();
            let mut info = BY_HANDLE_FILE_INFORMATION::default();
            if GetFileInformationByHandle(h, &mut info) == 0 || info.nNumberOfLinks != 1 {
                return false;
            }
            let mut ruta = vec![0u16; 32768];
            let n = GetFinalPathNameByHandleW(h, ruta.as_mut_ptr(), ruta.len() as u32, 0) as usize;
            if n == 0 || n >= ruta.len() {
                return false;
            }
            use std::os::windows::ffi::OsStringExt;
            let real = PathBuf::from(std::ffi::OsString::from_wide(&ruta[..n]));
            if real != self.ruta || !real.starts_with(base) {
                return false;
            }
            let borrar = FILE_DISPOSITION_INFO { DeleteFile: true };
            SetFileInformationByHandle(
                h,
                FileDispositionInfo,
                (&borrar as *const FILE_DISPOSITION_INFO).cast(),
                std::mem::size_of_val(&borrar) as u32,
            ) != 0
        }
    }
}

/// Espacio libre en la unidad del perfil local, sin estimaciones.
pub fn espacio_libre_local() -> Option<u64> {
    let ruta = std::env::var_os("LOCALAPPDATA")?;
    use std::os::windows::ffi::OsStrExt;
    let w: Vec<_> = ruta.encode_wide().chain(Some(0)).collect();
    let mut n = 0;
    // SAFETY: directorio terminado en cero y salida local válida.
    (unsafe {
        GetDiskFreeSpaceExW(
            w.as_ptr(),
            &mut n,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } != 0)
        .then_some(n)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultadoLimpieza {
    pub eliminados: usize,
    pub bytes: u64,
    pub omitidos: usize,
    pub sin_procesar: usize,
    pub libre_antes: Option<u64>,
    pub libre_despues: Option<u64>,
}

impl ResultadoLimpieza {
    /// Distingue los bytes de archivos procesados de la variación real de espacio libre.
    pub fn mensaje(&self) -> String {
        let delta = self
            .libre_antes
            .zip(self.libre_despues)
            .map_or("Espacio libre no disponible".into(), |(a, b)| {
                format!(
                    "Espacio libre en la unidad del perfil {:+.2} MB (incluye otros cambios del equipo)",
                    (b as f64 - a as f64) / 1e6
                )
            });
        format!(
            "{} eliminados · {:.2} MB de archivos procesados · {} omitidos · {} sin procesar. {delta}",
            self.eliminados,
            self.bytes as f64 / 1e6,
            self.omitidos,
            self.sin_procesar
        )
    }
}

/// Elimina únicamente los archivos elegidos que sigan superando todas las
/// comprobaciones del propio `Archivo::eliminar`; nunca borra carpetas.
pub fn limpiar_archivos(
    lista: &[Archivo],
    progreso: &AtomicUsize,
    detener: &AtomicBool,
) -> ResultadoLimpieza {
    let bases = Origen::TODOS.map(|o| (o, o.raiz()));
    let libre_antes = espacio_libre_local();
    let mut eliminados = 0;
    let mut bytes = 0;
    let mut hechos = 0;
    for archivo in lista {
        if detener.load(Ordering::Relaxed) {
            break;
        }
        if let Some((_, Some(base))) = bases.iter().find(|(o, _)| *o == archivo.origen)
            && archivo.origen.clasificar(&archivo.ruta) == Some(archivo.grupo)
            && archivo.eliminar(base)
        {
            eliminados += 1;
            bytes += archivo.bytes;
        }
        hechos += 1;
        progreso.fetch_add(1, Ordering::Relaxed);
    }
    ResultadoLimpieza {
        eliminados,
        bytes,
        omitidos: hechos - eliminados,
        sin_procesar: lista.len() - hechos,
        libre_antes,
        libre_despues: espacio_libre_local(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultadoImpulso {
    pub aplicados: usize,
    pub intentados: usize,
    pub sin_lectura: usize,
    pub cambio: i128,
    pub disponible_inicial: u64,
    pub disponible_final: u64,
}

impl ResultadoImpulso {
    pub fn mensaje(&self) -> String {
        format!(
            "Aplicados {} de {} · Sin segunda lectura {}\nMemoria residente de procesos medidos {:+.1} MB\nDisponible en el equipo {:.2} → {:.2} GB ({:+.1} MB a los 2 s). Lectura posterior puntual; Windows puede volver a cargar páginas.",
            self.aplicados,
            self.intentados,
            self.sin_lectura,
            self.cambio as f64 / 1e6,
            self.disponible_inicial as f64 / 1e9,
            self.disponible_final as f64 / 1e9,
            (self.disponible_final as f64 - self.disponible_inicial as f64) / 1e6
        )
    }
}

/// Un proceso con alguna ventana abierta no debe entrar en el recorte automático.
#[derive(Default)]
struct Ventanas {
    reducidas: std::collections::HashSet<u32>,
    abiertas: std::collections::HashSet<u32>,
}
impl Ventanas {
    fn candidatas(mut self) -> std::collections::HashSet<u32> {
        self.reducidas
            .retain(|id| *id > 4 && *id != std::process::id() && !self.abiertas.contains(id));
        self.reducidas
    }
}
pub(super) fn minimizadas() -> std::collections::HashSet<u32> {
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM},
        UI::WindowsAndMessaging::*,
    };
    unsafe extern "system" fn registrar(h: HWND, dato: LPARAM) -> i32 {
        // EnumWindows llama de forma síncrona mientras el registro sigue vivo.
        unsafe {
            let v = &mut *(dato as *mut Ventanas);
            if IsWindowVisible(h) != 0 {
                let mut pid = 0;
                GetWindowThreadProcessId(h, &mut pid);
                if IsIconic(h) == 0 || h == GetForegroundWindow() {
                    v.abiertas.insert(pid);
                } else if GetWindow(h, GW_OWNER).is_null() && GetWindowTextLengthW(h) > 0 {
                    v.reducidas.insert(pid);
                }
            }
        }
        1
    }
    let mut v = Ventanas::default();
    // No actuar con una enumeración incompleta.
    if unsafe { EnumWindows(Some(registrar), &mut v as *mut _ as LPARAM) } == 0 {
        return Default::default();
    }
    v.candidatas()
}
#[test]
fn solo_aplicaciones_totalmente_minimizadas() {
    let v = Ventanas {
        reducidas: [0, 4, std::process::id(), 999999, 999997].into(),
        abiertas: [999999].into(),
    };
    assert_eq!(v.candidatas(), [999997].into());
}

pub fn impulsar_objetivos(objetivos: &[(u32, u64)]) -> ResultadoImpulso {
    aplicar_recorte(objetivos, false)
}
fn aplicar_recorte(objetivos: &[(u32, u64)], automatico: bool) -> ResultadoImpulso {
    let mut equipo = sysinfo::System::new();
    equipo.refresh_memory();
    let inicial = equipo.available_memory();
    let mut aplicados = 0;
    let mut cambio = 0_i128;
    let mut sin_lectura = 0;
    for &(pid, inicio) in objetivos {
        if automatico && !minimizadas().contains(&pid) {
            continue;
        }
        if let Some((antes, despues)) = recortar(pid, inicio) {
            aplicados += 1;
            if let Some(valor) = despues {
                cambio += valor as i128 - antes as i128;
            } else {
                sin_lectura += 1;
            }
        }
    }
    std::thread::sleep(std::time::Duration::from_secs(2));
    equipo.refresh_memory();
    ResultadoImpulso {
        aplicados,
        intentados: objetivos.len(),
        sin_lectura,
        cambio,
        disponible_inicial: inicial,
        disponible_final: equipo.available_memory(),
    }
}

/// Vacía la caché DNS con ipconfig.exe y comprueba la resolución y conexión
/// antes y después. No modifica servidores DNS ni promete más ancho de banda.
pub fn vaciar_dns_y_comprobar() -> Result<String, String> {
    let antes = probar_conexion();
    let Some(ruta) = std::env::var_os("SystemRoot") else {
        return Err("No se localizó Windows. No se modificó la caché DNS.".into());
    };
    let ejecutable = PathBuf::from(ruta).join("System32/ipconfig.exe");
    if !ejecutable.is_file() {
        return Err("No se encontró ipconfig.exe. No se modificó la caché DNS.".into());
    }
    let salida = std::process::Command::new(&ejecutable)
        .arg("/flushdns")
        .creation_flags(0x08000000)
        .output()
        .map_err(|e| {
            format!("No se pudo ejecutar ipconfig /flushdns: {e}\nPrueba previa · {antes}")
        })?;
    if !salida.status.success() {
        return Err(format!(
            "Windows no completó el vaciado de la caché DNS (código {}). Revisa los permisos.\nPrueba previa · {antes}",
            salida.status.code().unwrap_or(-1)
        ));
    }
    Ok(format!(
        "Caché DNS vaciada por Windows y comprobada con una nueva consulta\nAntes · {antes}\nDespués · {}",
        probar_conexion()
    ))
}

#[derive(Default)]
pub struct Tareas {
    pub progreso: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    pub detener: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub total: usize,
    pub candidatos: Vec<(sysinfo::Pid, u64)>,
    pub seleccion: Vec<(u32, u64)>,
    pub impulso: Option<Receiver<String>>,
    pub resultado_impulso: String,
    pub pagina: usize,
    pub categoria: usize,
    pub buscar: String,

    pub borrando: Option<Receiver<String>>,
    pub informe: String,
    pub red: Option<Receiver<String>>,
    pub diagnostico: String,
    pub externos: Option<Vec<super::sensores::Sensor>>,
    pub externos_rx: Option<Receiver<Vec<super::sensores::Sensor>>>,
    pub sensores: Vec<super::sensores::Sensor>,
    pub consulta: bool,
    pub hora: Option<Instant>,
    pub objetivo: Option<(u32, u64)>,
    pub memoria: String,
    pub adaptadores: Vec<super::red::AdaptadorDetallado>,
    pub adaptadores_rx: Option<Receiver<Vec<super::red::AdaptadorDetallado>>>,
    pub velocidad: Option<Receiver<super::velocidad::ResultadoVelocidad>>,
    pub resultado_velocidad: super::velocidad::ResultadoVelocidad,
    pub estados_seguridad: Vec<super::seguridad::EstadoSeguridad>,
    pub seguridad_rx: Option<Receiver<Vec<super::seguridad::EstadoSeguridad>>>,
    pub duracion_impulso_ms: u64,
    pub duracion_red_ms: u64,
    pub duracion_limpieza_ms: u64,
    inicio_impulso: Option<Instant>,
    inicio_red: Option<Instant>,
    inicio_limpieza: Option<Instant>,
}

use super::trabajos::ejecutar;

fn recibir<T: Default>(canal: &mut Option<Receiver<T>>) -> Option<T> {
    let resultado = match canal.as_ref()?.try_recv() {
        Ok(v) => v,
        Err(TryRecvError::Empty) => return None,
        Err(_) => T::default(),
    };
    *canal = None;
    Some(resultado)
}

impl Tareas {
    pub fn automatico(&mut self) {
        if self.impulso.is_some() {
            return;
        }
        self.resultado_impulso.clear();
        self.inicio_impulso = Some(Instant::now());
        self.impulso = Some(ejecutar(|| {
            let pids: Vec<_> = minimizadas()
                .into_iter()
                .map(sysinfo::Pid::from_u32)
                .collect();
            let mut sistema = sysinfo::System::new();
            if !pids.is_empty() {
                sistema.refresh_processes(sysinfo::ProcessesToUpdate::Some(&pids), true);
            }
            let mut lista: Vec<_> = sistema
                .processes()
                .iter()
                .filter(|(pid, p)| {
                    p.memory() >= 32_000_000 && p.start_time() > 0 && misma_sesion(pid.as_u32())
                })
                .map(|(pid, p)| (p.memory(), pid.as_u32(), p.start_time()))
                .collect();
            lista.sort_unstable_by(|a, b| b.cmp(a));
            let objetivos: Vec<_> = lista
                .into_iter()
                .take(4)
                .map(|(_, pid, inicio)| (pid, inicio))
                .collect();
            if objetivos.is_empty() {
                return "Sin aplicaciones minimizadas de al menos 32 MB disponibles. No se hicieron cambios.".into();
            }
            aplicar_recorte(&objetivos, true).mensaje()
        }));
    }
    pub fn impulsar(&mut self) {
        if self.impulso.is_some() || self.seleccion.is_empty() {
            return;
        }
        let objetivos = std::mem::take(&mut self.seleccion);
        self.resultado_impulso.clear();
        self.inicio_impulso = Some(Instant::now());
        self.impulso = Some(ejecutar(move || impulsar_objetivos(&objetivos).mensaje()));
    }
    pub fn limpiar(&mut self, lista: Vec<Archivo>) {
        if self.borrando.is_some() {
            return;
        }
        self.informe.clear();
        self.inicio_limpieza = Some(Instant::now());
        self.progreso = Default::default();
        self.detener = Default::default();
        self.total = lista.len();
        let progreso = self.progreso.clone();
        let detener = self.detener.clone();
        self.borrando = Some(ejecutar(move || {
            limpiar_archivos(&lista, &progreso, &detener).mensaje()
        }));
    }
    pub fn actualizar(&mut self, historial: &mut super::historial::Historial) -> bool {
        if let Some(v) = recibir(&mut self.externos_rx) {
            self.externos = Some(v);
        }
        if let Some(v) = recibir(&mut self.impulso) {
            self.resultado_impulso = v;
            if !self.memoria.is_empty() {
                self.memoria = self.resultado_impulso.clone();
            }
            self.duracion_impulso_ms = self
                .inicio_impulso
                .take()
                .map_or(0, |t| t.elapsed().as_millis() as u64);
            if self.resultado_impulso.is_empty() {
                self.resultado_impulso = "Tarea interrumpida".into();
            }
            historial.registrar(
                "Impulso de RAM",
                &self.resultado_impulso,
                "",
                "",
                self.duracion_impulso_ms,
                false,
            );
        }
        if let Some(v) = recibir(&mut self.red) {
            self.diagnostico = v;
            self.duracion_red_ms = self
                .inicio_red
                .take()
                .map_or(0, |t| t.elapsed().as_millis() as u64);
            if self.diagnostico.is_empty() {
                self.diagnostico = "Tarea interrumpida".into();
            }
            historial.registrar(
                "Diagnóstico de red",
                &self.diagnostico,
                "",
                "",
                self.duracion_red_ms,
                false,
            );
        }
        if let Some(v) = recibir(&mut self.adaptadores_rx) {
            self.adaptadores = v;
        }
        if let Some(v) = recibir(&mut self.velocidad) {
            historial.registrar(
                "Prueba de velocidad",
                &v.resumen(),
                "",
                "",
                v.duracion_ms,
                false,
            );
            self.resultado_velocidad = v;
        }
        if let Some(v) = recibir(&mut self.seguridad_rx) {
            self.estados_seguridad = v;
        }
        if let Some(v) = recibir(&mut self.borrando) {
            self.informe = v;
            self.duracion_limpieza_ms = self
                .inicio_limpieza
                .take()
                .map_or(0, |t| t.elapsed().as_millis() as u64);
            if self.informe.is_empty() {
                self.informe = "Tarea interrumpida".into();
            }
            historial.registrar(
                "Limpieza de archivos",
                &self.informe,
                "",
                "",
                self.duracion_limpieza_ms,
                false,
            );

            return true;
        }
        false
    }
    pub fn cargar_detalle_red(&mut self) {
        if self.adaptadores_rx.is_some() {
            return;
        }
        self.adaptadores_rx = Some(ejecutar(super::red::adaptadores_detallados));
    }
    pub fn cargar_seguridad(&mut self) {
        if self.seguridad_rx.is_some() {
            return;
        }
        self.seguridad_rx = Some(ejecutar(super::seguridad::leer));
    }
    pub fn probar_velocidad(&mut self) {
        if self.velocidad.is_some() {
            return;
        }
        self.resultado_velocidad = Default::default();
        self.velocidad = Some(ejecutar(super::velocidad::probar));
    }
    pub fn conexion(&mut self, limpiar: bool) {
        if self.red.is_some() {
            return;
        }
        self.diagnostico.clear();
        self.inicio_red = Some(Instant::now());
        self.red = Some(ejecutar(move || {
            if limpiar {
                vaciar_dns_y_comprobar().unwrap_or_else(|e| e)
            } else {
                probar_conexion()
            }
        }));
    }
}

pub fn probar_conexion() -> String {
    use std::net::{TcpStream, ToSocketAddrs};
    let t = Instant::now();
    let Ok(direcciones) = ("www.microsoft.com", 443).to_socket_addrs() else {
        return "No se pudo resolver www.microsoft.com. Revisa tu conexión y el DNS.".into();
    };
    let dns = t.elapsed().as_millis();
    let mut direcciones: Vec<_> = direcciones.take(4).collect();
    let primera_ip = direcciones
        .first()
        .map_or_else(|| "sin dirección".into(), |d| d.ip().to_string());
    let mut tcp = None;
    for dir in direcciones.drain(..) {
        let t = Instant::now();
        if TcpStream::connect_timeout(&dir, std::time::Duration::from_secs(2)).is_ok() {
            tcp = Some((dir.ip().to_string(), t.elapsed().as_millis()));
            break;
        }
    }
    let muestra = super::red::muestrear_icmp([1, 1, 1, 1], 6);
    let icmp = match (muestra.recibidos, muestra.perdida_porcentaje()) {
        (0, Some(perdida)) => format!(
            "ICMP a 1.1.1.1: sin respuesta en 6 intentos (pérdida {perdida:.0}%; puede estar bloqueado por el firewall)"
        ),
        (_, Some(perdida)) if !muestra.rtts.is_empty() => {
            let media =
                muestra.rtts.iter().map(|v| f64::from(*v)).sum::<f64>() / muestra.rtts.len() as f64;
            let jitter = super::red::jitter_ms(&muestra.rtts)
                .map_or_else(|| "sin jitter".into(), |j| format!("jitter {j:.1} ms"));
            format!(
                "ICMP a 1.1.1.1: {} de {} respuestas · media {media:.1} ms · {jitter} · pérdida {perdida:.1}%",
                muestra.recibidos, muestra.enviados
            )
        }
        _ => "ICMP a 1.1.1.1: sin medición disponible".into(),
    };
    match tcp {
        Some((ip, ms)) => format!(
            "DNS www.microsoft.com → {primera_ip} en {dns} ms\nConexión TCP a Microsoft ({ip}:443) en {ms} ms\n{icmp}"
        ),
        None => format!(
            "DNS www.microsoft.com → {primera_ip} en {dns} ms\nNo se logró conectar al puerto 443 de Microsoft\n{icmp}"
        ),
    }
}

// El recorte libera páginas residentes. Windows puede volver a cargarlas al instante.
pub fn misma_sesion(pid: u32) -> bool {
    // SAFETY: ProcessIdToSessionId solo lee el PID y escribe en variables locales.
    unsafe {
        let (mut sesion, mut mia) = (0, 0);
        if pid == std::process::id()
            || pid <= 4
            || ProcessIdToSessionId(pid, &mut sesion) == 0
            || ProcessIdToSessionId(std::process::id(), &mut mia) == 0
            || sesion == 0
            || sesion != mia
        {
            return false;
        }
        true
    }
}

// Se toman ambas lecturas con el mismo identificador abierto para evitar comparar procesos distintos.
pub fn recortar(pid: u32, inicio: u64) -> Option<(u64, Option<u64>)> {
    if !misma_sesion(pid) {
        return None;
    }
    // SAFETY: se validan sesión, PID e instante de creación antes de actuar y el
    // handle se cierra siempre; las APIs reciben estructuras locales del tamaño correcto.
    unsafe {
        let h = OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA | PROCESS_VM_READ,
            0,
            pid,
        );
        if h.is_null() {
            return None;
        }
        let mut critico = 1;
        let mut t = [FILETIME::default(); 4];
        let ok = IsProcessCritical(h, &mut critico) != 0
            && critico == 0
            && super::rendimiento::ruta_permitida(h)
            && GetProcessTimes(h, &mut t[0], &mut t[1], &mut t[2], &mut t[3]) != 0
            && (((t[0].dwHighDateTime as u64) << 32) | t[0].dwLowDateTime as u64) / 10_000_000
                == inicio + 11_644_473_600;
        let medir = || {
            let mut datos = PROCESS_MEMORY_COUNTERS::default();
            let tam = std::mem::size_of_val(&datos) as u32;
            datos.cb = tam;
            (K32GetProcessMemoryInfo(h, &mut datos, tam) != 0)
                .then_some(datos.WorkingSetSize as u64)
        };
        let resultado = if ok {
            medir().and_then(|antes| (K32EmptyWorkingSet(h) != 0).then(|| (antes, medir())))
        } else {
            None
        };
        CloseHandle(h);
        resultado
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn historial_recibe_dos_resultados_iguales_sin_duplicar() {
        let mut t = Tareas::default();
        let mut h = super::super::historial::Historial::default();
        for _ in 0..2 {
            let (tx, rx) = std::sync::mpsc::channel();
            t.impulso = Some(rx);
            tx.send("mismo resultado".into()).unwrap();
            t.actualizar(&mut h);
            t.actualizar(&mut h);
        }
        assert_eq!(h.entradas.len(), 2);
    }
    #[test]
    fn caches_no_incluyen_sesiones() {
        for origen in [Origen::Edge, Origen::Brave, Origen::Chrome] {
            assert!(
                origen
                    .clasificar(std::path::Path::new("456789012345abcd_0"))
                    .is_some()
            );
            for nombre in ["Cookies", "Login Data", "History", "archivo.tmp", "index"] {
                assert_eq!(origen.clasificar(std::path::Path::new(nombre)), None);
            }
        }
        assert_eq!(
            Origen::Windows.clasificar(std::path::Path::new("setup.exe")),
            None
        );
    }
    #[test]
    fn categorias_respetan_su_directorio() {
        for origen in [Origen::Volcados, Origen::DirectX, Origen::Informes] {
            assert_eq!(
                origen.clasificar(std::path::Path::new("personal.pdf")),
                None
            );
        }
        assert_eq!(
            Origen::Volcados.clasificar(std::path::Path::new("app.DMP")),
            Some(4)
        );
        assert_eq!(
            Origen::DirectX.clasificar(std::path::Path::new("shader.idx")),
            Some(5)
        );
        assert_eq!(
            Origen::Miniaturas.clasificar(std::path::Path::new("thumbcache_256.db")),
            Some(7)
        );
        assert_eq!(
            Origen::Miniaturas.clasificar(std::path::Path::new("iconcache_idx.db")),
            Some(7)
        );
        assert_eq!(
            Origen::Miniaturas.clasificar(std::path::Path::new("otra_cosa.db")),
            None
        );
    }
    #[test]
    fn elimina_solo_el_archivo_de_prueba_que_no_cambio() {
        let carpeta = std::env::temp_dir().join(format!("pulzeh-prueba-{}", std::process::id()));
        fs::create_dir(&carpeta).unwrap();
        let base = fs::canonicalize(carpeta).unwrap();
        let ruta = base.join("ejemplo.tmp");
        fs::write(&ruta, b"dato").unwrap();
        let m = fs::metadata(&ruta).unwrap();
        let mut archivo = Archivo {
            ruta: ruta.clone(),
            fecha: m.last_write_time(),
            creacion: m.creation_time(),
            bytes: m.len(),
            grupo: 1,
            origen: Origen::Temporal,
            elegido: false,
        };
        assert!(!archivo.eliminar(&base));
        archivo.elegido = true;
        assert!(!archivo.eliminar(&base.join("otro")));
        archivo.bytes += 1;
        assert!(!archivo.eliminar(&base));
        archivo.bytes -= 1;
        // Mismo tamaño pero contenido y fecha distintos: también se rechaza.
        fs::write(&ruta, b"otro").unwrap();
        let f = fs::OpenOptions::new().write(true).open(&ruta).unwrap();
        f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(2))
            .unwrap();
        drop(f);
        assert_ne!(
            fs::metadata(&ruta).unwrap().last_write_time(),
            archivo.fecha
        );
        assert!(!archivo.eliminar(&base));
        archivo.fecha = fs::metadata(&ruta).unwrap().last_write_time();
        assert!(archivo.eliminar(&base));
        assert!(!archivo.ruta.exists());
        fs::remove_dir(base).unwrap();
    }
    #[test]
    fn rechaza_el_propio_proceso() {
        assert!(recortar(std::process::id(), 0).is_none());
    }
    #[test]
    #[ignore]
    fn auxiliar_ram() {
        let carga = vec![31_u8; 32_000_000];
        std::thread::sleep(std::time::Duration::from_secs(5));
        std::hint::black_box(carga);
    }
    #[test]
    fn impulso_solo_sobre_auxiliar_propio() {
        let mut hijo = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "sistema::mantenimiento::pruebas::auxiliar_ram",
            ])
            .creation_flags(0x08000000)
            .spawn()
            .unwrap();
        let pid = hijo.id();
        std::thread::sleep(std::time::Duration::from_millis(650));
        let mut sistema = sysinfo::System::new();
        let id = sysinfo::Pid::from_u32(pid);
        sistema.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(&[id]),
            true,
            sysinfo::ProcessRefreshKind::nothing().with_memory(),
        );
        let inicio = sistema.process(id).unwrap().start_time();
        assert!(recortar(pid, inicio + 1).is_none());
        let (antes, despues) = recortar(pid, inicio).unwrap();
        println!("Auxiliar antes {antes} B, después {} B", despues.unwrap());
        assert!(hijo.wait().unwrap().success());
    }
}
